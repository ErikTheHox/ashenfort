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
| Sulphur quarry (sulphur mine till 2026-11-30) | 60 wood, 60 stone, 80 bricks, 40 iron ingots (20 till 2026-12-04) | a brick kiln and a smelter, both built | 4 | Digs sulphur on a sulphur pit, at a stone quarry's pace (about 21 a day). An open quarry round the pit, set on its middle and turned only round it (the owner's, 2026-11-30: `gameplay.md`) |
| Black powder maker | 50 wood, 40 stone, 60 bricks, 20 iron ingots (since 2026-12-04) | a built sulphur mine | 2 | 2 sulphur + 3 coal + 1 barrel → 1 barrel of black powder; 6 a day |
| Cannon maker | 60 wood, 40 stone, 40 bricks, 30 iron ingots (since 2026-12-04) | a built smelter and powder maker | 3 | 35 ingots + 20 wood + 50 coal → 1 cannon in 2 days; keeps material for 2; a small yard in its footprint where cannons wait |
| Bomb forge | 40 wood, 40 stone, 40 bricks | a built powder maker | 2 | 4 ingots + 1 barrel of powder → 4 fire shells; 24 a day |
| Explosive storage | 20 wood, 20 stone | a powder maker | - | A yard and a shed, 24 x 18 px (twice an arrow supply). Gathers and keeps 100 fire shells and 20 barrels of powder |
| Cannon tower | 40 wood (39 till 2026-12-01), 40 stone, 10 ingots, 1 cannon | a cannon maker | crew 4 | Below |

The costs of the cannon maker, the bomb forge and the explosive storage are the builder's (the
owner gave none).

Goods, appended to `Cargo`: `Sulphur`, `Powder` (BLACK POWDER, by the barrel), `Cannons`,
`FireShells`. All four are kept as any yard good; the explosive storage gathers powder and
shells as an arrow supply gathers arrows.

## The cannon tower

| | Ballista | Cannon tower |
|---|---|---|
| Range | 270 px | 324 px (a fifth more) |
| Fires every | 160 ticks (8 s) | 240 ticks (12 s; 16 s till 2026-12-04) with all 4 of its crew; slower in proportion with fewer |
| Damage | 10 to one | 6 to the ten nearest of the dead within 10 px of where it lands, then a fire wave growing from 10 to 18 px over 40 ticks (12 since 2026-12-04) that does 2 to the first ten it reaches (16 and 28 px till the owner's change, 2026-11-30; 12 and 20 px later that day) |
| Ammunition | 12 bolts | 12 fire shells, 8 meals |
| Aim | the nearest giant, else the nearest | the middle of the densest group in reach, led by how the group moves |

- Skeletons (3), armoured (6), bloated and hounds die in the blast; necromancers (10) and
  giants (40) are only hurt.
- It shoots only at three or more of the dead, never at crows, never at a giant alone: the
  ballista stays the giant-killer.
- One mine, one powder maker and one bomb forge make 24 shells a day; a cannon maker adds a
  tower every 2 days.

### Measured (2026-11-30, the `cannon` and `assault` scenarios)

With the rings at 10 and 18 px (the owner, late that day), the rest as below:

| What | Result |
|---|---|
| 64 skeletons in close order, one tower out of their way | 9 shells felled 58: 7, 8, 8, 6, 8, 7, 7, 4, then none |
| 300 at a walled town, 3 cannon towers on the wall | 32 shells, 298 felled; no tower brought down |
| 1,000, 6 cannon towers, their 72 shells | 72 shells, 815 felled; none brought down |
| 120 coming on, the densest blast (`blastsize`) | 8 in the blast ring, 20 in the fire's (10 and 24 with 12 and 20 px); 27 and 49 at the wall (34 and 57) |

A shell fells about one fewer in the open; at a wall, where `CANNON_MOST` caps it at ten,
hardly fewer. The 300 still fall to three towers, with two shells more.

With the rings at 12 and 20 px, the towers able to be torn down - but on a wall, from before it,
only by a giant (all three changes later that day):

| What | Result |
|---|---|
| 64 skeletons in close order, one tower out of their way | 9 shells felled 61: 8, 9, 9, 8, 8, then fewer |
| 300 at a walled town, 3 cannon towers on the wall | 30 shells, 298 felled; no tower brought down |
| 1,000, 6 cannon towers, their 72 shells | 72 shells, 843 felled; none brought down |
| 1,000, 6 cannon towers, shells never short | 96 shells, 994 felled |
| 1,000 and 13 giants, 6 cannon towers | 67 shells, 675 felled; the giants clubbed every tower down between ticks 4,489 and 6,027 |

For a few hours of that day, with the towers breakable from every side, every cannon tower fell
about 800 ticks after the first of the dead came to the wall - after 5 or 6 shells, 3 towers
felling 170 of 300 and 6 towers 362 of 1,000. Now the giants are what brings a tower down:
the ballistas' work.

Before those two changes, with rings of 16 and 28 px and a cannon tower nothing could harm:

| What | Result |
|---|---|
| 300 at a walled town, 3 towers, their 36 shells | 26 shells, 294 felled: 11.3 a shell |
| 1,000, 6 towers, their 72 shells | all 72 shot, 902 felled: 12.5 a shell |
| 1,000 and 13 giants, 6 towers, their 72 shells | 851 felled, 11.8 a shell; every giant left standing |

**What the measuring changed.** As first built, a blast harmed every one of the dead within
16 px and its fire every one it passed. In the open that was the 10 to 14 a shell the plan
aimed at; at a wall, where the dead pack two and three times as close, it was 21 to 43, and
three towers alone ended a raid of a thousand with 23 shells. Hence the two limits
(`CANNON_MOST`, `CANNON_BURN_MOST`: ten each). And a giant counted as three of the dead, to
be worth a shell: the towers then spent seven shells on every giant left alone (147 shells
where 83 did, 6.9 felled a shell). Now each of the dead counts as one.

## Phases

1. **Done (2026-11-30).** The switch; building costs of four goods (`Kind::build_costs`: iron
   ingots besides wood, stone and bricks); the four goods and their icons; sulphur pits on the
   map; the sulphur mine. See [black-powder/](black-powder/README.md).
2. **Done (2026-11-30).** The black powder maker, the cannon maker, the bomb forge, the
   explosive storage. Set up each on its own for three days (`tests/workplaces.rs`): the powder
   maker made its 10 barrels and stopped, the bomb forge its 60 shells and stopped, the cannon
   maker one cannon.
3. **Done (2026-11-30).** The cannon tower: crew, aim, shell, blast, fire wave, picture.
   Its two sounds, the shot and the shell's burst (`cannon.ogg`, `blast.ogg`), were stand-ins
   till later that day, when a new Stability key made them. Made again 2026-12-01 as
   explosions with more bass (the owner, 2026-11-30: "the cannon needs more bass", "just make
   it an explosion sound, this is strange" - an iron drum and a bonfire's whoosh till then).
   Stability's moderation refuses "cannon", "explosion" and "gunpowder" in a prompt, so
   `tools/sounds.txt` says what is heard: a huge deep bass boom like a close thunderclap. The
   shot's bass is 4 dB up and the burst's 7, at the loudness each had; the shot came with
   little above 2 kHz, a boom with no crack.
4. **Done (2026-11-30).** The balance measured with the `assault` scenario (`AF_CANNONS`,
   `AF_REFILL`) and put right by it: *Measured*, above.

## Left out on purpose

Villagers founding any of it; cannons anywhere but towers; stores that blow up; harm to one's
own; a ground of its own for sulphur (a pit is a node, drawn where it is).

Saltpetre, the main ingredient of real black powder and missing from this chain: a plan in
[saltpetre-plan.md](saltpetre-plan.md) (2026-12-01, not built).
