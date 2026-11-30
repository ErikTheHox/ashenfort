# Feathers for iron arrows - plan (2026-11-30, not built)

The owner, 2026-11-30: the henhouse should give feathers for the iron arrows. A plan only, to
keep for later; nothing of it is built.

## Why

The henhouse makes eggs and nothing else (`sim/mod.rs`, the daily lay; `config.rs`, `HENS`,
`HEN_FEED`, `HEN_EGGS`). Feathers give it a second job, ties the food chain to the war chain,
and makes the iron arrow cost more than the wooden one in something other than iron.

## How it works today

- The fletcher (`Kind::Arrowsmith`) makes a sheaf of 20 iron arrows from 1 wood and 1 iron
  (`npc::extras`, `ARROW_TICKS` 480), or 20 wooden arrows from 1 wood (`WOOD_ARROW_TICKS` 360).
- It makes iron arrows while there is iron that the tools, swords and mail do not want
  (`Game::arm_wants`, `iron_spare`), and wooden ones otherwise.
- In flight (`war.rs`, `fly_arrows`) an iron arrow always bites, and bites the armoured dead
  one time in `ARMOURED_BITE_IN`. A wooden arrow bites half the time (`WOOD_ARROW_BITE`) and
  always glances off the armoured dead.
- A henhouse with a keeper and fed hens lays `HEN_EGGS` (8) eggs a day into `b.stored`. The
  keeper carries them to a store with room.

## The proposal

1. **A new good, `Cargo::Feathers`**, counted by the bundle: one bundle fletches one sheaf of
   20 arrows. Kept in the ordinary stores, like wool (not the barn: `barn_takes` is food).
2. **The henhouse gives feathers.** Each fed day, besides the eggs, it gives `HEN_FEATHERS`
   bundles (start at 4; see *Balance*). The hens give no feathers on a day they are not fed,
   the same rule as the eggs. The keeper carries the feathers on the same rounds as the eggs.
3. **An iron arrow takes a bundle of feathers**: a sheaf becomes 1 wood + 1 iron + 1 feathers
   (`npc::extras(Cargo::Arrows)`).
4. **No feathers, no iron arrows.** With no feathers to be had, the fletcher makes wooden
   arrows, as it does today with no spare iron. This reuses the path that already exists: the
   check that picks `Cargo::Arrows` or `Cargo::WoodArrows` in `arm_wants` also asks for
   feathers.
5. **The villagers found a henhouse for the feathers.** The food rule stays (from 40 people
   while the food will not last to the harvest). A second rule: a fletcher stands, iron arrows
   are wanted and the town has no henhouse, so they found one among the houses as today.

## Decisions for the owner (recommended first)

1. **What happens without feathers?**
   - **Wooden arrows instead (recommended).** Simple, reuses the existing fallback, and makes
     the henhouse matter in war.
   - Unfletched iron arrows: made anyway, but with a wider `ARROW_SPREAD`. This needs a third
     arrow good or a flag on the quiver, which is more code for a small difference.
2. **Bolts too?**
   - **No (recommended).** A ballista bolt keeps 1 wood + 1 iron. Bolts were vaned with wood
     or leather.
   - Yes, a bundle a bolt.
3. **Other sources of feathers?**
   - **Henhouse only, at first (recommended).**
   - Hunters bring a bundle now and then with the game (wild fowl). Add it later if the
     henhouses cannot keep up.
4. **Wooden arrows fletched too?**
   - **No (recommended).** The owner asked for feathers on the iron arrows; the wooden ones stay
     the cheap fallback.

## Balance

- Demand: three quivers of 60 arrows in store for each bowman and each free place
  (`QUIVERS_IN_STORE`, `ARROWS_CARRIED`) is 9 sheaves, so 9 bundles a bowman. 30 bowmen want
  270 bundles before the first raid that empties the quivers.
- At `HEN_FEATHERS` 4 a fed day, one henhouse fills that in about 68 days. That is too slow if
  the fletcher outruns it. Before setting the figure, measure in a headless run how many iron
  sheaves a fletcher makes in a day with iron to spare, and set `HEN_FEATHERS` so one henhouse
  keeps one fletcher about busy. The feathers should not be the thing that holds the arrows
  back, only something the town must have.
- Keep the egg figures as they are: feathers come on top, so the food balance in
  `gameplay.md` (*Henhouses*, about 5 meals a worker-day after the feed) does not change.

## Where it touches the code

- `config.rs`: `HEN_FEATHERS`; the doc comment on the henhouse figures.
- A new good, by the repo's list (`CLAUDE.md`, *Code map*): `Cargo::Feathers` appended at the
  end of the enum with `Cargo::ALL` and its name, `GOODS`, `barn_takes`/`yard_takes` in
  `config.rs`, a `Game` stock field with `stock`/`stock_mut`, a place in the top bar
  (`ui::TOP_*`), `render/art.rs` `GOODS` and an icon. Old saves load as they are
  (`save::lenient`: no feathers in them reads as zero).
- `sim/npc.rs`: `extras(Cargo::Arrows)` takes a bundle; the keeper's rounds carry feathers as
  well as eggs, with `take_load` and `put_whole` (the count).
- `sim/mod.rs`: the daily lay adds feathers (`count_made`, `tally`, as for eggs: the count,
  made to used); `arm_wants` and `metal_for` ask for feathers for iron arrows.
- `sim/haul.rs`: `supplies(Arrowsmith)` brings feathers; the henhouse's outputs add feathers.
- `sim/settle.rs`: the second founding rule.
- `sim/herd.rs`: a FEATHERS row on the henhouse card.
- `ui.rs`: the henhouse's build menu lines and outputs; the fletcher's "MAKES 20 ARROWS FROM"
  line.
- `art-todo.md`: the feather icon, until it is made.
- Docs: `gameplay.md` (the henhouse and fletcher rows, what the villagers found),
  `architecture.md` if the keeper's carrying changes shape.

## Phases

1. Feathers as a good: the cargo, the henhouse gives them, the keeper carries them, they are
   stored and counted. Nothing uses them yet.
2. The iron arrow takes a bundle, with the fallback to wooden arrows; the fletcher is supplied.
3. The founding rule, the card row, the build menu lines and the icon.
4. Balance: measure in headless and set `HEN_FEATHERS`.

## Tests (the few that matter)

- A fed henhouse with a keeper gives `HEN_FEATHERS` bundles a day; an unfed one gives none.
- A fletcher with wood and spare iron but no feathers makes wooden arrows; given feathers, iron
  ones, and a bundle is used for each sheaf.
- The count holds: feathers made equal feathers used plus those in store (the existing count
  test covers this once the cargo is in it).
