# Saltpetre from manure - plan (2026-12-01, not built)

The owner, 2026-12-01: black powder made of sulphur and coal alone is missing an ingredient. A
processing building should turn manure into saltpetre, and the powder maker should need it. A
plan only; nothing of it is built.

## Why

Real black powder is about 75% saltpetre, 15% charcoal and 10% sulphur. The saltpetre is what
makes it explode: sulphur and charcoal alone only burn. The game's recipe has the two smaller
parts, in the right proportion to each other (3 coal to 2 sulphur), and not the main one.

Saltpetre was made from manure. It was heaped with earth, straw and wood ash under a roof, kept
wet with urine and turned for a year or more. Then the heap was soaked in water, the liquor run
through wood ash and boiled down until saltpetre crystals formed. The Swedish crown long claimed
the saltpetre earth under farms' cowsheds and stables, and saltpetre boilers (salpetersjudare)
went from farm to farm to dig it out and boil it down.

In play it ties the war's top weapon to the town's livestock. Today black powder needs only a
rare sulphur pit and coal. With saltpetre, a town that keeps no animals makes no powder, and
every pig farm, sheep fold and horse farm helps feed the cannons.

## How it works today

- **Black powder maker** (`Kind::PowderMaker`): 2 sulphur carried to it (the recipe's input,
  `npc::recipe`) and 3 coal and a barrel from the stores (`npc::extras(Cargo::Powder)`,
  `haul::supplies`) make a barrel of powder in `POWDER_TICKS` (1,080). Two hands make six
  barrels a day, while the town counts fewer than `POWDER_KEEP` (50 since 2026-12-01; 10 when this was planned). Its hands fetch with a
  hand cart (`Kind::fetches`). It can be placed once a sulphur quarry is built
  (`Kind::built_first`).
- At full pace one powder maker uses 12 sulphur, 18 coal and 6 barrels a day. One bomb forge
  turns those 6 barrels into 24 fire shells (`black-powder-plan.md`).
- **The animal farms** keep their herds in pens. A pig farm holds up to 12 pigs, a sheep farm up
  to 16 sheep (thinned to 12 in autumn) and a horse farm its breeding pair and the horses it
  raises for the mines. What a farm's animals give waits in its yard for the haulers
  (`Building::yard`: meat, hides, honey, yarn, hay). Manure is not a good today.
- **The count** (`gameplay.md`, *The count*): a thing made is counted until its user has it.
  Manure and saltpetre must follow that from the first day.

## The proposal

1. **Two new goods**, appended to `Cargo`: `Manure` and `Saltpetre`. Both go into
   `Cargo::black_powder`, so with `config::BLACK_POWDER` off neither exists.
2. **The animal farms heap manure.** Each day a pig farm, sheep farm and horse farm adds
   `MANURE_HEAD` (start at 1) for every head in its pen to a dung heap beside the sty, fold or
   stable. The heap is drawn and grows with what it holds. Manure is made only while a saltpetre
   works is built and the town counts fewer than `MANURE_KEEP` (start at 60). Otherwise the
   dung goes on the pasture as today and is not counted. This way the count never fills with a
   good nobody uses.
3. **A new building, the saltpetre works** (`Kind::SaltpetreWorks`, in `Kind::black_powder`).
   - Look: a long low shed under thatch, open at the sides, its brown nitre heaps in rows under
     the roof; beside it a stone boiling hut with a copper pan on a hearth, a rack of leaching
     tubs and a woodpile; sacks of white saltpetre at the door.
   - Work: its hands fetch manure straight from the farms' dung heaps with their hand cart, as
     the smelters fetch ore from a mine's yard. They fork it onto the heaps, carry buckets from
     the tubs to the pan, stoke the fire and fill the sacks.
   - Recipe: 8 manure (the input) and 2 wood (`extras`) make 4 saltpetre in 1,080 ticks. With
     two hands that is 24 saltpetre a day from 48 manure and 12 wood, enough for one powder
     maker at full pace. It works while the town counts fewer than `SALTPETRE_KEEP` (start at
     60).
   - 2 jobs. Cost, a first guess: 40 wood, 30 stone, 20 bricks. Placed by the player only, as
     the other black powder buildings.
4. **The powder maker takes saltpetre.** A barrel becomes 4 saltpetre + 2 sulphur + 3 coal + a
   barrel. Saltpetre is the largest share, as in the real thing, and sulphur and coal stay as
   they are, so the sulphur quarries and coal are not touched. Saltpetre becomes the recipe's
   input (carried to it); sulphur moves to `extras` beside the coal and the barrel.
5. **Locks.** The saltpetre works can be placed once a pig farm, sheep farm or horse farm is
   built. A new powder maker can be placed once a sulphur quarry and a saltpetre works are both
   built.

## Decisions for the owner (recommended first)

1. **Which animals give manure?**
   - **Pig farms, sheep farms and horse farms (recommended).** The three farms with pens; their
     herds are counted already.
   - Those three and also the mines' horse pens and the farms that keep cattle. More manure,
     more places for the saltpetre boilers to drive to.
   - Pig farms only. The tightest supply.
2. **A plain workshop, or heaps that ripen?**
   - **A plain workshop (recommended).** Manure and wood in, saltpetre out, as the tannery
     works hides. The heaps are drawn but the sim does not age them. Least code, and the same
     result on average ("lie wherever it cannot be seen").
   - Heaps that ripen on their own for some days before they are boiled, as the charcoal kiln
     burns for 4 days. More true to life and gives powder a lead time the player must plan for,
     but it is a new kind of state at a workshop and more to test.
3. **The powder recipe?**
   - **4 saltpetre + 2 sulphur + 3 coal + a barrel (recommended).** Only saltpetre is added.
   - 4 saltpetre + 1 sulphur + 1 coal + a barrel. Closer to the real proportions, and fewer
     sulphur pits are wanted, but the measured balance of the sulphur quarry changes.
   - 2 saltpetre + 2 sulphur + 3 coal + a barrel. A milder cost.
4. **Manure only while a saltpetre works stands?**
   - **Yes, and capped at `MANURE_KEEP` (recommended).** Nothing is made that has no user.
   - Always made. Every town would fill its yards with manure it cannot use.
5. **Who places the saltpetre works?**
   - **The player only (recommended)**, as every other black powder building.
   - The villagers found one once a powder maker stands.
6. **The top bar?**
   - **Saltpetre with the arms beside the powder, manure with the other goods (recommended).**
     The player sees both counts.
   - Saltpetre only; manure kept out of the top bar.

## Balance

- One powder maker at full pace wants 24 saltpetre a day: one saltpetre works at full pace, 48
  manure a day. At 1 manure a head that is about four full animal farms.
- The villagers found a pig farm from 80 people (another for every 80) and a sheep farm from 60
  (another for every 60) (`gameplay.md`, the building table). A town big enough for cannon
  towers will usually have the farms, so at `MANURE_HEAD` 1 manure is a link, not a shortage.
  If the owner wants it tighter, 1 for every 2 head halves it.
- The powder maker works only while the town counts fewer than 10 barrels, so the real demand
  is set by how many shells the cannon towers fire, not by the maker's full pace.
- **Old saves.** A powder maker standing in an old save makes nothing until a saltpetre works
  is built and saltpetre reaches it. The powder and shells already made stay and are used.
- **The magic plan** (`magic-plan.md`, not built) spends powder too: its crystal mine's 2 barrels
  a day would want 8 saltpetre a day more. Its supply figures assume today's recipe and need a
  second look if this is built first.
- Measure as black powder was (`black-powder-plan.md`, *Measured*): the `assault` scenario
  with `AF_CANNONS`, and a town grown with the chain built, to see whether manure, the works'
  hands or the hauling hold the shells back.

## Where it touches the code

- `config.rs`: `MANURE_HEAD`, `MANURE_KEEP`, the saltpetre works' recipe, cost and keep,
  `POWDER_SALTPETRE`; the doc comment on the powder maker's figures.
- Two new goods, by the repo's list (`CLAUDE.md`, *Code map*): `Cargo` appended at the end with
  `Cargo::ALL`, names and `Cargo::black_powder`, `GOODS`, `yard_takes` (not the barns),
  `Game` stock fields with `stock`/`stock_mut`, the top bar (`ui::TOP_*`), `render/art.rs`
  `GOODS` and two icons (`art-todo.md` until made).
- A new kind, by the same list: `Kind` and `KINDS`, `name`, `parts`, `build_work`, costs, `jobs`,
  `material`, `fetches`, `black_powder`, `built_first` and the lock list below it, `tool_boost`;
  `ui.rs` (menu, `kind_makes`, the card line), a menu picture (`tools/building_icons.txt`,
  `assets/ui/buildings/`, `art::BUILDINGS`).
- `sim/npc.rs`: `recipe` for the works and the powder maker's new input, `extras` for both,
  `output_of`, `stocked_up`; fetching manure from a farm's dung heap with `take_load`.
- `sim/haul.rs`: `supplies` (wood for the works; sulphur joins the powder maker's coal and
  barrels), `trades` for the works, the powder maker and the three farms.
- `sim/mod.rs` and the farms' daily step (`Game::tend_flocks`, the pig farm's and horse farm's
  days): the dung heap, counted as made (`note_made`).
- `Building::yard`: a sixth slot for manure; check that `save::by_yard` reads an old five-slot
  yard. Old saves otherwise load as they are (`save::lenient`: no manure or saltpetre reads as
  zero).
- `render`: the works' parts, the dung heaps at the three farms, the goods' lumps in carts.
- `headless.rs`: the works in `gallery_black_powder`; `AF_REFILL` keeps saltpetre full too.
- Docs: `gameplay.md` (the works' row, the three farms' rows, the powder maker's row),
  `black-powder-plan.md` (the chain table), `architecture.md` if the farms' heaps change shape.

## Phases

1. **The goods and the works.** Manure and saltpetre as goods; the dung heaps at the three
   farms, made only while a works stands; the saltpetre works making saltpetre. Nothing uses
   saltpetre yet.
2. **The powder maker takes saltpetre.** The new recipe, the locks, the card and menu lines
   ("OF SALTPETRE, SULPHUR AND COAL").
3. **Art and sound.** The works' menu picture and the two goods' icons (PixelLab), a bubbling
   pan (Stability).
4. **Balance.** Measured in headless runs, figures set.

## Tests (the few that matter)

- `tests/workplaces.rs`: a saltpetre works set up alone for three days with manure and wood
  makes its saltpetre and stops at its keep; without manure it makes none.
- A powder maker with sulphur, coal and barrels but no saltpetre makes no powder; given
  saltpetre, it uses 4 for each barrel.
- An animal farm heaps manure only while a saltpetre works is built.
- `tests/audit.rs`: nothing of manure or saltpetre VANISHED in a whole game.

## Left out on purpose

Manure on the fields as fertiliser; urine as a good of its own; saltpetre boilers digging under
every barn in the town; saltpetre bought from traders; a smell that keeps homes away from the
works.
