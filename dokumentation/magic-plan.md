# Magic - plan (2026-12-01, not built)

The owner, 2026-12-01: "Lets reserch how we can add magic to the game. i think right now mining
blue crystals, these then need to be infused with mana in a magic circkle, or a stone circkle,
then a mage tower on person using it, but this would not increase the complexity like the
cannons did, so hwo can we do this or is there some else weapon we can use requireing the entire
explosive chain line. what can be th max tier wepon fo the game". The plan below was put to him
and he said "yes write up the magic-plan". Nothing of it is built yet.

The roadmap has had it from the start: "Crystal mines" and "A pagan religion: stone circles and
holy places in nature" (milestone 2), "Magic fuelled by crystals" (milestone 4), and in the
owner's first prompt, "Magic exist but requires resources like crystals that will be mined like
iron and stone and coal".

## The idea in short

Crystal → stone circle → mage tower is three steps with one new input: shallower than black
powder. It is made deeper by two links into chains the town already has, not by more buildings:

1. **Crystals are blasted out of the rock with black powder.** All of magic then stands on the
   whole explosive chain (sulphur, coal, barrels, powder), and the crystal mine and the bomb
   forge draw on the same powder.
2. **The stone circle charges the crystals with ale, by night.** That pulls in the brewery's
   chain (barley, honey or potatoes, barrels) and takes ale from the taverns, where it buys
   contentment and `TAVERN_FIGHT` (+10% damage for soldiers).

The top weapon, the **thunder mortar**, then takes from both: a cannon's iron, the bomb forge's
powder and the circle's mana.

## What magic is for

The cannon tower already answers masses. Three gaps are open today:

- **Necromancers: nothing aims at them.** One walks behind its raid, raising the fallen within
  `NECRO_REACH` (120 px) and keeping `NECRO_KEEP_OFF` (70 px) from soldiers (`dead.rs`,
  `conjure`). Its answers in `enemies-plan.md` were riders and cavalry, gone with the war stable
  (2026-11-26), and the gravedigger, gone with the mass grave (2026-11-29). A ballista shoots the
  nearest giant, else the nearest of the dead (`Game::ballista_aim`); a cannon the densest group
  (`Game::cannon_aim`).
- **Crows: only arrows and bolts bring them down.** The cannon's aim and blast pass over
  everything that flies (`kind.flies()` in `war.rs`).
- **Giants wreck the towers on the wall.** With 1,000 of the dead and 13 giants against six
  cannon towers, "the giants clubbed every tower down between ticks 4,489 and 6,027"
  (`black-powder-plan.md`, *Measured*).

The mage tower answers the first two; the thunder mortar the third.

## The chain

All of it behind one switch, **`config::MAGIC`**, on only while `BLACK_POWDER` is on, the way
black powder's own switch works: off, its kinds cannot be placed (`Game::locked`), are not on the
build menu, no map gets a crystal vein, and its goods are not in the top bar. A new kind of its
goes into `Kind::magic()`, a new good into `Cargo::magic()` (as `Kind::black_powder()` and
`Cargo::black_powder()`).

All figures are first guesses, to be measured as black powder's were (*Balance*, below).

| Building | Cost | Needs first | Jobs | Does |
|---|---|---|---|---|
| Crystal mine | 60 wood, 80 stone, 80 bricks, 30 iron ingots | a built powder maker | 4 | On a crystal vein. Spends a barrel of black powder on each blast: 4 crystals a blast, 2 blasts a day (8 crystals). Tools and hay as any mine |
| Stone circle | 20 wood, 120 stone | a built crystal mine | 4 keepers, by night | 1 crystal + 1 ale → 1 mana crystal, about 6 a night. Glows blue while it works |
| Mage tower | 30 wood, 50 stone, 30 bricks, 10 iron ingots | a stone circle | crew 1, the mage | Lightning: below |
| Bomb forge (a second recipe) | - | a mage tower | - | 4 iron ingots + 1 barrel of powder + 1 mana crystal → 2 thunder shells |
| Thunder mortar | 40 wood, 60 stone, 80 bricks, 20 iron ingots, 2 cannons | a mage tower and a cannon maker | crew 6 | Below |

The building costs keep to the five goods a building is built of today (wood, stone, bricks,
iron ingots, cannons: `Kind::build_costs`); no mana crystal goes into a building.

Goods, appended to `Cargo`: **`Crystals`** (blue, raw), **`ManaCrystals`** (charged, glowing),
**`ThunderShells`**. Crystals and mana crystals are kept as any yard good; the explosive storage
gathers thunder shells beside the fire shells and the powder.

Every building of it is the player's to place; the villagers only staff and supply them (as
black powder).

### Crystal veins

A new node, `world::ORE_CRYSTAL` beside `ORE_SULPHUR`, placed in `World::find_nodes` as the
sulphur pits are: in the rock, `CRYSTAL_SHARE` (0.25) as many as there are iron nodes and at
least one, none within a mine's yard of another node nor `NODE_SPACING` of another vein, none in
the opening the first town stands in. Drawn where it is: blue crystal jutting from the rock.

### Crystal mine

The first mine with an input of its own: no blast without a barrel of powder in its store, and
the barrel is used up at the blast (the count: its user has it). A blast shows: a puff of smoke
at the face and the blast sound, then the miners carry the crystals out as any mine's goods. An
open cut in the rock with blue showing in its walls; a small powder shed.

### Stone circle

A ring of standing stones (the graveyard's standing stone, many times), about 30 px across, with
an altar stone in the middle where the crystals lie. Its keepers work the night, sleeping by day,
as the guards on the night shift do (`npc::night_shift`). Each charge: a crystal set on the
altar, ale poured on the stones, the keepers standing in the ring; done, a mana crystal. At
night, while it works, the ring is lit blue, as a lit window is.

Placed anywhere on open ground. (The roadmap's solstice festivals could be held here later; not
in this plan.)

### Mage tower

| | Ballista | Cannon tower | Mage tower |
|---|---|---|---|
| Reach | 270 px | 324 px | 300 px |
| Shoots every | 160 ticks (8 s) | 320 ticks (16 s) | 240 ticks (12 s) |
| Crew | 2 | 4 | 1 |
| Ammunition | 12 bolts | 12 fire shells | 6 mana crystals, 5 bolts each |
| First aim | the nearest giant, else the nearest | the middle of the densest group | a necromancer, else crows, else the nearest |

- **The bolt:** 4 to the first it strikes, then it jumps to the nearest of the dead not yet
  struck within 20 px of the last, up to 5 times, 3 to each - a skeleton (3) falls to a jump.
  A necromancer (10) falls to three bolts.
- **It strikes what flies:** crows can be its first aim and its jumps.
- **Never at a giant alone,** as the cannon: a giant is struck as a jump, or when nothing else is
  in reach - the ballista stays the giant-killer.
- **The crew:** its own mage, hired from its panel (`STAFF MAGE TOWER`) as a ballista's crew is,
  standing robed on the top where the player can see the casting. No posted company stands in
  for one.
- **Mana:** a mana crystal is spent when the first of its five bolts is loosed; the panel shows
  the crystals and the bolts left in the one in use, and the reload ring as the other towers'.
- A tall, narrow tower of stone with a blue crystal on its top; set by a wall it goes onto it, as
  a tower does, and it is torn down as the other stone towers are (from before the wall only by a
  giant). Its kills count to it (`Arrow::from`, `Building::kills_today`).
- Drawn as a jagged bolt from the tower to the first and on along the jumps, with a flash: the
  weather's lightning (`render/particles.rs`, *Lightning*) drawn sideways. A short crackle for
  its sound.

### Thunder mortar - the top weapon

- **Never on a wall.** It stands behind one and lobs over it: the dead reach it only through a
  breach or over the wall. So it is what still shoots after the towers on the wall are down.
- **Reach 405 px** (a quarter beyond the cannon's), a high, slow shell with its shadow on the
  ground. **Every 600 ticks** (30 s) with all 6 of its crew, slower in proportion with fewer.
  Holds 8 thunder shells and 12 meals.
- **Aim:** the cannon's (`Game::cannon_aim`), at no fewer than six of the dead; a giant counts as
  three in the group (it is a giant-breaker too, where the cannon is not).
- **The thunder shell:** the cannon's blast made bigger - 8 to the 20 nearest within 16 px
  (`Game::blast`) - its wave of fire out to 26 px, 2 to the first 20 it reaches; then 4 forks of
  lightning out from the burst, each jumping 4 times as the mage's bolt, 3 to each.
- Built with 2 cannons. A deep shot, and the blast's sound with the lightning's crack in it.

### How deep each shot sits

| Shot | Steps from the ground | Chains it draws on |
|---|---|---|
| Fire shell | 3: sulphur, powder, shell | sulphur, coal, barrels, iron |
| Mage bolt | 4: sulphur, powder, crystal, mana crystal | the fire shell's (not iron) and crystal veins, ale |
| Thunder shell | 5: the mage bolt's four, then the bomb forge | all of the above |

## Balance

Measured as black powder was, with the `assault` scenario (new switches beside `AF_CANNONS` and
`AF_REFILL`) and a scenario of its own for each building on its own (`tests/workplaces.rs`):

- **Mage tower:** a necromancer in reach is felled within its first three bolts; 4 to 5 of the
  dead felled a bolt at a wall; a flock of crows over it thinned by two or three bolts.
- **Thunder mortar:** the case black powder could not hold - 1,000 of the dead and 13 giants -
  with two mortars behind the wall: they are still shooting after the giants have brought the
  wall's towers down, and the giants fall. A shell aims at some 20 felled at a wall.
- **Supply:** one crystal mine (2 barrels a day, a third of a powder maker) feeds one stone
  circle; one circle (6 mana crystals a night) feeds one mage tower shooting the whole day (30
  bolts), or 12 thunder shells - with a powder maker's whole day (6 barrels) and 24 iron ingots
  besides.

The supply, not a ceiling, is what limits it: the waves grow without one, and every town still
falls in the end (`enemies-plan.md`).

## Phases (one PR each: tests, docs, chat history, token count)

1. **The switch, the veins, the crystal mine.** `config::MAGIC`, `Kind::magic()`,
   `Cargo::magic()`; the three goods and their icons; crystal veins on the map; the crystal
   mine spending powder. Set up on its own for three days: it makes its crystals and stops
   without powder.
2. **The stone circle.** Its keepers by night, the charge, the blue glow.
3. **The mage tower.** Crew, aim, the bolt and its jumps, picture, sound; measured against a
   raid with necromancers and crows.
4. **The thunder mortar.** The bomb forge's second recipe, the mortar, its shell; the balance
   measured with the `assault` scenario and put right by it.

## Left to decide (recommended first)

1. **Where raids gather.** They gather 30 px beyond the longest reach (`RAID_MUSTER`, the
   cannon's since 2026-11-30, the owner's "raids gather further out").
   - **Beyond the mortar's too (recommended):** the same rule, `RAID_MUSTER` from the mortar's
     reach while `MAGIC` is on.
   - Or leave it at the cannon's: a mortar near the town's edge then shells a raid while it
     gathers.
2. **When it opens.** **No day of its own (recommended):** the chain is the gate, as for black
   powder - a built powder maker before the crystal mine. Or a wave, as the ballista's
   (`Game::opens`).

## Left out on purpose

- **Mana from the bones of the dead.** The owner ruled on 2026-11-29 that the fallen dead are
  not carted off (`siege-plan.md`, C); this would bring it back.
- **A crystal cutter** between the mine and the circle: one more building, no chain more.
- **Battle mages** as a troop of the garrison: new soldier code for one troop more. The mage on
  the tower is the person; mages in the companies may come later, if the owner wants them.
- **A one-off wonder** (a spire with a beam): a new way of aiming and all of it new code; the
  mortar reuses the blast and the mage's lightning.
- **Without magic:** the same mortar with plain heavy shells would work, but it would be only a
  bigger cannon.
- Villagers founding any of it; harm to one's own; stores that blow up.
