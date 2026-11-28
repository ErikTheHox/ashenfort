# Testing small parts of the game (plan)

Status: planned 2026-11-20 at the owner's ask ("we need test scenarios for everything. plan how to
test small parts of the game"), after a town that looked stalled (18 without work, 400 wood,
nothing built) and a weaponsmith that made nothing with iron, coal and wood in store.

## Where it stands

About 180 tests in `tests/sim.rs`, each one behaviour in a tiny town on a blank map (a forester
fells round its own hut, a hay cutter mows, a smith arms a garrison). What is missing: catching a
whole town going wrong, and seeing **why** something does not work - today that means reading the
code.

The owner's save of the "stalled" town, loaded with the build he ran (a throwaway inspector):
it was 0.91 of the day - everyone's evening rest, under a summer sun still up (since fixed: the
sun keeps the same hours all year). But it showed 45 sites open for 5-8 people without work, sites
with their wood and nobody building them, and 20 house sites without wood while 300 lay in store.

## The phases (one PR each)

1. **Why not working.** One reason for every workplace, site and villager without work
   (`sim::why`): at work, evening, no workers, nothing wanted, short of an input, full, winter,
   site without material, site without builder. Shown on the cards; used by the inspector and
   the tests.
2. **The save inspector.** `--headless --scenario inspect` loads a save (`AF_SAVE=path`, or the
   save slot), steps it forward and prints the town's health every few hours: villagers by state,
   the jobless, every site and workplace with its reason, the stores. When the owner reports a
   bug he saves; the agent looks at the real case.
3. **Workers help build** (the owner's choice, 2026-11-20): while sites wait with their materials,
   workers from industries the town has enough of go and build.
4. **A test per production chain**, each in a small town, goods arriving within a few days: ore
   -> iron -> weapons, hay -> horses -> horse carts, grain -> flour -> bread, clay -> tiles,
   hides -> leather -> armour, a site -> cleared -> supplied -> built. Gaps filled where tests
   exist.
5. **A year of a whole town.** A generated map, nobody playing, run for a year: it fails when a
   workplace with staff and inputs makes nothing for a whole day, a site holding its materials
   waits a day without a builder, or wood lies in store while sites lack it.

## Phases 1 and 2 built (2026-11-20)

`sim::why` and the inspector. Its first run, on a settled town of 52 grown-ups (day 12): two
foresters not needed with 1,055 wood in store, their logs left at the huts; a horse farm
full; 19 without work, most of them building or carrying.

## Phase 3 built (2026-11-20)

Workers help build (`Game::builders_short`, `gameplay.md`). Test
`workers_help_build_when_hands_are_short`. In a small settled town it changes nothing - free hands
keep up with the few sites - it is for the large, fast-growing town.

## Phase 4 built (2026-11-20)

The chains end to end, each in a small town (`chain_town`) from raw goods in store: ore and coal
to iron to spears (`chain_ore_to_iron_to_weapons`), grain to flour to bread
(`chain_grain_to_flour_to_bread`), hides and wood to leather to leather armour
(`chain_hides_to_leather_to_armour`), a horse farm and a hay cutter to a fed horse at the
logistics center and its haulers out with horse carts (`chain_hay_and_horses_to_horse_carts`).
Already covered: clay to tiles (`a_clay_pit_and_a_tile_kiln_roof_a_house_in_tiles`), a site cleared
then built (`a_site_in_the_forest_is_cleared_before_it_is_built`), sheep to clothes.

## Phase 5 built (2026-11-20)

`tests/town.rs`: a town of its own on a generated 2048 map, nobody playing, for a season (8 days,
about 16 s) rather than a year, to keep the test run short. Every working hour it asks each
workplace and site why it is not working; what holds a whole working day fails the test (workers
with nothing to do; a site with its material and no builder; a site short of wood with 50 or more
in store). It passes today.

## The owner's answers (2026-11-20)

- All four testing parts, in order; workers help build (rather than fewer sites at once or a
  builder's hut).
