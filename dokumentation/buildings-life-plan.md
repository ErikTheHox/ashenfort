# Buildings with more life (research and plan)

Status: plan, 2026-11-17; the owner's first answers are at the end. Built: phase 4's piles (2026-11-18: `Pose::piles`, `piles_pass` - the mill's sacks, the bakery's rack and flour, the brewery's barrel store, the smiths' bars and tools, the smelter's ingots, the well's barrels, the stores' crates by fill; and on 2026-11-18 the rest: the dock's drying racks, the logistics center's hay, the market stall's counter, snow on piles); from phase 5 the dock's nets and its boats upturned on the shore in winter; the dock's smokehouse (a layout, on dry ground); the mine re-layout (the ore yard at the front, the track, the miners' round with the ore cart, `Tip`, `Pick`); the horse farm's pen gate and the breeders' round by it (`Pitch`, grooming), with routes walked as corridors (`Pose::way_to`); phase 3 in full (2026-11-18, PR after #48): the smithy's yard before or beyond the forge, the bakery's oven at its side with its floor (`Peel`, `Knead`), the brewery's two or three vats, two to four tanning pits, the arrowsmith's test lane where it fits (`Shoot`; removed 2026-11-20 - the owner: it looked like a bridge, the arrowsmith should never have it); and phase 3's machinery (layouts in `Pose::span`, `Pose::parts` per layout, radius from parts, `Game::fit_layout` by free ground on placing, on the ghost and for villagers) with the farm on it - silo and shed in six layouts, a water barrel and crates and barrels by the shed (2026-11-18; the smithy, bakery, brewery, leatherworker and arrowsmith layouts not yet, see `dokumentation/farmyards/`); phase 2 in part - the smelter, carpenter and leatherworker on work floors with their rounds and the acts `Saw`, `Stir`, `Scrape` and on 2026-11-18 the rest: the brewery's vat floor (`Stir`), the arrowsmith's lean-to floor and bench (`Whittle`), the mill's sack bay with the miller indoors (`Labour::Inside`), the well's windlass (`Crank`), the gravedigger's spade (`Dig`), with route points and the round's earlier spots for a blocked walk; see `dokumentation/workshops/`; phase 1 for the smithy and the weaponsmith (2026-11-18: the work yard before the forge, its spots and the round, the acts `Pump` and `Crank`, sparks; not yet piles or steam, see `dokumentation/workshops/`); the smoke and glow fixes of phase 0 (2026-11-18: `Pose::chimney_point`, the weaponsmith and brewery smoke, forge glow for the weaponsmith and smelter); the logistics cart jump was fixed earlier (its door in its cart yard). Research of the code on `main` (b1134e4), then
principles, building by building, the shared machinery, phases and open questions.

The owner's ask: the reworked houses gave the world life; plan which other buildings can be made
more dynamic, out of several parts. A blacksmith who walks about outside between the parts of
the smithy, a forge where you can see the smith hammer. Slightly larger buildings are fine if
they bring life.

Already queued, and not re-planned here (section 3 says where they fit): farms with a freer
layout (silo placed freely, a shed, crates and barrels, a water barrel, a bigger footprint, one
farmhouse first); the market as a one-person stall with crates and barrels, built in pairs among
houses. Just added and looked at here only for what is still missing: the charcoal burner, the
smelter, the logistics center's cart yard.

## 1. How buildings work today

**Footprint.** `Kind::parts` (`sim/building.rs`) is a const array of rectangles and discs in
the building's own coordinates (u along the front, v toward the door). `parts()[0]` is the body
with the door in its front edge; `Kind::front` and `find_door` read only that part. `Pose::parts`
swaps in other static arrays for two cases: a bridge's length and a villagers' market
(`MARKET_LOOSE`, `span == 1`). `Pose::radius` uses `Kind::radius`, the reach of the kind's own
parts, and `Pose::pixels` loops within that radius.

**Look.** `Pose::material(style, slots, u, v)` colours each footprint pixel from its local (u, v)
and the part it lies in, matched as `(kind, part index)`. The outline (`M_EDGE`) runs round the
whole shape and between parts, with exceptions for yards (`M_YARD`, posts at the corners) and the
logistics cart yard. `Pose::stamp` writes the materials into `world.cover`; when built it adds
`porch`, `woodbox`, `yard` (things set out about the building: benches, barrels, crates, an
anvil, troughs, pens) and the house `garden`. Yard things are stamped only where `cover <
C_BUILDING`, so they are dropped silently where something else stands. `unstamp` clears the same
things from the same `Pose`, and `game.ruins` redraws a burned building from its `Pose` alone.
So whatever a building looks like must be computable from its `Pose`.

**What made the houses work.** Three things, all in `building.rs` and `sim/mod.rs`:
- `Pose::house_shape`: one of three shapes (L, T, narrow) and a mirror bit from
  `hash2(x, y, 66)`. Not stored: the position is enough.
- `Game::garden_side` (`sim/mod.rs`): at `Game::place`, the garden goes behind, left or right,
  where `Pose::garden` finds the most free ground that grows (plus a little hash so a row does not
  match). Stored in `Pose::span` (0, 1, 2), because the ground around changes later.
- `Pose::yard`: things in the yard picked by hash (`h % 2` a rain barrel, `h % 4 == 3` crates,
  `h % 3 != 0` a washing line).

**Workers.** `Game::start_work` (`sim/npc.rs`) puts every workshop worker (mill, bakery, smithy,
smelter, market, well, brewery, stable, carpenter, weaponsmith, arrowsmith, leatherworker) in
`State::Work` where they arrived - the door point, give or take 1.5 px (`route_hub`) - and sets
`(tx, ty)` to that same spot. `process()` never moves them. `people_pass` (`render/mod.rs`)
then draws `Act::Stand` facing `(tx, ty)`, which is their own position, so they face a hashed
direction. **A smith stands at the door all day, facing a random way.** The only movement is the
bench break (`takes_break`, `Kind::seats`). Miners drift about at random 9-13 px from the middle
(`dig` -> `pick_field_spot`). Farmers, woodcutters, foragers, fishers and the gravedigger already
move and show work (`Act::Sow`, `Mow`, `Chop`, boats).

**Moving within work.** `Game::drift` moves straight at a set speed without wearing the ground
and stops when the next pixel is not `open_px` (`cover < C_BUILDING`, or `M_YARD`). `line_open`
checks a straight line. Farmers, miners, choppers, foragers and pickers all use drift, so this is
the tested way to move about while working without teleporting.

**Acts** (`render/figure.rs`): `Stand`, `Walk`, `Chop`, `Hammer`, `Slash`, `Thrust`, `Shoot`,
`Sow`, `Mow`. A swing is a table of (right, forward, length) frames, with the tool's colours set
in `draw`. `Figure::load` is a colour held in front in both hands.

**Stock you can already see.** Four patterns: a house's woodbox drawn as full as its fuel
(`life.rs`, render only); storage yard crates per good (`yards_pass`, render only); the charcoal
kiln's stack, mound or coal heap from `input`, `kiln`, `stored` (`kilns_pass`, render only); a
mine's yard slots (`material` with `slots`, re-stamped by `restamp` when a slot fills). Carts
stand at stores by count (`clutter_pass`).

**Tight placement squeezes the yard.** Villagers build bakeries, smithies, breweries,
carpenters', mills and warehouses tight (`settle.rs`, `found_at` -> `snug`): turned square to the
nearest building and moved in until two pixels separate them (`free_ground_tight`: two pixels
round the footprint, six before the door). So anything outside the footprint - the smithy's anvil
and trough, the brewery's barrels - can be crowded out and is then simply not stamped. **An
outdoor work area must be part of the footprint, or it is not safe.**

**Things found on the way** (small bugs, worth fixing first):
- Smoke ignores mirroring and house shape. `particles.rs` places it at `Kind::chimney` with its
  own unmirrored formula. Cottages: the chimney is at u = 5 (L, T) or -6 (narrow), mirrored for
  half of them (`material`, `(Kind::House, _)`), but the smoke always rises at u = 5. For a
  narrow cottage that is not mirrored, the smoke rises over the garden bed. A mirrored smithy or
  smelter smokes from the wrong side.
- The smithy's forge glow (`light.rs`, `Kind::Smithy`) uses `x - dy * 17` with no mirror, so a
  mirrored smithy glows on the wrong side.
- The weaponsmith and the brewery have a `chimney()` but are missing from the smoke rate list in
  `particles.rs`, so they never smoke. The weaponsmith and smelter have no forge glow at night.
- Logistics: `take_cart` takes a horse cart at the door, so the cart drawn in the yard row
  (`clutter_pass`, by `goods[HorseCarts]`) disappears and shows up behind the hauler about 30 px
  away. Same for the horse at the rail. By the no-teleporting rule this is a bug.
- `M_YARD` counts as standing up (`stands_up`), so a flat yard throws a shadow (`world_pixel`,
  the shadow test excludes only `M_SITE | M_MOAT`). More work floors would make this show more.

## 2. Principles

What made the houses feel alive, written as rules for every building:

1. **A building is a main part plus parts.** The main part (`parts()[0]`, with the door) never
   changes, so the door, `front()`, the bench and the way in stay where they are. Around it go the
   parts that make the trade readable: a forge, a work yard, an oven, vats, a lean-to, a pen, a
   pile. Some are always there; some are optional or have two or three positions.
2. **Variety from the hash, fit from the ground.** Looks that do not depend on the surroundings
   (roof details, a second vat, which corner the rack is in) come from `hash2(x, y, k)` and are
   not stored, like `house_shape`. Choices that depend on the ground (which side the work yard
   goes on, whether a test lane fits) are made once at placement by free ground, like
   `garden_side`, and stored in the `Pose` so stamp, unstamp, restamp and ruins agree for good.
3. **Work happens outside, where it can be seen.** Every workshop gets one or more **work
   spots**: an open pixel in its own yard where a worker stands, turned toward the work, showing
   an act (hammer, saw, stir, crank, scrape). A worker walks between spots in a loop that tells the
   trade's story (bar from the rack, to the forge, to the anvil, to the trough, onto the rack).
   They walk, so nothing teleports.
4. **The yard is part of the footprint.** Work yards, lean-to floors and work ground are
   footprint parts with a walkable floor (`M_YARD`): the ground is reserved at placement, tight
   building cannot crowd it out, other buildings cannot overlap it, and passers-by do not cut
   through it (the yard costs `COST_YARD` to cross), but the workers can stand on it
   (`open_px` already allows `M_YARD`).
5. **Stock you can see.** What a building holds and makes shows as piles that fill and empty:
   iron bars in the rack as `input`, tools hung as `stored`, sacks, loaves, barrels, hides on a
   frame. Drawn by the renderer from the building's numbers, like the woodbox and the kiln: no
   world writes, no effect on paths.
6. **Bigger is fine, but not wasteful.** A footprint grows only by what a work yard needs
   (typically 8 to 14 px on one side). The main part keeps its size.
7. **Rates do not change.** Walking between spots is for the eye; a workshop makes as much per
   tick as now (see question 1).

## 3. Building by building

Effort: **S** small (a table entry, a few pixels in `material`/`yard`, a spot list), **M** medium
(a new part or layout, spots, piles, maybe a new act), **L** large (new behaviour in the
simulation, or a re-layout). Value: **high / medium / low**. Coordinates are local (u, v), to be
fitted to the pixel when built. "New" marks anything that does not exist yet.

### Smithy (the owner's first)

Today: sooted plank workshop 21x17 (`SMITHY[0]`), a square stone forge 12x12 at its side
(`SMITHY[1]`, embers in the middle), an anvil (2 px of `M_ORE`) set out before the forge and a
quenching trough left of the door (`yard`), a bench, soot marks, forge glow and smoke. Two smiths
stand at the door.

- **Parts.** Workshop (as now) + forge (as now, its fire shown at the mouth toward the yard) +
  **work yard** (new, a floor part of trodden earth with a low rail on its outer sides, open
  toward the door). In the yard: the anvil on a block, the quench trough, a rack for bars and
  finished tools, a heap of coal by the forge. Two layouts by free ground: the yard **before the
  forge** (about `floor(17, 11.5, 6.5, 5.5)`, the smithy 8.5 px deeper on the forge side) or
  **beyond the forge** (about `floor(30, 0, 7, 8)`, 14 px wider). The trough moves from beside the
  door into the yard. Hash: a horseshoe over the door, a grindstone or not, a cart wheel waiting
  to be shod. **M, high.**
- **Work.** The loop per batch (`TOOL_TICKS`, 24 s): take a bar from the rack (carrying it,
  iron colour) -> the forge mouth, working the bellows (new act `Pump`) -> the anvil, `Hammer`
  (exists), with sparks on each blow (render only) -> the trough, quench, a puff of steam (the
  `STEAM` tint already in `particles.rs`) -> hang the tool on the rack. The batch finishes on
  arrival at the rack, so the tool appears as it is hung. The second smith is the striker: the
  same spots, on the other side of the anvil, swinging on the off beat. **M, high.**
- **Stock.** Bars in the rack as `input` (iron), tools on the rack as `stored`, the coal heap by
  `goods[Coal]` if coal is carried there (weaponsmith). **S, medium.**
- **Fixes.** Forge glow and smoke through the pose, so a mirrored smithy is right (section 1).

### Weaponsmith

Today: shingled workshop with a stone forge at its side (`WEAPONSMITH`), a bench; no anvil, no
trough, no soot, no smoke, no glow at night.

- **Parts.** As the smithy (same machinery, offsets from `WEAPONSMITH`), plus a **grindstone**
  in the yard and an **armour stand**. **M, high** (cheap once the smithy is done: **S**).
- **Work.** Smithy loop; when making spears or swords (`Building::making`), a turn at the
  grindstone (new act `Crank`, sparks); armour (`Mail`) hammered on the anvil and hung on the
  stand. **S** on top of the smithy.
- **Stock.** Wood and bars as `input`, finished spears, shields, mail on the stand and rack as
  `stored`, shown by `making`. **S, medium.**
- Add soot marks (`life.rs`, `marks`), smoke and forge glow. **S.**

### Arrowsmith

Today: thatched workshop and a lean-to of drying racks (`ARROWSMITH`), a bench.

- **Parts.** The lean-to becomes a floor part (racks along its back, room to stand); a
  **fletching bench** outside; optional **test lane** (new, about 24 px long, a straw butt at the
  end) only where there is room (chosen at placement). **M, high** - the lane is the showpiece.
- **Work.** Shafts from the racks (carrying) -> the fletching bench (new act `Whittle`, small
  knife strokes) -> now and then, with a bow made, down the lane to shoot at the butt (`Act::Shoot`
  and `Kit::Bow` exist; arrows drawn sticking in the butt). **S** with the lane in place.
- **Stock.** Bundles of shafts on the racks as `input`, sheaves and bows as `stored`. **S.**
- Shavings as ground marks. **S.**

### Leatherworker

*2026-11-18: the tanning pits moved to the new tannery (great vats, `TANNERY_SPOTS`); the
leatherworker's floor is now a cutting table and a sewing bench, and it works leather, not hides.*

Today: shingled workshop and a frame of poles with hides stretched on it (`LEATHERWORKER[1]`),
a bench.

- **Parts.** Frame (as now) + **tanning pits** (new, two to four small round pits of dark
  liquor, how many by hash) on a work floor + a scraping beam. Pits beside or behind by free
  ground. **M, medium.**
- **Work.** Hides out of the pits (carrying, wet) -> the beam, scraping (new act `Scrape`) ->
  the frame to stretch -> a stir of the pits (new act `Stir`). **S** once the parts exist.
- **Stock.** Hides on the frame as `input` (up to the frame's slots), finished armour as
  `stored`. **S.**

### Carpenter

Today: plank workshop and an open lean-to with a sawhorse and a log across it (`CARPENTER[1]`,
drawn as a plank floor but blocking), two barrels and a cart's frame before the door, boards
stacked at the end, chips.

- **Parts.** The lean-to becomes a walkable floor with the sawhorse on it; a **timber stack**
  (new part or pile) behind the lean-to; the cart frame moves into a small **wheelwright's yard**
  before the door when the shop makes carts. **M, high.**
- **Work.** Log from the stack -> the sawhorse, `Saw` (new act) -> the bench at the door,
  planing (`Saw` with a short stroke) -> for barrels, hooping at the barrel (`Hammer`); for carts,
  hammering at the cart. Which spots are used follows `Building::making`. **S** once the floor
  exists.
- **Stock.** Boards as `input` (wood); finished barrels, a hand cart or a horse cart standing in
  the yard as `stored` - the cart and wagon sprites already exist (`hand_cart`, `wagon`). Seeing
  the finished cart stand there until it is taken away is a strong picture. **S, high.**

### Mill and drain mill

Today: round tower under a red cap, a shed (`MILL[1]`), sails or a water wheel turning
(`sails_pass`), three sacks by the door, flour marks. Two millers at the door. A drain mill has
nobody while it drains.

- **Parts.** Sack bay (new, small floor before the shed) with a hoist beam over it; hash: a
  millstone leaning on the shed. **S, medium.**
- **Work.** Carry a grain sack from the bay into the door (inside spot, see 4.3) and come out
  with flour to the bay. Mostly walking with a load. **S.**
- **Stock.** Grain sacks (gold) as `input`, flour sacks (white) as `stored`, side by side, so
  the flow through the mill is visible. **S, medium.**

### Bakery

Today: shingled bakehouse, a round oven behind (`BAKERY[1]`) with its fire showing, firewood
beside the oven, flour marks, oven glow and smoke. The oven is behind the house, so a baker could
only reach it by walking round.

- **Parts.** Oven **beside** the bakehouse (moved from behind; the side chosen by free ground,
  through the mirror) with a small work floor before its mouth; a **woodshed** lean-to by the oven
  (hash); a **cooling rack** at the front. **M, high.**
- **Work.** Wood from the shed into the oven -> the peel at the oven mouth (new act `Peel`: a
  long paddle pushed in and drawn out, like `Thrust`) -> loaves to the rack. In summer a kneading
  table outside (new act `Knead`). **S** once the parts exist.
- **Stock.** Loaves on the rack as `stored`, flour sacks as `input`, the woodpile by hash. **S.**

### Brewery

Today: plank brewhouse with a chimney, two copper vats beside it (`BREWERY[1..2]`), three barrels
in front. No smoke (missing from the rate list).

- **Parts.** Vats on a work floor (new floor part round them), two or three vats by hash and
  room; a **barrel store** (new pile area) where empty barrels come in and full ones wait; a hop
  rack (hash). **M, high.**
- **Work.** Stir at a vat (new act `Stir`; steam off the mash) -> roll a filled barrel to the
  store (walking with a barrel load) -> fetch an empty barrel. **S** once the floor exists.
- **Stock.** Empty barrels as `goods[Barrels]` (it waits for them already), full ones as
  `stored`; barley or honey sacks as `input`. **S, medium.**
- Smoke while someone works. **S.**

### Smelter (just added)

Today: sooted plank workshop and a round stone furnace with a glow at its mouth (`SMELTER`), a
bench, smoke. No glow at night, no yard things.

- **Parts.** Work floor before the furnace (new) with an **ore heap**, a **coal heap** and a
  **slag heap** (hash grows it a little with `made[0]`, capped). **M, high.**
- **Work.** Ore basket from the heap to the furnace mouth -> bellows (`Pump`) -> tap the ingot
  -> stack it. **S** once the floor exists.
- **Stock.** Ore heap as `input`, coal heap as `goods[Coal]`, ingots stacked as `stored` (iron
  bars, `load_colour(Iron)`). **S.**
- Furnace glow at night, soot marks. **S.**

### Charcoal burner (just added)

Today: canvas tent, the kiln drawn as stacked wood, a smouldering mound or a coal heap
(`kilns_pass`), smoke while burning. The burner fells trees and stacks the kiln; while it burns
he is let go.

- **Work.** The burner sets each load down on the kiln from its edge (spot on the kiln's rim,
  a short set-down act) instead of arriving at the door. **S, medium.**
- **Parts/hash.** A heap of turf beside the kiln for covering it, a rake. Ash marks round the
  kiln. **S, low.**
- Nothing larger: it already shows its stock well.

### Woodcutter

Today: shingled cabin, the cutting line of logs between poles, a woodpile behind, a chopping
block; chips. Woodcutters chop in the forest (`Act::Chop`) and carry logs to a store.

- Already the liveliest trade. **Proposal:** a **sawpit** or sawhorse beside the cutting line
  (hash), and the woodpile behind the cabin filling with the village's spare wood only for looks.
  **S, low.** Not before the workshops.

### Forager (hunter's hut)

Today: thatched round hut, a tent of hides, a rack of hides drying, blood marks. Foragers roam.

- **Proposal:** a **smoking rack** (meat over a small smoky fire, smoke while it holds meat) and
  baskets of berries at the door. **S, low.**

### Fishing dock

Today: hut, deck and pier of walkable planks, two boats that row out (`boats_pass`), barrels and
crates, guts marks. Fishers row; in winter there is no fishing.

- **Parts.** **Net racks** on the deck (nets hung in the evening and all winter); a
  **smokehouse** (new optional part on the bank, by free ground) with smoke while it holds fish.
  **M, medium.**
- **Look.** In winter the boats lie upturned on the deck instead of moored on the ice. **S,
  medium.**
- **Stock.** Fish on drying racks by the day's catch (`made[0]`). **S.**

### Mines (stone, coal, iron)

Today: stone shaft house, the ore yard behind it with three slots that fill (`restamp`), the
headframe with its wheel, a tool shed, an ore cart and pit props before the door, crates, the
horse gin with its pair walking (`horses_pass`). Miners drift at random round the middle.

- The ore yard is behind the shaft house, boxed in by the shed and the headframe (gaps of a
  pixel or less), so nobody can walk to it. **Proposal:** a re-layout with the ore yard at one side
  of the front, and a short track from the shaft door to it; miners push the ore cart (drawn
  with the miner, like a hauler's cart) from the shaft to the yard and tip it (new act `Pitch`),
  others pick at the spoil (`Chop` with a pick head). **L, medium.** Mines already have the gin;
  do this late.

### Horse farm (stable)

Today: stable and hay barn, a fenced pen (a circle, radius 22.5, no gap) with bales, horses
walking to the bales in pairs, a trough and hay in front. The breeder stands at the door. (The
pen's clearers walk through the fence today: `drift` lets anyone over `C_FENCE`.)

- **Parts.** A **gate** in the pen fence toward the stable (like the graveyard's); a **muck
  heap** behind the stable (hash); a tack shed (hash). **S, medium.**
- **Work.** Hay from the barn's loft door -> through the gate to a bale (fork, new act `Pitch`)
  -> the trough with a bucket -> a horse to groom (stand by it, short strokes). **M, medium.**

### Logistics center (cart yard just added)

Today: cart shed, stable behind, the cart yard with horse carts in rows, a rail with horses and
hay.

- **Work (no-teleport fix).** A hauler setting out with a horse cart walks into the cart yard
  to the cart's row, the horse from the rail is led to the shafts, and they drive out. The yard
  row shows empty only when the cart leaves. Coming back, the cart is driven into its row before
  it counts. **M, high** - it is a teleport today.
- **Stock.** Hay in the stable's loft door as `goods[Hay]`. **S.**

### Tavern

Today: inn, storehouse, stable; drinking yard of tables, lanterns, the hitching rail with
travellers' horses. It has no workers (`Kind::jobs` is 0).

- Without a worker there is nobody to animate, and drawing one who is not in the simulation is
  against its spirit. **Proposal (owner's choice, question 5):** a tavern keeper job: in the
  evening, rolls a barrel from the storehouse, carries mugs to occupied tables. **L, medium.**
- Without that: barrels at the storehouse by the village's ale stock. **S, low.**

### Warehouse and storehouse

Today: long plank shed with beams; crates and barrels by the door, fixed; carts parked at the
sides by count (`clutter_pass`). No workers; haulers come and go.

- **Stock.** The crates and barrels before the door show how full it is and of what (sacks for
  grain and flour, barrels for ale, fish, meat, crates for the rest), drawn like the storage yard's
  crates. **S, medium.** A hoist beam over the door (hash). **S, low.**

### Well

Today: stone ring, windlass beam, a bucket barrel, mud and puddles. The keeper stands at the
door.

- **Work.** The keeper at the end of the windlass beam, cranking (new act `Crank`), the bucket
  coming up (a pixel moving along the beam), then filling a barrel. **S, medium.**
- **Stock.** Full water barrels beside the well as `stored`. **S.**

### Fire pit

Today: embers in ash, a ring of stone, four benches; seats; glow and smoke. No worker.

- A cooking pot on a tripod over the fire at mealtimes, a stack of firewood by its fuel. **S,
  low.**

### Graveyard

Today: a standing stone, the fenced ground; the gravedigger walks and digs (drawn as `Chop`).

- A spade (new act `Dig`: the blade in, earth thrown aside), a heap of fresh earth beside the
  open grave while it is dug, a small tool lean-to by the stone (hash). **S, medium.**

### Farm (queued by the owner)

The queued farm rework is this plan applied to the farm: the silo is an optional part placed by
free ground (several candidate places round the barn, stored in the pose), the shed and the
farmhouse are parts, the crates and barrels and the water barrel are yard things and piles. Work
spots fit the winter: spinning at the shed door, feeding the animals, carrying milk. Build it on
the layout machinery (phase 3), not before.

### Market (queued by the owner)

The one-person stall is a main part with yard things round it; the keeper gets one work spot
behind the counter, facing the street; the crates and barrels are piles that fill with the
stall's `goods`. The pairs among houses are a `settle.rs` matter. Fits after phase 3/4.

### Not in scope

Town hall, town house, houses, storage yards, garrisons, war stable, armory, arrow supply,
tower, walls, chamber of war, field camp: either no workers, or already busy (drill, horses,
crates per good). Nothing proposed.

## 4. Shared machinery

### 4.1 Layouts: optional parts stored in the pose

- **Where the choice is kept.** Reuse `Pose::span` as the per-kind layout byte (new meaning
  for the kinds that get layouts; bridges, villagers' markets and cottages keep theirs). A new
  field would touch about 90 `Pose { .. }` literals in `src/` and `tests/`; `span` already means
  something different per kind. A small accessor (new, `Pose::layout`) names it. `mirror` stays
  what R/F sets, and also what the automatic choice sets for villager-built ones (see below).
- **Static parts per layout.** `Pose::parts` already picks static arrays for bridges and markets.
  Add a match on `(kind, layout)` returning one of a few const arrays per kind (`SMITHY_FRONT`,
  `SMITHY_SIDE`, ...). The order is fixed: main part first, then the fixed parts, then the
  optional ones, so `material`'s `(kind, part)` match keeps working.
- **Radius.** `Pose::radius` must come from `self.parts()` (it uses `Kind::radius` now), or
  `pixels`, `can_place` and the ghost will clip the new parts. The other `Kind::radius` callers
  (flames and smoke of a burning building, its light, the cheering and watching reach, stall and
  house spacing, play spots) can keep the kind's figure, taken as its largest layout.
- **Choosing.** A new `Game::fit_layout(pose)`, the general form of `garden_side`: for each
  candidate layout (and mirror, for a villager-built one), keep those that pass `can_place`,
  score each by free ground under its optional parts (`cover == C_NONE`, not road, not water)
  plus a little hash, take the best. Called in `Game::place` **before** `check_place` (the house
  garden is chosen after, which is fine for it because the garden is not footprint). The UI
  calls it on the ghost as it already does `fit_bridge` and `fit_gate` (`ui.rs`, the build tool),
  so the ghost shows the layout that will be built.
- **Tight placement.** `snug` moves the whole footprint in toward a neighbour. The layout must
  be fixed first, with the work yard on the side away from that neighbour (mirror chosen so),
  then snugged with its full footprint. `free_ground` and `free_ground_tight` already loop over
  `pose.pixels`, so they see the parts once `radius` is right.
- **Door.** Unchanged: the main part never changes and work yards keep clear of the six pixels
  before the door that `free_ground_tight` keeps open.
- **R/F.** `Kind::symmetric` reads `Kind::parts`; only kinds that are asymmetric already get
  layouts, so R/F keeps mirroring them.

### 4.2 Work floors

- `Part` gets a `floor` flag (new; a const fn `floor(u, v, hw, hd)` beside `rect` and `disc`).
  `material` draws floor pixels as `M_YARD` (with posts or a rail on the outer edges, as the
  logistics cart yard does now) and draws the things standing in it - anvil, trough, sawhorse,
  vats - as blocking materials at fixed pixels.
- `open_px` and `nav.rs` already treat `M_YARD` right: workers can stand on it, it costs
  `COST_YARD` to cross, so paths go round. Other buildings cannot overlap it.
- Add `M_YARD` to the flat things in the shadow test (`world_pixel`, beside `M_SITE | M_MOAT`)
  so floors and storage yards stop throwing shadows.

### 4.3 Work spots and the walk between them

- **Spots** (new): `Pose::work_spots() -> Vec<Spot>`, in the building's own terms, mirror and
  layout aware like `Kind::seats` but on the pose. A spot has: where to stand, where to look, a
  `Labour` (new sim-side enum: `Hammer`, `Pump`, `Saw`, `Stir`, `Scrape`, `Crank`, `Peel`,
  `Knead`, `Pitch`, `Dig`, `Shoot`, `Fetch`, `Inside`), what is carried on the way there (a
  `Cargo`, or none), its share of the cycle, and a second position for the second worker (the
  striker opposite the smith). The sim does not depend on the renderer, so `Labour` lives in
  `sim/building.rs` and the renderer maps it to a `figure::Act`.
- **The loop** (new, in `process()`): the cycle is the batch (`ticks` from the recipe, never
  shorter than a minimum, so a mill's 60-tick batch spans several); the spot is
  `n.work % cycle` against the shares. When it changes, set `(n.tx, n.ty)` and `n.look`, and
  `drift` at about 0.6 px a tick. The last spot (hang the tool, stack the ingot) is where the
  batch finishes, so the made thing appears as it is put down. No new `Npc` field: the spot
  follows from `n.work`, which `start_work` already resets.
- **No teleporting.** Drift moves under a pixel a tick and stops at anything solid. Spots and
  the legs between them lie on the building's own floor, which nothing else can occupy. The
  first leg (door point to first spot) and the last (back to the door before leaving for a sack
  or for the evening) must be open straight lines; a test checks that for every layout, mirror and
  four turns. A spot behind a building is allowed only with a via point; layouts are designed so
  work is at the front or the sides.
- **Inside** (new labour): a spot at the door where the worker is not drawn, for indoor work
  (milling, kneading), short spells only. The door lamp already burns while someone works.
- **Rates.** Work counts every tick at work, wherever they are in the loop: no change to any
  number in `config.rs`.

### 4.4 New acts

In `render/figure.rs`, each a frame table and a colour arm in `draw`, about 5-10 lines each:
`Saw` (blade drawn back and forth), `Stir` (paddle round), `Pump` (short down-up, both hands),
`Crank` (hand round a circle), `Scrape` (short strokes left and right), `Peel` (long paddle in and
out), `Knead` (hands pressing the load in turn), `Pitch` (fork or shovel in, up and thrown aside),
`Dig` (spade, earth thrown). `Hammer`, `Chop`, `Shoot` and walking with a load exist.

`people_pass`: a worker in `State::Work` at a workshop who is not at the target walks (`Act::Walk`
facing it, with the load); at the target, the spot's act facing `n.look`. The spot is found from
the target point (a few spots per building). Sparks: on `Hammer`'s down frame (and `Crank` at a
grindstone) one to three bright pixels at the anvil (`frame.glow`). Steam at the trough and the
vats through the existing `STEAM` tint.

### 4.5 Stock you can see

`Pose::piles()` (new): a list of pile places in the building's own terms, each with a grid of
cells, what it shows (`input`, `stored`, or `goods[c]`) and how (crates, sacks, bars, barrels,
loaves, hides). One render pass (new `piles_pass`, beside `yards_pass` and `kilns_pass`) fills the
cells by count, using `load_colour` for the goods. Render only: no `cover` writes, no effect on
paths, no `restamp`. Piles sit on the work floor, away from the spots.

### 4.6 Chimneys, glow, smoke through the pose

`Pose::chimney()` (new, replacing the use of `Kind::chimney` in `particles.rs`) returns the world
point through `Pose::world`, so mirroring and the cottage shapes are right. The same for the
forge and oven glow in `light.rs`. Add the weaponsmith and brewery to the smoke list, and smoke
from workshops only while someone works there (as the door lamp does).

### 4.7 Tests (`tests/sim.rs` and unit tests in `building.rs`)

Few, broad:
- **Stamp and unstamp agree**: for every kind, layout, mirror and four turns on a blank world,
  stamp built then unstamp leaves no `cover >= C_BUILDING`, porch, yard thing or garden pixel.
- **Spots are reachable**: for the same set, every spot is `open_px`, and each leg (door point
  -> first spot -> ... -> last -> door point) is `line_open`.
- **The yard goes where the room is**: a smithy marked against a wall on one side gets its work
  yard on the other (like the garden side).
- **A smith walks his loop**: a smithy at work for a few batches; each smith visits at least
  three different spots, and tools are made at the same rate as before.
- **Extend `nobody_teleports`** with a smithy and a carpenter in its village, and a logistics
  center once the cart-yard walk is in.
- **Mirrored chimney**: the smoke point of a mirrored smithy and of each cottage shape lies on a
  chimney pixel.
- Existing: `simulation_is_deterministic`, `flipped_buildings_stand_mirrored`,
  `villagers_sit_by_the_fire_and_take_breaks`, `workshops_and_docks_feed_the_village`.

And a headless scenario (new, `workshops`) with each workshop at work by day and by night, for
screenshots in a new `dokumentation/` folder, as the earlier work did.

## 5. Phases

Each one ships on its own, with its tests, its screenshots and its rows in `gameplay.md`
(building table) and `architecture.md` (Villagers, Renderer) brought up to date.

0. **Fixes found** (S). `Pose::chimney` and the glow through the pose; weaponsmith and brewery
   smoke; `M_YARD` flat in the shadow test. Small, and the house rework's smoke is wrong today.
1. **The smithy and the weaponsmith** (M). Floor parts, work spots, the loop in `process()`,
   `Labour`, the acts `Pump` and `Crank`, sparks and steam, the `people_pass` mapping, `piles` for
   bars and tools, `Pose::radius` from parts. One layout each (yard before the forge), no choice
   yet. This builds all the machinery on the trade the owner asked for first.
2. **The other workshops on the parts they have** (M). Carpenter (lean-to floor, `Saw`, the
   finished cart standing in the yard), brewery (vat floor, `Stir`), smelter (floor, heaps,
   `Pump`), leatherworker (`Scrape`), arrowsmith (fletching bench, `Shoot` at a butt if the
   footprint allows it in one layout), well (`Crank`), mill (sacks, `Inside`), gravedigger (`Dig`).
   Most of the value for little new code.
3. **Layouts** (M). `fit_layout`, layouts in `span`, the ghost, the snug order. Smithy front or
   side; bakery oven at the side (then the bakery's work, `Peel`, `Knead`); brewery two or three
   vats; leatherworker pits; arrowsmith test lane where it fits. **Then the queued farm rework**
   on the same machinery.
4. **Stock everywhere** (S each). Mill sacks in and out, bread rack, barrel store, warehouse and
   storehouse crates by fill, well barrels, dock fish racks, hay at the logistics center. **The
   queued market stall** fits here.
5. **Bigger behaviours** (M-L). Logistics haulers walk to their cart (teleport fix: could move
   up to phase 1 if the owner wants teleports gone first), the horse farm's gate and stable hand,
   dock nets, boats upturned in winter, smokehouse, the mine re-layout and ore cart, the tavern
   keeper if wanted.

## 6. Open questions (each with a recommended default)

1. **Does walking between spots cost work?** Real time spent walking would slow every workshop
   and shift the balance. *Default: no - the work counts every tick, the walking is for the
   eye.*
2. **Who picks a layout for a building the player places?** Automatic by free ground, as the
   garden is, or the player choosing (R/F cycling layouts)? *Default: automatic, shown on the
   ghost; R/F keeps mirroring.*
3. **How much bigger may workshops get?** The proposals add 8-14 px on one side (the smithy
   8.5 px deeper or 14 px wider). Villages pack a little looser. *Default: yes, up to about a third
   more ground per workshop.*
4. **Indoor work.** Should workers sometimes step inside out of sight (milling, kneading), or
   always be seen working outside? *Default: outside nearly all the time; short spells inside
   where the trade is indoor (mill, bakery), so the door is used.*
5. **Tavern keeper.** A new job takes one villager from other work for every tavern. *Default:
   not now; the tavern has its guests and horses. Revisit after phase 4.*
6. **Mine re-layout.** The ore yard to the front so miners can push the ore cart: a visible
   change to a building that already works. *Default: last, after the workshops.*
7. **Logistics cart jump.** Fix with the other teleports at once (phase 1), or in phase 5?
   *Default: phase 1, as the standing rule says teleports are bugs.*
8. **Snow on piles.** Render-only piles get no snow from the world. *Default: whiten their top
   row while snow lies (cheap).*

## The owner's answers (2026-11-17)

- Walking between work spots is only for the eye: rates stay as they are.
- Workshops may grow by 8-14 px on one side for a work yard, chosen by free ground when placed.
- Order: the wall rework first, then the rest.
