# Walls as lines (research and plan)

Status: phases 1-3 built 2026-11-17 (the geometry; walls, gatehouses and moats in the sim; the placement tool with its markers); the dead climbing walls and wading moats (section 8) built too; the walkway (phase 4) built 2026-11-18, adapted to companies (section 9). The owner's answers are in section 8. **The rework asked for on 2026-12-07 (one facing, corners, a continuous line, the tool's squares, wall access) is researched in section 10; its questions are open.** Research of the code as it stands on branch
`fields-hay-guardposts`, then a plan in shippable phases, then the open questions.

The owner's ask: walls are no longer square pieces but generated along a curve. Press at one
point, click or drag to a second, then drag a marker at the middle to bend it. A palisade about
four villagers wide, walkable on top, impassable to everyone else. Where a wall crosses a road, a
gatehouse is put there by itself. Where it meets a mountainside it seals against it, filling a
little way in or overlapping the rock. With tests.

## 1. How walls work today

**Pieces.** A wall is a row of separate buildings, `Kind::Wall`, each a straight rectangle
`WALL_PIECE` 24 px long and `WALL_DEPTH` 12 px deep (`config.rs`, `const WALL` in
`sim/building.rs`). The pieces overlap a little at the joins. `Game::wall_line` and
`Game::wall_curve` (`sim/mod.rs`) cut a line into pieces: a quadratic curve that passes through
the dragged point halfway (control point `2m - (a+b)/2`), sampled 128 times, measured by arc
length and cut into equal chords. Each piece is a rectangle turned along its own chord, so a bend
shows as a chain of square-ended slabs. That is the "square segments" the owner wants gone.

**Look.** `Pose::material` draws the slab from local (u, v): stakes (`M_STAKE`/`M_STAKE_LIT`) in
the outer 2 px of each face, a plank walkway (`M_WALK`) between, a plank every 3 px. A site is
`M_SITE` (a trench), with stakes showing at random pixels as `progress` rises
(`Pose::stamp`, `hash01 < progress`). `is_wall` (`world.rs`) = stake, walk or gate.

**Cost.** 6 wood and 1280 ticks of work a piece (`Kind::wood_cost`, `Kind::build_work`). The
builders stand by the piece's "door" (`find_door`, tried on either side because
`Kind::laid()`), and the wood is hauled like any other site (`haul.rs`).

**Gate.** `Kind::Gate` has the same rectangle. `Game::place` bulldozes the wall piece under it
and puts the gate in its place. `Game::fit_gate` (`settle.rs`) snaps a gate in hand to the
nearest wall piece, or across a road (`is_road`) by the main axis of the road pixels near by. Its
passage is `M_GATE`, and `clear_ground` wears the way in on both sides.

**Moat.** `Kind::Moat` pieces, 28 x 10. `moat_curve` follows any wall piece it passes near.
`moat_along` floods out from one wall piece through its neighbours (centres within
1.15 x `WALL_PIECE`), puts a moat piece before each one on the outside (away from
`Game::centre`, `moat_before`), adds a piece at each bend and leaves a gap before each gate.

**Placement UI** (`ui.rs`, `Tool::Build(Kind::Wall | Kind::Moat)`). Click where it starts
(`wall_from`), then press where the length ends (`wall_press`). Released on the spot, the length
is straight; dragged, it bends through the mouse. Each release places that length and starts the
next one there. A right click ends the wall. The ghost is one `draw_ghost` rectangle per piece,
green or red from `check_place`. While a wall, gate or tower is in hand, `draw_dead_route` draws
the dead's way in. R/F (`Key::Flip`) does nothing useful for a wall: `Kind::Wall` counts as
symmetric, so it only turns `self.angle`.

**Placement rules** (`Pose::can_place`). Every pixel must be off buildings (other wall pieces
may overlap), off water, off mountain (`"CANNOT BUILD ON MOUNTAINS"`), on `can_build` ground (no
marsh) and at least 32 px from the map edge, and the piece must not block a door. So **a wall can
never touch a mountain today.** A gap of open pixels is always left between the last piece and
the rock.

**Navigation** (`sim/nav.rs`, `scan_cell`). The grid is 4 x 4 px cells. A cell is blocked when 7
or more of its 16 pixels are building (`BLOCK_PIXELS`), or when 8 or more are water or mountain
(`!passable`). The two counts are kept apart. **A cell that is, say, 5 px wall and 5 px mountain
is open**, which is a second reason the end of a wall leaks at a mountain. `M_GATE` counts as
road, so a gate is open to the living.

**The dead** (`sim/dead.rs`). They follow `Game::far`, the hall's map-wide flow field over
`nav.cost`, rebuilt every `FAR_REFRESH_TICKS` on a background thread
(`start_far_refresh`). Stepping, they stop at any pixel that `stands_up` (`walled`), the gate
passage included. `building_beside` finds the building in reach and `set_alight` burns it. After
`BURN_TICKS` it is bulldozed: a burnt wall piece leaves a 24 px breach. If the hall cannot be
reached at all, `far` does not reach them: `reached` is set and they shamble at the nearest
tinder, sliding along walls. **If walls shut the hall in with no gate, `find_raid_from` finds no
start that `far` reaches and returns `None`. `raise_dead` then quietly sends no raid at all.**
That is an exploit today.

**Soldiers on walls** (`sim/war.rs`). Nothing explicit. `step_to` treats any `is_wall` pixel as
free ("Soldiers climb onto the walls and walk along the top"), so soldiers walk straight over a
wall from either side: **walls are not impassable to soldiers today.** `detour` and lance fields
use `nav.cost`, where walls are blocked. A bowman standing on an `is_wall` pixel gets
`WALL_REACH` (x1.25). Nothing keeps the dead (`STRIKE_REACH` 4 px) from striking a soldier on a
wall.

**Towers.** `Kind::Tower`, a 19 x 19 platform. `Game::towers`, `man_towers` and `on_tower` put up
to `TOWER_ARCHERS` guards on top. A tower has no tie to walls.

**Tests touching walls** (`tests/sim.rs`):
- `walls_shut_the_way_and_gates_open_it` (straight wall shuts nav cells, a gate opens them, the
  gate takes the piece's place);
- `gates_snap_to_walls_and_roads` (`fit_gate`);
- `walls_are_laid_whole_straight_or_curved` (the bend passes the dragged point, the pieces run
  end to end, nav is closed along the line);
- `a_moat_follows_its_wall_with_a_gap_at_the_gate`;
- `guards_man_the_towers` (towers only; gone with the guards, 2026-12-09).

`tests/valley.rs` `the_valley_has_three_ways_in` **does not place walls**. It shuts a 250 px disc
round each `World::ways_in` middle and floods 4 px cells. It tests the world generator, not walls.

**Other users.**
- The headless `walls` scenario (`headless.rs`, listed in `running.md`).
- `ui/card.rs` (laid kinds get a line of text).
- `ui.rs` `describe`, icons and the build menu (`WALL`, `MOAT`, `GATE`, `TOWER`).
- `remember.rs` `leave_ruin(pose)`, which draws ruins by `pose.pixels`.

**No save games.** Nothing is serialised, so removing kinds needs no data migration.

## 2. What must keep working

- The valley can be shut with three walls across its ways in, two passes about 70 px wide
  (`PASS_HALF` 35) and the shore gap (`COAST_GAP` 260, rock to sea). So ends must seal against
  **water as well as mountain**.
- The living pass at gates (nav: `M_GATE` = road). The dead stop at gates and burn them.
- The dead's route (`far`) and its preview (`draw_dead_route`).
- Building placement checks for every other kind. Builders, hauling and staged stamping for sites.
- Burning, then bulldoze, then a breach. Fire spread and bucket lines (`fire.rs`) by
  `pose.radius`.
- Soldiers' lances, detours and the no-jump checks in the war tests. The standing rule that
  **nothing teleports**.
- The sim stays deterministic and portable: no `sin`/`cos`/`atan2` in sim geometry (see
  `Game::unit`). Bezier maths needs only `* + sqrt`.

## 3. The design

### 3.1 A wall is a line; its sections are buildings

**Line (new, `src/sim/wall.rs`).** `Game::lines: Vec<Option<Line>>`. A line holds:
- its three points: `a`, `bend` and `b`, after snapping;
- `outside`, ±1: which side faces the dead;
- how each end is held: `End::Free`, `End::Ground` (sealed into mountain or water),
  `End::Wall(line, s)` or `End::Tower(idx)`;
- its sections and gatehouses (building indices, each with its s-range);
- its stairs.

The line is kept because joins, the walkway, stairs, the moat and repairing a breach all need the
whole curve.

**Section = a building** of `Kind::Wall`, so building, hauling, burning and bulldozing work
unchanged. A line of length L is cut into `n = max(1, round(L / WALL_SECTION))` equal sections
(`WALL_SECTION` 32 px, so each is about 21 to 43 px). The section's `Pose` is a rectangle along
its chord, sized to hold the curved band. It is used only for coarse things: `radius`, culling,
`rebuild_nav_around`, fire and flames.

**Exact pixels.** Each section also carries `Building::line: Option<Box<LinePiece>>` (new; the
same pattern as `Building::drain`). It holds `line`, `s0..s1` and the section's own pixels as a
sorted `Vec<(x: u16, y: u16, mat: u8, along: u8)>`. Here `along` is how far along the section the
pixel lies, 0 to 255. Pixels are a **partition**: each band pixel belongs to exactly one section
or gatehouse, so bulldozing one section clears only its own pixels.

**Call sites that branch** on `line` and use the pixel list instead of the pose rectangle:
- `Pose::stamp` callers: `Game::place`, `Game::finish`, `npc.rs` `build`, `Building::restamp`;
- `Pose::unstamp` in `bulldoze`. After it, restamp the neighbouring sections and gatehouses of
  the same line, so shared edges stay whole;
- `dead.rs` `burn` (charring);
- `Game::building_at` (exact hit: rectangle test first, then binary search of the list);
- `remember.rs` `leave_ruin` (skip wall sections for now).

The remaining `pose.contains` users on walls are the "nobody under a new building" push in
`Game::place` and the flames in `render/mod.rs`. They are fine with the coarse rectangle.

**Cost per section** stays at Kind level, so `haul.rs`, `ui/card.rs`, `ui.rs` and `settle.rs`
need no change: `Kind::Wall` costs 10 wood and 2400 ticks a section. That is the present 0.25
wood per px scaled up for the wider wall (16 px against 12). A section's real length varies, so
the cost per px varies by up to about a third. That is the price of keeping cost at Kind level.

**Gatehouse.** `Kind::Gate` is replaced by `Kind::Gatehouse` (new; avoids confusion with
`World::gates`, the map-edge road ends). It is an ordinary footprint building with static parts,
so the existing stamp code draws it:
- `GATEHOUSE_LEN` 24 px along the wall by `WALL_WIDTH + 8` across, posed like today's gate (u
  along the wall, v across);
- an 8 px `M_GATE` passage with its leaves at both faces, and a timber tower each side;
- 30 wood, 4800 ticks.

Band pixels inside the gatehouse rectangle belong to the gatehouse. The rest belong to the nearest
section by s. The gatehouse is wider than the band, so the straight rectangle meeting a curved
band leaves no gap.

### 3.2 Generating the band (the procedural part)

All pure functions in `wall.rs`, taking `&World` where they must look at the ground.

1. **Curve.** A quadratic Bezier through the handle at t = 0.5: control point
   `c = 2m - (a+b)/2`, as `wall_curve` uses now. Any polyline also works as input, which the
   moat needs (§3.7).
2. **Samples.** Every 0.5 px of arc length: position, unit tangent, unit normal and s. Found by
   fine sampling plus a run-length table, as `wall_curve` does now.
3. **Raster.** For each sample, for each offset d across from -W/2 to +W/2 in 0.5 px steps, mark
   the pixel under `P + N·d` with (s, d), keeping the smallest |d| when two samples hit the same
   pixel. Use a bounding-box scratch grid, not a hash map.
   - With the minimum bend radius rule (below), the samples on the outer face stay under 1 px
     apart, so the band has no holes.
   - Cost: about `L x 2 x 33` writes, roughly 40 000 for a 600 px wall. Cheap enough to redo
     every frame for the ghost.
4. **Material from (s, d)**, replacing `Pose::material`'s wall branch:
   - **Faces:** stakes in the outer 2 px of each side (`WALL_FACE`), every other stake lit, as
     now. On the outside face each stake's tip sticks out 0 or 1 px more, by
     `hash(stake index)`, so the line reads as hand-built and not ruled.
   - **Walkway:** `M_WALK`, with a plank across every 3 px of s.
   - **Stairs:** on the inside face (§3.4), steps drawn across in `M_FRAME`/`M_WALK`.
   - **Ends:** a heavier post at a free end.

   Extra pixels (stake tips, stairs) are only ever added outside the core band, never taken from
   it. So the impassable core is always the full `WALL_WIDTH`.
5. **Building progress.** A site shows the trench (`M_SITE`) along its whole band. A pixel shows
   its material once `along < progress`. The palisade grows along the curve from one end of the
   section to the other, in place of today's random speckle. It is still stamped at
   `build_work / 8` stages (`npc.rs` `build`).

**Width.** `WALL_WIDTH` 16 px: four villagers' shoulders (a figure is 4 px across,
`render/figure.rs`). That gives a 2 px face each side and a 12 px walkway. See question 1 for the
20 px option.

### 3.3 Ends: mountains, water, other walls, towers

At each end, tried in order:

1. **Join a wall.** If an existing line's end lies within `WALL_SNAP` (12 px), the end moves onto
   it exactly: `End::Wall(that line, its s)`.
   - A point on the middle of another line (within 12 px of its centre line) is also allowed:
     the end lands on that centre line, a T-join.
   - The new band's pixels that fall on the other wall are skipped. They are already wall.
2. **Join a tower.** If the end is within the tower's radius + 8 px of a `Kind::Tower`, the end
   moves to the point where the line from the tower's centre meets its face, plus `WALL_OVERLAP`
   into it: `End::Tower`. The pixels inside the tower are skipped.
3. **Seal against impassable ground** (mountain, or water that is not a bridge: `!passable`).
   - Walk out from the end along the end tangent, 1 px at a time, up to
     `WALL_GROUND_SNAP` (24 px). At each step, check the row of pixels straight across the band.
   - Stop once two rows in a row are wholly impassable or wall. The wall's tail is carried that
     far, plus `WALL_OVERLAP` (6 px), with impassable pixels skipped.
   - This is the auto-fill: every open pixel in the pocket between the end and a ragged rock face
     becomes wall. A face up to about 30° off square is sealed within `WALL_FILL_MAX` (32 px).
   - If the tangent finds nothing, try a straight spur from the end toward the nearest
     impassable pixel within 24 px, the same way.
   - If neither seals it, the end stays `End::Free` and the ghost marks it as open.
4. **Free.** A free end gets a post. The dead may walk round it.

**Rock and water are never painted over.** Wall pixels are only written on passable ground.

**Nav fix (needed for sealing).** In `scan_cell`, count wall pixels on their own. A cell with any
wall pixel is blocked when `building + water >= BLOCK_PIXELS`. Then a cell that is half palisade
and half rock is shut. Cells without wall pixels keep today's rule, so nothing else changes.

### 3.4 Placement rules

Checked over the generated pixels, the gatehouses and the ends. Each failure turns the ghost red
where it fails and gives one reason, in the style of `can_place`:

(Since 2026-11-25, the owner's "any layout": length, bend, buildings, bridges and mountains or water are no longer refused - see `gameplay.md`, Stone wall. The table is the original plan.)

| Case | Rule |
|---|---|
| Length | At least 24 px, at most `WALL_MAX_LEN` 640 px per placement. Longer runs are chained by joining ends. |
| Bend | Radius of the centre line everywhere ≥ `WALL_WIDTH / 2 + 4` (12 px), or "TOO SHARP A BEND". Worked out exactly from the Bezier. |
| Buildings | Any band pixel on `cover >= C_BUILDING` that is not the joined wall or tower: "SOMETHING IS IN THE WAY". A pen fence (`C_FENCE`) counts as in the way. Crops, stubble and field fences (`C_FIELD_FENCE`) are built over. |
| Doors | "BLOCKS A DOOR", as today. |
| Trees | Felled. `clear_ground` counts the canopy as the first timber, as for any site. |
| Mountain or water | Allowed at the ends (sealing) and where only the faces brush it (those pixels are skipped). If the **centre line** is on impassable ground anywhere but in an end's tail: "A WALL CANNOT CROSS THE MOUNTAINS" or "A WALL CANNOT CROSS WATER". |
| Bridges | A band pixel on `C_BRIDGE`/`C_RAIL`: "A WALL CANNOT CROSS A BRIDGE". |
| Marsh, ditch | Allowed. A palisade is staked in. Today walls are refused on marsh (`can_build`). See question 9. |
| Other walls | Touching only at this wall's own ends (joins). Crossing a wall anywhere else: "WALLS JOIN ONLY AT THEIR ENDS". |
| Map edge | 32 px, as today. |

### 3.5 Gatehouses where a road crosses

**Detection** (pure, in `wall.rs`), for each s at 1 px steps:
- The wall *crosses* a road at s when road pixels (`is_road(ground, wear)`, open, passable) lie
  just off both faces: probes at `P ± N·(W/2 + 2..8)`.
- A road running along under the wall has road on neither side, so it gets no gatehouse. It is
  built over.

**Placement:**
- Runs of crossing s become one gatehouse each, at the run's middle. Runs whose middles are
  within `GATEHOUSE_MERGE` (48 px) of each other merge into one.
- A gatehouse is kept at least half its length plus 4 px from either end of the line.
- The curve must be gentle where it stands: radius ≥ 48 px over its length. If not, the gatehouse
  is slid along the run. Failing that, the ghost goes red: "TOO SHARP A BEND FOR A GATEHOUSE".

**Footprint and behaviour:**
- Facing straight across the wall, not along the road. The road wears itself back through it, as
  `clear_ground` wears the way in for gates now.
- The living pass (nav: `M_GATE` = road).
- The dead stop and strike it (`walled`, `building_beside`), and it burns like the old gate.
- The walkway runs on over it, and it has a stair each side on the inside (§3.6).

**Placed by hand:** the `GATE` button stays. Clicking a built or marked wall cuts a gatehouse into
it at that s, with the same rules. The old gate across a road with no wall near is dropped.

### 3.6 The walkway: who walks it, and how

**Simplest workable approach: no second cost grid.** The walkway is one-dimensional: a soldier on
a wall is at (line, s, d). Lines connect at their joins, which makes a small graph (tens of
nodes). The ground grid (`nav.cost`) stays as it is: walls blocked, gatehouse passages open.

- **Who:** soldiers only. Villagers never go up. The town guards could later (military.md already
  says "later they man the towers and walls"); see question 4. The dead never.
- **Stairs (new).** On the inside face, generated with the line:
  - at each gatehouse, one each side;
  - at each tower join (the tower's own ladder: its foot is the tower's door);
  - near each free or ground-sealed end;
  - every `STAIR_EVERY` (160 px) between.

  A stair is 6 px wide along the wall and sticks out 6 px inward. Its pixels are part of the
  section, so they are blocked on the ground like the rest of the wall. Its *foot* is a ground
  point just inside, checked open.
- **Getting on:** walk on the ground to the foot of the best stair (ground route + distance along
  the wall), climb across the stair's pixels to the walkway at half pace, then walk along s.
  Getting off is the reverse. Every step is a walked step, so nothing teleports.
- **Walking along:** only over built sections and gatehouses. A site or a breach splits the
  walkway, and soldiers on either side must go down and round. Crossing to a joined line goes
  through the join point.
- **How the player puts them there:** a garrison's rally flag set on a wall's band. Its soldiers
  form up along the walkway around the flag's s, in a line along it 4 px apart:
  - front-line men on the outer half, bowmen on the inner half;
  - up to three or four abreast as the walkway allows.

  They hold there whatever the mode: they never climb down to chase. Bowmen get `WALL_REACH`
  (now keyed on being up, not on the pixel under them). Spearmen strike over the face: a man at
  d = 5 reaches a skeleton at the face within `SPEAR_REACH` 7.
- **The dead cannot strike a soldier who is up** (question 5). They must burn the section. When a
  section burns down, a soldier on it is simply on the ground where they stand (the pixels under
  them are open now), so nobody moves by magic.
- **Walls are impassable to soldiers on foot.** `step_to`'s `free` changes from
  `!stands_up(c) || is_wall(c)` to `!stands_up(c) || c == M_GATE`. Soldiers go out and in by the
  gatehouses, like everyone.

**Limits of this approach:**
- No path search on the walkway across a breach.
- Soldiers on a wall do not join lances that leave.
- Stairs are only on the inside, so a wall drawn with the wrong side out has its stairs on the
  dead's side. R/F fixes that while placing.

### 3.7 Moat, rebuilt on lines

The moat becomes another kind of line drawn with the same machinery. Its sections are buildings
of `Kind::Moat`, with material `M_MOAT` and banks `M_SITE`, as now.

- **Moat tool, clicking a wall:** the moat runs along the whole joined run of lines, offset
  `WALL_WIDTH/2 + MOAT_GAP + MOAT_DEPTH/2` to the outside. The offset is a polyline (sample +
  normal x offset), which the rasteriser takes as is.
  - It is cut open across each gatehouse, plus 4 px each side.
  - At joins the offset polylines meet, so no extra bend pieces are needed: a good part of
    `moat_along` simply goes away.
- **Moat drawn freely:** the same two-point/handle tool as a wall. The ends seal against
  impassable ground the same way.

### 3.8 The placement tool

State (new, in `Session`) replaces `wall_from`/`wall_press`:
`WallDraft { a, b, handle, stage, grabbed, outside }`.

1. **First point.** Hovering shows a snap ring where the end would land (a wall end, a tower, a
   rock face). Press sets `a`.
2. **Second point.**
   - Drag and release more than 6 px away: `b` is set where released.
   - Release in place: `b` follows the mouse until the next click.
   - The ghost is straight while this goes on.
3. **Shape.** Three markers: `a` and `b` as small squares, the handle as a diamond at the
   curve's middle (it starts at the midpoint).
   - Press on any marker and drag it. The ends snap again; the handle is free.
   - The curve always passes through the handle.
   - Shift held: no snapping.
4. **Live ghost.** Drawn from the very pixels the build will stamp (one function, so the preview
   cannot drift from the result):
   - band pixels tinted green or red, red only where a rule fails;
   - gatehouses outlined, with their passage marked;
   - sealed ends shown filled, free ends as an open ring;
   - stairs as ticks on the inside face;
   - the dead's route, as now.

   A line by the cursor gives the cost: "WALL 312 PX - 10 SECTIONS 100 WOOD - 2 GATEHOUSES
   60 WOOD", in `WARN` if the stores are short (the same check as `ui.rs` `wood_cost() >
   g.wood`).
5. **R/F** flips which side is outside: the stake tips, the stairs and the moat side.
   - Default: the side away from `Game::centre`, as `moat_before` uses.
   - The mouse wheel zooms while a wall is in hand. There is nothing to turn.
6. **Confirm:** Enter or Space, or a left click on the ghost that is not on a marker. This sends
   `Command::PlaceWall { a, bend, b, outside }` (new). Refused, it says why and stays in Shape.
   Accepted, it goes back to step 1. The next press near the end just placed snaps to it, so
   chained walls are a press away.
7. **Cancel:** right click without dragging, or Esc, drops the draft. A second Esc puts the tool
   away, as `Key::Cancel` does now.
8. **Repair:** with the wall tool, clicking the gap of a burnt or bulldozed section (or
   gatehouse) marks that section out again from the line's stored geometry. Nothing to redraw.

`Command::PlaceWall` (sim side) does the whole job: it snaps the ends, generates the band,
gatehouses and stairs, checks every rule, and marks each section and gatehouse as a site, all or
nothing. The UI only calls the same pure function for the ghost.

## 4. Tests

Pure geometry, in `wall.rs` unit tests or `tests/walls.rs` (new):

1. **The curve passes the handle:** point at t = 0.5 equals the handle; ends equal `a` and `b`.
2. **The band is whole:**
   - lines at every 7° from 0 to 180°, and bends up to the minimum radius;
   - every cross row at each 1 px of s has at least `WALL_WIDTH - 1` pixels;
   - a 4-connected pixel flood inside the bounding box cannot get from one side to the other.
3. **Sections partition the band:** n sections, each 0.66 to 1.34 x `WALL_SECTION`, no pixel in
   two, their union the whole band.
4. **Sealing against rock:**
   - a painted `G_MOUNTAIN` block with a hash-jagged face, ends placed 4 to 20 px short of it,
     square and 30° off;
   - each end is `End::Ground`, and no wall pixel lies on rock;
   - a pixel flood round the end is shut.
   - The same against a lake (`G_WATER`).
   - At 70° off, the end is `End::Free` and reported.
5. **Road crossings:**
   - a `G_ROAD` strip across gives exactly one gatehouse, centred on it and facing across;
   - a road under the wall lengthwise gives none;
   - two roads 100 px apart give two, 20 px apart one;
   - a crossing at a sharp bend is slid or refused.

In the sim (`tests/sim.rs`, replacing the four wall tests):

6. **A built wall shuts the way** (port of `walls_shut_the_way_and_gates_open_it`):
   - nav cells closed along the line at several angles;
   - a nav flood from one side does not reach the other in a box closed by the map edge;
   - a gatehouse cut in by hand opens it.
7. **Gatehouse on a road, by itself:** a wall placed across a laid `G_ROAD` gets a gatehouse.
   - A villager's route (`nav.route`) from inside to outside goes through its passage.
   - A skeleton put outside, run for N ticks, never comes inside the line, ends up beside the
     gatehouse, and the gatehouse is burning.
8. **A section burns alone:**
   - bulldoze one section: only its pixels are cleared, both neighbours' pixel counts are
     unchanged;
   - nav opens only in that gap;
   - clicking the gap with the wall tool marks the same section out again.
9. **Built along, not speckled:** a section at 50% has material on exactly the pixels with
   `along < 128`.
10. **Placement rules:** refused over a house, across a bridge, with the centre line over rock
    and over a lake, too sharp, crossing another wall's middle. Accepted over trees (canopy gone,
    `felled` counted), over crops and over marsh.
11. **Joins:**
    - a second wall started 8 px from the first's end starts exactly on it, and the nav is shut
      at the join;
    - a T-join likewise;
    - an end near a tower joins it, shut at the joint.
12. **The ghost is the build:** the pixels the tool previews equal the pixels stamped after
    `place_built`, for a straight wall, a bent one and one sealed against rock.
13. **Moat** (port of `a_moat_follows_its_wall_with_a_gap_at_the_gate`): outside the wall, closed
    along its length round a bend and across a join, open before each gatehouse.

`tests/valley.rs`:

14. **The valley closes with three real walls** (new; the existing world-only test stays):
    - `World::generate(8192, seed)` for seeds 1 to 3, `Game::with_world`, hall at the middle;
    - for each way in, `Command::PlaceWall` from beyond one side to beyond the other, across
      `ways_in` middle along its normal, then `place_built`;
    - each wall's ends are `End::Ground` (rock, or the sea at the shore gap);
    - each way in gets at least one gatehouse, because an old road runs through each;
    - with the gatehouses counted shut (the dead's view: `stands_up`), a flood from the middle
      over the nav grid does not get beyond 2600 px;
    - over `nav.cost` (gatehouses open, the living's view) it does.

On the walkway (phase 4):

15. **Soldiers take the stairs:** a garrison's rally flag on a wall.
    - Its soldiers end on `M_WALK` pixels.
    - No step longer than their pace (the existing `jumps` check).
    - Never on a face pixel, never outside the line.
    - They reach it only by a stair.
16. **Up on the wall, out of reach:** a skeleton held at the outer face for 600 ticks strikes no
    soldier up there. A bowman up there shoots at `BOW_RANGE x WALL_REACH`.
17. **Soldiers on foot do not cross walls:** a lance ordered to a point beyond a wall goes by the
    gatehouse.

If question 6 is taken (phase 5):

18. **No gate, still a raid:** the hall walled in with no gatehouse still gets its raid
    (`find_raid_from` is `Some`). The dead's route ends at a wall section, and they burn it.

## 5. Phases

Each phase ends with `cargo test` green, the docs updated (`military.md` and `gameplay.md`
building rows, `architecture.md` a "Walls as lines" section, `running.md` scenario line) and the
headless `walls` scenario re-shot.

1. **Geometry core.** `src/sim/wall.rs` (new) with only pure functions:
   - the curve, arc-length samples and the band rasteriser;
   - the material from (s, d) and the section split;
   - end sealing (rock, water) and join targets passed in;
   - road crossings and the bend radius.

   Tests 1 to 5. No change to the game.
2. **Walls in the sim, the old pieces gone.**
   - **New:** `Game::lines`, `Building::line` with the call-site branches (§3.1),
     `Command::PlaceWall`, `Kind::Gatehouse` (auto and by hand) replacing `Kind::Gate`, the
     `scan_cell` wall-and-rock fix, and building along s.
   - **Moat** rebuilt on lines.
   - **Soldiers** no longer step over walls (`step_to`).
   - **Removed:** `wall_line`, `wall_curve`, `moat_curve`, `moat_along`, `moat_before`,
     `fit_gate`, `WALL_PIECE`/`WALL_DEPTH`/`MOAT_PIECE`, and the wall branches of
     `Pose::material` and `can_place`.
   - **UI:** today's click-click-drag gesture is kept, now sending `PlaceWall`, so the game stays
     playable.

   Tests 6 to 11, 13 and 14.
3. **The new placement tool.** `WallDraft`: two points, handle marker, live pixel ghost,
   gatehouse and end markers, cost line, R/F for the outside, confirm and cancel, repair a
   breach. Driven headless through `Session` as `headless.rs` already does
   (`session.pick(Tool::Build(Kind::Wall))`). Test 12, and a scripted press-drag-handle-confirm
   in the headless test.
4. **The walkway.**
   - Stairs drawn and recorded.
   - `Soldier::up` (new) and walking along a line.
   - The rally flag on a wall: stand and hold.
   - `WALL_REACH` by being up.
   - The dead cannot strike those up.

   Tests 15 to 17.
5. **The dead break through** (if question 6 says yes).
   - The far field is built over a copy of `nav.cost` in which shut cells with wall pixels cost
     `COST_BREACH` (new, say 240) and are not blocked. One extra pass over the cell grid on the
     background thread that already clones it.
   - `find_raid_from` then always finds a start, and the dead's route shows the weak point.

   Test 18.
6. *(Later, optional.)* The town guards on duty man the walls by gatehouses as they man towers.

## 6. Risks and performance

- **Pixel ownership.** Overlapping pieces today make bulldozing one clear part of its
  neighbours' look. The partition plus restamping neighbours (§3.1) fixes that, and test 8 guards
  it.
- **Nav at the edges.** Band edges and rock joints are where 4 px cells leak. The `scan_cell`
  change is narrow (only cells with wall pixels), but it changes the grid. Run the whole suite:
  the valley and old-roads tests check the grid broadly.
- **Soldier behaviour change.** Soldiers stop walking over walls. No current test relies on it,
  but lances near walls will detour through gatehouses. Watch for lances stuck behind a wall
  with no gatehouse: `detour` gives up when there is no way.
- **Determinism.** Rasterising uses only f32 `* + sqrt`, with a fixed sample order and
  tie-breaking (smallest |d|, then lowest s).
- **Performance.**
  - Ghost: about 40 000 pixel writes and cheap checks a frame at the longest wall.
  - Memory: about 60 KB of pixel lists per 640 px line.
  - Sections are fewer than today's pieces (32 px against 24), so `building_at`'s linear scan
    does not grow.
  - The phase 5 pass is one more O(cells) loop on a background thread every
    `FAR_REFRESH_TICKS`.
- **World generation.** The height-map generator (merged 2026-11-17) decides where rock lies.
  The plan only uses `passable()` and `ways_in`, so it holds; test 14 runs against it.
- **Gatehouse spam** on a busy town's trodden paths (`WEAR_DIRT` 80 counts as road). The merge
  distance and the ghost showing every gatehouse before confirming keep it visible. See
  question 2.

## 7. Open questions (each with a recommended default)

1. **Width:** 16 px in all (12 px walkway, three or four abreast), or 20 px (16 px walkway, four
   shoulder to shoulder)? *Recommend 16.*
2. **What counts as a road for a gatehouse:** any `is_road` ground (old road, or a path worn to
   `WEAR_DIRT`), or only old roads and paths worn to `WEAR_PACKED`? *Recommend `is_road`, merged
   within 48 px. The ghost shows them first, and a gatehouse can be bulldozed and the gap
   repaired as wall.*
3. **Keep a hand-placed gatehouse** (`GATE` button: click a wall to cut one in)? *Recommend yes.*
   Drop the old gate across a road with no wall.
4. **Who walks the walls:** soldiers only, placed by a rally flag on a wall, holding there?
   *Recommend yes; the town guards later (phase 6).*
5. **Can the dead strike soldiers up on a wall?** *Recommend no. They must burn the section, and
   the soldiers on it are then on the ground.*
6. **A wall with no gate anywhere:** today raids simply stop. Should the dead come anyway and
   break through the weakest wall? *Recommend yes (phase 5).*
7. **Longest wall per placement:** *recommend 640 px.* Longer walls are chained by end snapping.
8. **Confirm gesture:** Enter, Space or a click on the ghost; right click or Esc cancels.
   *Recommend as stated.*
9. **Walls on marsh** (today refused as "too wet"): *recommend allowed.* A palisade is staked
   in, and an unwallable marsh would be a hole.
10. **Costs:** 10 wood and 2400 ticks per 32 px section; a gatehouse 30 wood and 4800 ticks.
    *Recommend as stated, tune after play.*
11. **Across a bridge:** *recommend refused.* End the wall at the bank; water seals it.
12. **Sealing against water as well as rock:** needed for the valley's shore gap. *Recommend
    yes.*
13. **Burnt sections leave no ruin shell** for now (`leave_ruin` is skipped for walls).
    *Recommend yes, a charred line later.*

## 8. The owner's answers (2026-11-17)

- **Width:** 16 px (question 1).
- **The dead and walls** (replaces question 6 and phase 5): in the first version the dead do not
  break walls - they are skeletons and climb them, very slowly. Other enemies, later, will break
  walls. A moat slows the dead too, less than a wall. So a wall is impassable to the living (but
  for gatehouses and the stairs to its walkway) and a slow climb for the dead, and a town walled
  in with no gatehouse still gets its raid.
- Everything else as recommended in section 7.

## 9. Phase 4 as built (2026-11-18)

The plan predates companies. What changed in building it:

- **How soldiers are put up:** a company's `MOVE` order onto a built wall, not a garrison's rally
  flag. The company marches to the foot of the nearest stair on that stretch, then its soldiers
  go up.
- **The dead and soldiers up:** the dead below cannot strike them (question 5), but since the
  dead now climb walls (section 8), one on the wall's stakes can. Otherwise soldiers up would be
  untouchable by the dead climbing past them.
- **Riders** are refused: horses do not go up stairs.
- **Joins are not walked:** each line has its own stairs (near both ends whatever the end), so
  soldiers never cross from one line to another along the top.
- **Gatehouses cut by hand** take out a stair where they go and get none of their own; only
  gatehouses put in as the wall is laid get a stair each side.
- **Stairs are left out** over old roads (`G_ROAD`), not over worn paths, so a busy town still
  gets them.
- **Fallback:** a soldier up whose stretch has no stair left climbs down the inner face where
  they stand.


## 10. The rework (2026-12-07): research, a prototype, and the questions

The owner's ask (2026-12-07): a wall drawn with many stops, at any strange angles (a star of
walls), always faces the same way, with a button in its window to swap the side; nicer corners,
"even a small stone tower for the corners"; if it can be done, one continuous line with Bezier
curves all the way, corner towers where it cannot; a right click in the middle of a placed wall
adds a new square to shape it by; the squares pulse a few pixels and stand full size and bold
under the cursor; the "ramparts" go, a stone wall access in their place, a small building of the
same size. **Status: research and prototype done; the owner answered the questions the same day (10.6); phases 1 and 2 built and merged 2026-12-07 (PR #397: one wall per drawn path, one facing, turrets; the tool's squares, right click, pulse and FLIP); phase 3 built 2026-12-07 (wall stairs: a stone flight lying along the wall, 5 stone, set only by the player - a wall is laid with none; `F` turns it), phase 4 built 2026-12-07 (a tower in hand goes exactly onto a turret; a turret where walls meet end to end at a sharp turn; the painted window shows the turrets). 2026-12-07, later, at the owner's word ("a long wall, then a U added to it: small towers on those overlaps"): a whole turret wherever a wall's end sits on another wall, on walls already built too when a save loads - built the same day. Left out still: what 10.4 lists.**

### 10.1 What is wrong today, and why

- **The faces flip.** Every length between two clicks is a wall of its own (`Line`), and each
  picks its outside by itself: the side of its middle that lies away from the village
  (`plan_line`, the `centre()` test); F flips relative to that. A length that points at the
  village is a coin toss, and a chain drawn out in the field turns its battlements and its
  stairs from one side to the other, length by length.
- **The corners are two slabs run into each other.** A joined end is carried half a width into
  the wall it meets (`plan_samples`, `End::Line`): the outer corner is a bare point, the
  flagstones clash, and at a hub (a star of spokes) the bands lie over one another.
- **Stairs pile up at every click.** Each length is laid with a stair near both its ends, so a
  wall of five clicks has ten stairs at its corners, in wood on a stone wall.
- **The walkway stops at every click.** Joins are not walked (section 9): a company up on one
  length cannot pass the corner to the next.
- Seen on the way: the `walls` scenario's `walls_walkway` shot shows nobody on the wall today
  ("0 of 12 soldiers up": the companies lie in their night camp). To be put right when the
  pictures are taken again.

### 10.2 What the prototype showed

A throwaway scenario laid the same clicks four ways. Pictures (4x, the same three paths in each):
[a zigzag](walls/rework_zigzag.png), [a gentle run](walls/rework_gentle.png),
[a fort's three sides](walls/rework_fort.png).

1. **Today:** a wall per length.
2. **Smooth everywhere:** one wall for the whole path; each clicked point rounded by a
   quadratic Bezier that starts up to 40 px before it and ends up to 40 px after, the point its
   control. Straight between.
3. **Smooth, and a turret where it turns sharply:** as 2 where the path turns by less than
   60 degrees; at a sharper turn the wall keeps its corner at the point and a round stone turret
   22 px across stands on it.
4. **Through the points, and a turret where it turns sharply:** a spline that passes through
   every clicked point (centripetal Catmull-Rom); turrets as in 3.

**It can be done, and cheaply:** `Line` keeps only its centre line's samples, and
`plan_samples` already takes any run of samples (the moat along a wall uses it). So one wall
for a whole drawn path needs a new way to make the samples and nothing else underneath: the
band, the sections, the gatehouses at roads, the stairs, the sealing into rock, the moat
along, the walkway, the painted strip and the save all work off the samples as they are. Only
`* + / sqrt` is needed (the turret's ring by squared distance, no angles).

What one wall per path gives besides the look: one facing by construction; stairs only near the
two ends of the whole wall, by its gatehouses and every 96 px; the walkway walked round every
bend and through every turret, so a company can be moved along the whole wall; a moat or stakes
along all of it at one click.

### 10.3 The design recommended

- **One wall per drawn path** (`Command::PlaceWall(kind, points, side)`; `PlaceLine` stays for
  the tests and scenarios). Walls standing in old saves stay as they are.
- **Shape: picture 3.** Straight between the clicks, each point rounded (a quadratic Bezier,
  the code's own `Curve`), a turret where the turn is sharper than `WALL_TURRET_TURN`
  (60 degrees). A wall then reads as built lengths with made corners, and a square dragged far
  out gives a corner tower by itself. Picture 4 passes exactly through the squares but waves
  between uneven clicks (its straight stretches bend); picture 2 pinches the walkway and the
  stairs in a hairpin.
- **The turret comes with the wall**, as a gatehouse comes with a road: no place in the menu,
  no crew, its pixels part of the nearest section (it is built, burns and is mended with it),
  the walkway through it. A turret also where a wall's end joins another wall (a T, a hub of
  spokes), and a small squared pier at a free end. A real tower can still be set on a wall.
- **Facing: one side for the whole path.** By default it carries on the facing of the wall it
  joins; else the side away from the village along most of its length; a path closed on itself
  faces outward. F, and a new FLIP button beside BUILD and DROP, turn the whole path.
- **The tool.** The draft is its points alone (the bend of each length goes).
  - A right click that did not drag, on a length drawn out, puts a new square there; on a
    square, takes it away.
  - The diamond halfway along each length stays as a hint: dragged, it becomes a square.
  - Squares breathe between 5 and 7 px across about once a second; the one under the cursor
    stands at 7 px, twice as thick and brighter.
- **Wall access.** `Kind::Rampart` stays in the code (a kind taken out of the enum is read from
  an old save "as the first", which would turn ramparts standing in a save into another
  building); what changes is its name, its look - dressed stone stringers, flagstone treads, the
  wall's own materials - and its cost, stone in place of wood. The stairs a wall is laid with
  get the same look.

### 10.4 Phases

1. *(Built 2026-12-07.)* **The path in the sim:** samples from points (rounded corners, sharp corners with their
   turret), `PlaceWall`, one facing. Tests: the band whole round every corner at every angle;
   a star and a zigzag face one way; a soldier walks round a corner and through a turret with no
   step longer than their pace; ghost equals build; save and load.
2. *(Built 2026-12-07.)* **The tool:** points only, right click adds and removes, the diamond becomes a square, the
   pulse and the hover, FLIP and F.
3. *(Built 2026-12-07.)* **Wall stairs:** the stone look, the name, 5 stone; lying along the wall, set only by
   the player - a wall is laid with none (the owner's answers, 10.6). An older save's timber
   stairs stand and are climbed as they were.
4. *(Built 2026-12-07, less than planned.)* **Joins and a tower on a turret:**
   - A tower in hand over a turret is set exactly on it (`fit_tower`), its door down the
     middle of the corner's inside, on the ground: the door search finds open ground there
     at every corner a turret stands on (tested at turns of 70, 90 and 120 degrees, the inside
     narrow or wide), up to 20 px from the tower. The owner's "entrance can be done through
     the wall" was read as "the door may lie in the corner between the walls". A way in from
     the walkway was **not** built: it would be a new way for villagers (the town's guards)
     to move. Say if that is what was meant.
   - **Joins** (the owner asked for them by name later the same day, a long wall with a U
     added onto it; his answers: walls already built too, ends on a wall and sharp end
     joins, not crossings): a wall's end that sits on another wall - along its length at
     any angle, or on its end at a turn sharper than 60 degrees - gets a whole turret. The
     standing wall keeps its stones and is never opened; they are laid anew as the turret's
     and laid back when the added wall is pulled down. Carried straight on: none. A save's
     joined walls get theirs on loading.
   - **Left out, each one open:** a turret where a wall is drawn right across another (a
     crossing: the owner's answer); piers at free ends; the walkway walked from one wall
     onto another at a join (each wall is still walked by itself); the gatehouse and
     wall-stairs checks of the wall joined onto do not know the join's turret (a gatehouse
     cut there takes the turret's stones under it; stairs find the turret in their way).
   - The painted window: a corner's turret is the frame's own (`painted_strips` marks no
     turret pixel), as wall stairs are. Before, the painted wall showed no turret at all.
5. *(If wanted.)* **Walls already built:** FLIP on a built wall's card, and reshaping one.

Each with the docs, the `walls` scenario's pictures taken again and the test list.

### 10.5 Open questions (recommended answer first)

1. **Shape:** picture 3 (rounded, turret past 60 degrees), 4 (through the points, turret past
   60 degrees) or 2 (always smooth, no turrets)? *Recommend 3.*
2. **The turret:** part of the wall, for the look and the shut corner only, or a place bowmen
   can be posted? *Recommend part of the wall only.*
3. **FLIP:** in the window of a wall being drawn only, or on a built wall's card too (its
   battlements turned at once, its stairs pulled down and marked out again on the other side)?
   *Recommend the drawn wall now, built walls as phase 5.*
4. **"A placed wall":** the right click that adds a square - on the wall being drawn out
   (before BUILD), or on a wall already built as well (the built wall opened again, what changes
   pulled down and marked out anew)? *Recommend the drawn wall now, built walls as phase 5.*
5. **Wall access:** the name (WALL ACCESS, or WALL STAIRS), and stone in place of the 10 wood
   (4 stone; a wall's section is 20)? *Recommend WALL STAIRS, 4 stone.*
6. **The stairs a wall is laid with:** kept, in the same stone, or none - every way up placed
   by the player? *Recommend kept.*
7. **Taking a square away:** a right click on it? *Recommend yes.*

### 10.6 The owner's answers (2026-12-07)

1. **Shape:** picture 3 - rounded, a turret where it turns by more than 60 degrees.
2. **The turret:** for the look only. "A tower can be placed exactly on top, entrance can be
   done through the wall": a tower in hand near a turret is set on it exactly. (Built with its
   door on the ground in the corner's inside, not a way in from the walkway: 10.4, phase 4.)
3. **FLIP:** only on the wall being drawn.
4. **A right click adds a square:** only on the wall being drawn.
5. **Wall access:** WALL STAIRS, 5 stone.
6. **The stairs a wall is laid with: none.** "Let all stairs be placed by the player to give
   him max freedom. Stairs up on the wall can be along the wall preferably": a wall is laid
   with no stairs; the player's WALL STAIRS lie along the wall's inner face, not out from it.
7. **Taking a square away:** a right click on it.

So phase 3 also takes the wall's own stairs out and turns the stairs to lie along the wall, and
phase 4 sets a tower on a turret. Phase 5 (walls already built) is not wanted.
