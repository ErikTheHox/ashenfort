# Magic - plan (2026-12-01; built)

The owner, 2026-12-01: "Lets reserch how we can add magic to the game. i think right now mining
blue crystals, these then need to be infused with mana in a magic circkle, or a stone circkle,
then a mage tower on person using it, but this would not increase the complexity like the
cannons did, so hwo can we do this or is there some else weapon we can use requireing the entire
explosive chain line. what can be th max tier wepon fo the game". The plan below was put to him
and he said "yes write up the magic-plan"; then, the same day, his answers (below) and "Lets start
implement the magic tower and magic system". All four phases are built: see *Phases*, and
*What phase 4 found* for where the thunder mortar differs from this plan.

The roadmap has had it from the start: "Crystal mines" and "A pagan religion: stone circles and
holy places in nature" (milestone 2), "Magic fuelled by crystals" (milestone 4), and in the
owner's first prompt, "Magic exist but requires resources like crystals that will be mined like
iron and stone and coal".

## The owner's answers (2026-12-01)

His words: "dont lock balista to wave, i dont like artificial locks. Lets start implement the
magic tower and magic system. the stones for the charging of the stones and the tower can be red,
like painted rune carvings are painted nowdays. raids gather outside attack range, magic can be
used once the tech tree been traversed, crystal mines can be blue, when infused in the stone
circkle it becomes red. thunder mortar sounds good to. the magic tower can use 5 rune stones for
the "corners", the tower can aslo be round like cannon. infused stones is needed for mage tower and
thunder mortar. generate any image needed, and genreate sounds if needed". Asked three things, he
chose:

- **No artificial locks.** The ballista's and mail's wait for the third wave is gone (PR #137);
  the iron mine and the weaponsmith keep theirs. Magic opens as the chain is built, no day of its
  own.
- **Raids gather outside attack range:** 30 px beyond the longest reach, the thunder mortar's
  while magic is on.
- **Colours:** crystals blue, at the mine and on the map; infused at the stone circle they turn
  red. The circle's standing stones and the mage tower carry runes cut and painted red, as rune
  stones are painted today.
- **The infused crystal is called RUNE STONES** (`Cargo::RuneStones`; "mana crystal" in the first
  draft of this plan).
- **The mage tower** is round, as the cannon tower, with five rune stones standing round it as
  its corners: it takes **5 rune stones to build**, one set in each. The thunder mortar takes 5
  too. Both shoot rune stones besides.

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
powder and the circle's rune stones.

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
| Crystal mine | 60 wood, 80 stone, 80 bricks, 60 iron ingots (30 till 2026-12-04) | a built powder maker | 2 | On a crystal vein. A workshop since 2026-12-02 (the owner's): 1 barrel of black powder → 5 crystals, the blast, about 11 a day; its miners fetch the powder and keep 4 barrels. Tools as any mine, no horses (till 2026-12-02 a mine: tools and hay, the barrel spent on each batch it brought up). *Built: 50 crystals in 3 days with its horses fed, 10 barrels* |
| Stone circle | 20 wood, 120 stone, 10 crystals (since 2026-12-02, the owner's) | a built crystal mine | 4 keepers | 1 crystal + 1 stone → 1 rune stone (since 2026-12-03, the owner's; 1 ale, not stone, before), about 6 a day. Its stones' runes are painted red and glow by night. *Built: 20 in 3 days on its own (19 at 30 px); by day, not by night (below)* |
| Mage tower | 30 wood, 50 stone, 30 bricks, 10 iron ingots, 5 rune stones | a stone circle | crew 1, the mage | Lightning: below |
| Bomb forge (a second recipe) | - | a mage tower | - | 4 iron ingots + 1 barrel of powder + 1 rune stone → 2 thunder shells |
| Thunder mortar | 40 wood, 60 stone, 80 bricks, 20 iron ingots, 2 cannons, 5 rune stones | a mage tower and a cannon maker | crew 6 | Below |

Rune stones are a sixth good a building can be built of (`Kind::build_costs`: wood, stone,
bricks, iron ingots, cannons, and rune stones - the owner's "infused stones is needed for mage
tower and thunder mortar").

Goods, appended to `Cargo`: **`Crystals`** (blue, raw), **`RuneStones`** (infused, red),
**`ThunderShells`**. Crystals and rune stones are kept as any yard good; the explosive storage
gathers thunder shells beside the fire shells and the powder.

Every building of it is the player's to place; the villagers only staff and supply them (as
black powder).

### Crystal veins

A new node, `world::ORE_CRYSTAL` beside `ORE_SULPHUR`, placed in `World::find_nodes` as the
sulphur pits are: in the rock, `CRYSTAL_SHARE` (0.25) as many as there are iron nodes and at
least one, none within a mine's yard of another node nor `NODE_SPACING` of another vein, none in
the opening the first town stands in. *Built:* drawn as a sulphur pit is, in grey rock with blue
crystal round its lip; 46 veins to 184 iron nodes on seed 1's map, the nearest 2,172 px from the
start.

### Crystal mine

The first mine with an input of its own: no blast without a barrel of powder in its store, and
the barrel is used up at the blast (the count: its user has it). Since 2026-12-02 a workshop,
as the smithy (the owner: "Make Crystal mines production of crystal like a producer, like
smithy \"black power\" > crystals"): its card's band reads 1 black powder > 5 crystals, its
miners fetch the powder and keep 4 barrels (the owner's), a batch takes `CRYSTAL_TICKS` - the
mine's pace without horses (the owner's pick of two: about 11 a day, 2 barrels; with the fed
horses' pace about 16) - and it has no horses, no hay and no horse cart; the gin and its pen
stand empty. *Built:* the sulphur quarry's
shape (`Kind::pit_quarry`) in its own colours - grey rock, blue crystal round the pit and in the
yard; two miners (`CRYSTAL_MINERS`), who dig while the town holds fewer than 40 crystals; each
batch of 5 spends a barrel, raises a cloud of rock dust from the pit and is heard (`mine_blast`,
made with Stable Audio). Pictures in [magic/](magic/README.md).

### Stone circle

A ring of standing stones, about 30 px across (48 as built), with an altar stone in the middle where the
crystals lie. Each charge: a crystal set on the altar, ale poured on the stones, the keepers in
the ring; done, a red rune stone. The standing stones carry runes painted red (the owner's).

*Built (2026-12-01):* eight stones round a ring of trodden earth, the way in at its front, a red
rune stroke in each and one in the altar; by night the runes glow red, as a lit window does
(`M_RUNE`). *Made larger the same day* (the owner: "make the stones larger, even the site can
be alot larger to get in fidelity"): 48 px across, not 30; the stones hewn slabs about 7 px by
6, lit and shaded, each with its own rune; the altar a slab with a red crystal on it. Its cost
and build work stay as they were (the owner's choice). Its four rune keepers go round: carving at a stone and at the altar (no ale since 2026-12-03).
**They work by day, as any workshop, not by night as planned:** the night shift is the guards'
alone, and is woven through every hour of the villagers' day (`npc.rs`, `watch`); a second one
meant changing all of that for a look the glowing runes give already. Pictures in
[magic/](magic/README.md).

Placed anywhere on open ground. (The roadmap's solstice festivals could be held here later; not
in this plan.)

### Mage tower

| | Ballista | Cannon tower | Mage tower |
|---|---|---|---|
| Reach | 270 px | 324 px | 300 px |
| Shoots every | 160 ticks (8 s) | 240 ticks (12 s; 16 till 2026-12-04) | 240 ticks (12 s) |
| Crew | 2 | 4 | 1 |
| Ammunition | 12 bolts | 12 fire shells | 6 rune stones, 5 bolts each |
| First aim | the nearest giant, else the nearest | the middle of the densest group | a necromancer, else crows, else the nearest |

- **The bolt:** 4 to the first it strikes, then it jumps to the nearest of the dead not yet
  struck within 20 px of the last, up to 5 times, 3 to each - a skeleton (3) falls to a jump.
  A necromancer (10) falls to three bolts.
- **It strikes what flies:** crows can be its first aim and its jumps.
- **Never at a giant alone,** as the cannon: a giant is struck only as a jump - the ballista
  stays the giant-killer. (*Built so:* a mage tower with only giants in reach casts nothing.)
- **The crew:** its own mage, hired from its panel (`STAFF MAGE TOWER`) as a ballista's crew is,
  standing robed on the top where the player can see the casting. No posted company stands in
  for one.
- **Rune stones:** one is spent when the first of its five bolts is loosed; the panel shows the
  stones and the bolts left in the one in use, and the reload ring as the other towers'.
- A round tower of stone, as the cannon tower (the owner's), with five rune stones standing
  round it as its corners, their runes red, and a red crystal on its top; set by a wall it goes
  onto it, as a tower does, and it is torn down as the other stone towers are (from before the
  wall only by a giant). Its kills count to it (`Arrow::from`, `Building::kills_today`).
- Drawn as a jagged bolt from the tower to the first and on along the jumps, with a flash: the
  weather's lightning (`render/particles.rs`, *Lightning*) drawn sideways. A short crackle for
  its sound.

### Thunder mortar - the top weapon

- **Never on a wall.** It stands behind one and lobs over it: the dead reach it only through a
  breach or over the wall. So it is what still shoots after the towers on the wall are down.
- **Reach 405 px** (a quarter beyond the cannon's) - *built at the cannon's, 324 px: below* - a
  high, slow shell with its shadow on the ground. **Every 600 ticks** (30 s) with all 6 of its
  crew, slower in proportion with fewer. Holds 8 thunder shells and 12 meals.
- **Aim:** the cannon's (`Game::cannon_aim`), at no fewer than six of the dead; a giant counts as
  three in the group (it is a giant-breaker too, where the cannon is not).
- **The thunder shell:** the cannon's blast made bigger - 8 to the 20 nearest within 16 px
  (`Game::blast`) - its wave of fire out to 26 px, 2 to the first 20 it reaches; then 4 forks of
  lightning out from the burst, each jumping 4 times as the mage's bolt, 3 to each.
- Built with 2 cannons and 5 rune stones. A deep shot, and the blast's sound with the lightning's
  crack in it.

### How deep each shot sits

| Shot | Steps from the ground | Chains it draws on |
|---|---|---|
| Fire shell | 3: sulphur, powder, shell | sulphur, coal, barrels, iron |
| Mage bolt | 4: sulphur, powder, crystal, rune stone | the fire shell's (not iron) and crystal veins, ale |
| Thunder shell | 5: the mage bolt's four, then the bomb forge | all of the above |

## Balance

Measured as black powder was, with the `assault` scenario (new switches beside `AF_CANNONS` and
`AF_REFILL`) and a scenario of its own for each building on its own (`tests/workplaces.rs`):

- **Mage tower:** a necromancer in reach is felled within its first three bolts; 4 to 5 of the
  dead felled a bolt at a wall; a flock of crows over it thinned by two or three bolts.
- **Thunder mortar:** the case black powder could not hold - 1,000 of the dead and 13 giants -
  with two mortars behind the wall: they are still shooting after the giants have brought the
  wall's towers down, and the giants fall. A shell aims at some 20 felled at a wall.
- **Supply:** one crystal mine (2 barrels a day, a third of a powder maker; some 11 crystals a
  day as a workshop since 2026-12-02) feeds one stone
  circle; one circle (6 rune stones a night) feeds one mage tower shooting the whole day (30
  bolts), or 12 thunder shells - with a powder maker's whole day (6 barrels) and 24 iron ingots
  besides. (Measured, phase 1: a crystal mine with its horses fed makes some 17 crystals a day
  for 3 barrels - enough for two circles or more.)

The supply, not a ceiling, is what limits it: the waves grow without one, and every town still
falls in the end (`enemies-plan.md`).

## Phases (one PR each: tests, docs, chat history, token count)

1. **The switch, the veins, the crystal mine.** `config::MAGIC`, `Kind::magic()`,
   `Cargo::magic()`; the goods and their icons; crystal veins on the map; the crystal mine
   spending powder. *Done 2026-12-01:* crystals and rune stones with their icons (PixelLab, 5
   generations with the mine's menu picture), the veins, the mine, its blast sound; set up on
   its own for three days it made 50 crystals, and in a test nothing without powder and 5 for
   each barrel with it (`tests/sim.rs`, `tests/land.rs`, `tests/workplaces.rs`).
2. **The stone circle.** Its keepers, the charge, the red runes. *Done 2026-12-01:* its menu
   picture (PixelLab, 1 generation); 6 rune stones a day, its keepers by day; tested in
   `tests/sim.rs` and `tests/workplaces.rs`.
3. **The mage tower.** Crew, aim, the bolt and its jumps, picture, sound; measured against a
   raid with necromancers and crows. *Done 2026-12-01:* as planned, round with its five rune
   stones; rune stones a sixth build good; its menu picture (PixelLab, 1 generation) and the
   bolt's crackle (`zap`, Stable Audio). Measured with the new `mage` scenario: 48 skeletons in
   close order, a necromancer behind them, 6 crows - 18 bolts felled 63 (the necromancer had
   raised some), the first four 6 each, the necromancer at the tenth once it walked into reach,
   every crow, 4 rune stones spent. Tested in `tests/sim.rs`.
4. **The thunder mortar.** The bomb forge's second recipe, the mortar, its shell; the balance
   measured with the `assault` scenario and put right by it. *Done 2026-12-01:* the mortar, thunder
   shells (icon and menu picture, PixelLab, 2 generations; its shot `mortar`, Stable Audio), the
   `mortar` scenario and `AF_MORTARS` / `AF_BACK` in `assault`; tested in `tests/sim.rs`. What the
   measuring found is below.

## What phase 4 found (2026-12-01)

**Reach: the cannon's, not a quarter more.** Raids gather 30 px beyond the longest reach (the
owner: "raids gather outside attack range"). At 405 px that moved every raid's gathering 80 px
further out, and a longer charge changed how every raid comes on: two siege tests failed - the
raid gathered 416 px broad (420 to 560 before), and only 215 of 300 skeletons were at the wall
before the first armoured or giant (240 and more before). At the cannon's 324 px the gathering
stays where it was and the owner's rule still holds; from behind the wall the mortar reaches a
little less far beyond it than a cannon tower on it. *For the owner:* a longer reach is one
figure (`MORTAR_RANGE`), if he wants the raids further out and their charge changed with it.

**Against 1,000 of the dead and 13 giants** (`assault`, six cannon towers on the east side, two
mortars inside it, stores kept full; the case black powder could not hold):

| | Felled of 1,013 | Giants left | Towers down at ticks | Mortars down at ticks | Thunder shells |
|---|---|---|---|---|---|
| Six cannon towers alone | 422 | 13 | 3,055 to 4,214 | - | - |
| And two mortars 70 px inside, a giant at a blast's heart taking 8 | 812 | 13 | 3,056 to 5,159 | 3,885, 3,943 | 10 |
| And the giants struck first, 20 each | 806 | 11 | 3,056 to 5,167 | 3,885, 4,014 | 10 |
| And 40 each (built so) | 763 | 10 | 3,056 to 4,756 | 3,751, 4,021 | 9 |
| The same, the mortars 150 px inside | 823 | 9 | 3,057 to 5,366 | 4,372, 4,418 | 10 |

The mortars nearly double what falls, but they do not hold the wall: the giants still bring the
towers down, then come in and club the mortars 700 to 1,300 ticks later, and the mortars' 30 s
reload gives them some five shells each before that. They aim at the fullest blast, where the
skeletons are, so few shells find the giants: the giant-breaker it was planned to be it is only
by the way. The plan's mark ("still shooting after the giants have brought the wall's towers
down, and the giants fall") is **not met**. Left for the owner: ballistas beside them (the
giant-killer, not in this measuring), a faster reload, a sturdier emplacement, or aiming at
giants first.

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
