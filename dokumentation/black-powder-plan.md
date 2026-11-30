# Black powder

The owner, 2026-11-30: "Lets make an entire new chain of production" - a sulphur mine on rare
sites, a black powder maker, a cannon maker, a bomb forge making fire shells, an explosive
storage, and a cannon tower on the wall: "the new end game weapon", with area damage, aimed at
the middle of the densest of the dead it can reach, "explosion with a fire wave growing out of
it". He left the balance to the builder ("think and do your best").

All of it is behind one switch, **`config::BLACK_POWDER`** (on). Off, none of it is in the
game: its kinds cannot be placed (`Game::locked`) and are not on the build menu
(`ui::menu_tools`), no map gets a sulphur pit (`World::find_nodes`), and its goods are not
shown in the top bar.

## What was decided with the owner

- The player places every one of these buildings; the villagers only staff and supply them.
  (Villagers founding them may come once the balance is known.)
- A fire shell's blast and fire wave harm only the dead.
- Raids gather 30 px beyond the cannon's reach, as they do beyond a ballista's.
- The cannon tower costs 40 stone besides what he named.
- His costs are taken as they are (no `COST_RAISE`).

## The chain

| Building | Cost | Needs first | Jobs | Does |
|---|---|---|---|---|
| Sulphur mine | 60 wood, 60 stone, 80 bricks, 20 iron ingots | a brick kiln and a smelter, both built | 4 | Digs sulphur on a sulphur pit, at a stone quarry's pace (about 21 a day) |
| Black powder maker | 50 wood, 40 stone, 60 bricks | a built sulphur mine | 2 | 2 sulphur + 3 coal + 1 barrel → 1 barrel of black powder; 6 a day |
| Cannon maker | 60 wood, 40 stone, 40 bricks | a built smelter and powder maker | 3 | 35 ingots + 20 wood + 50 coal → 1 cannon in 2 days; keeps material for 2; a small yard in its footprint where cannons wait |
| Bomb forge | 40 wood, 40 stone, 40 bricks | a built powder maker | 2 | 4 ingots + 1 barrel of powder → 4 fire shells; 24 a day |
| Explosive storage | 20 wood, 20 stone | a powder maker | - | A yard and a shed, 24 x 18 px (twice an arrow supply). Gathers and keeps 100 fire shells and 20 barrels of powder |
| Cannon tower | 39 wood, 40 stone, 10 ingots, 1 cannon | a cannon maker | crew 4 | Below |

The costs of the cannon maker, the bomb forge and the explosive storage are the builder's (the
owner gave none).

Goods, appended to `Cargo`: `Sulphur`, `Powder` (BLACK POWDER, by the barrel), `Cannons`,
`FireShells`. All four are kept as any yard good; the explosive storage gathers powder and
shells as an arrow supply gathers arrows.

## The cannon tower

| | Ballista | Cannon tower |
|---|---|---|
| Range | 270 px | 324 px (a fifth more) |
| Fires every | 160 ticks (8 s) | 320 ticks (16 s) with all 4 of its crew; slower in proportion with fewer |
| Damage | 10 to one | 6 to all the dead within 16 px of where it lands, then a fire wave growing from 16 to 28 px over 40 ticks that does 2 to each of the dead it passes |
| Ammunition | 12 bolts | 12 fire shells, 8 meals |
| Aim | the nearest giant, else the nearest | the middle of the densest group in reach, led by its movement |

- Skeletons (3), armoured (6), bloated and hounds die in the blast; necromancers (10) and
  giants (40) are only hurt. In formation (one of the dead to 56 px²) the blast holds about 14
  and the fire's ring about 30 more.
- Against a mass it does about five times a ballista's damage; against a giant under a third.
  The ballista stays the giant-killer.
- It shoots only at a group worth 3 or more (a giant or a necromancer counts as 3), never at
  crows.
- One mine, one powder maker and one bomb forge make 24 shells a day; a tower spends about 8 in
  a raid, raids come every 2 days late on: one chain keeps about 6 towers shooting, and a
  cannon maker adds a tower every 2 days.

## Phases

1. **Done (2026-11-30).** The switch; building costs of four goods (`Kind::build_costs`: iron
   ingots besides wood, stone and bricks); the four goods and their icons; sulphur pits on the
   map; the sulphur mine. See [black-powder/](black-powder/README.md).
2. **Done (2026-11-30).** The black powder maker, the cannon maker, the bomb forge, the
   explosive storage. Set up each on its own for three days (`tests/workplaces.rs`): the powder
   maker made its 10 barrels and stopped, the bomb forge its 60 shells and stopped, the cannon
   maker one cannon.
3. **Done (2026-11-30).** The cannon tower: crew, aim, shell, blast, fire wave, picture.
   In the `cannon` scenario 7 shells felled 60 of 64 skeletons in close order (12, 14, 8, 10,
   4, 3 ...): about 11 a shell while they are massed, as planned. Its two sounds are stand-ins
   (the VM's Stability key was refused): `art-todo.md`.
4. The balance measured with the `assault` scenario; the figures above put right by it.

## Left out on purpose

Villagers founding any of it; cannons anywhere but towers; stores that blow up; harm to one's
own; a ground of its own for sulphur (a pit is a node, drawn where it is).
