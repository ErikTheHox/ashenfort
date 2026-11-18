# The town plan: soft production targets, focus sliders and work that ends (research, 2026-11-18)

Status: **built 2026-11-18**, all four phases (*Outcome* at the end): option B, a wide curve with
one worker kept on, present workers on the cards, the nearer worker takes over (*Decisions*,
*Phases* at the end).

Goal (owner, 2026-11-18): a resource management system in the town hall. Simple sliders that make
the town limit production or focus on different tasks. When war production starts there should be
more focus on it, and villagers should found more buildings of that kind if production or stock is
too low. Not a hard limit (say 10 wood per villager, and once it is hit the whole woodcutter
industry stops), but a soft, normal-distribution-like response: some workers stop, a few keep
working. Targets scale with the number of villagers, with a floor (never under 200 wood, whatever
the settings). Ideally the sliders work together: moving one moves the others, by predicted
production. Also: people stop working where no work is left, so a card says 0/2 (and at night
too: only active workers count); people live closer to their work, or the ones living closer take
over. The reason: too few villagers are free today, and the end game needs many of them as
soldiers.

## How it works today

**Jobs fill up and never empty** (`Game::assign`, `src/sim/mod.rs:2342-2498`, every 40 ticks):
- A villager takes the nearest free place in the highest-ranked trade of the work order
  (`TRADES`, `mod.rs:117-142`; `Promote` moves a trade up). They only ever move *up* the order.
- Every place is filled while there are grown villagers with a home. Nobody leaves a workplace
  because it has nothing to do. The exceptions are a farm's helpers after sowing or reaping, a
  burning or full kiln, and a drain mill with no work left (`places()`, `mod.rs:2701-2712`).
- So nearly everyone has a job. The HUD's "NO WORK" count (`census.no_job`, `mod.rs:1712-1730`)
  stays low even when half the workplaces are idle.

**Production already stops, per trade, on hard thresholds built into the code** (`has_work`,
`src/sim/npc.rs:1011-1052`):
- woodcutter: wood below hearths x 20 + 40
- forager: food below people x (lean days + 6)
- smithy: tools below one per farmer, woodcutter and miner
- mill, bakery, well, smelter, brewery: the town's stock below its capacity
- mines: only their own yard (15)
- carpenter, weaponsmith, arrowsmith, leatherworker: a want-against-have ranking
  (`carpentry_but` / `armament_but`, `mod.rs:988-1052`)

A worker whose workplace has no work becomes a free hand: carrying, building, felling,
foraging, or standing at the fire. They keep the job, so the card still says "AT WORK 2/2".

**The cards count assigned workers, not present ones** (`ui.rs:2255`, `card.rs:286-292`). The
second number is the kind's places (`jobs()`), not today's (`places()`). At night everyone is home
asleep (`npc.rs:1330-1341`), but the card still says "AT WORK 2/2".

**Homes ignore work** (`mod.rs:2413-2437`): a villager takes the nearest free bed from where they
stand, and nobody ever moves house. Job choice measures from the home door, but a worker never
moves to a nearer place in the same trade.

**Villagers found buildings mostly by headcount** (`settle.rs:53-315`). Only forager huts,
woodcutters, warehouses, charcoal burners and the first workshop of an input respond to a
shortage. Nothing reacts to war.

**Soldiers are taken from the jobless first**, then from the bottom of the work order
(`recruit_from`, `war.rs:516-523`). `SOLDIER_SHARE` in `config.rs` is defined but never used.

**There is no slider anywhere.** The only number control is the garrison panel's `-` / `+` hire size
(`army.rs:218-226`). Dragging is already tracked (`Input.left_down`, used for draggable panels).

**What the town knows about rates:**
- yesterday's in and out per good (`flow_yesterday`, `mod.rs:280-283`; incomplete for pantries and
  markets)
- each building's output this year and last (`made`)
- expected yearly output for farms, mines and some workshops (`land.rs:172-199`)

## What other games do

- **Banished:** a **hard limit per resource**, set in the town hall's inventory or on a producing
  building. Once the stock reaches the limit, that production stops. The wiki tells players to
  raise the limits as the town grows. This is exactly the "all woodcutters stop at 10 per head"
  behaviour the owner does not want. It also needs constant hand-tuning, because it does not grow
  with the town.
- **The Settlers III and IV:** a goods priority system. The player sets what *share* of a good goes
  to which kind of building, and what tools or weapons are made (counts with step arrows in IV).
  Shares are a natural fit for sliders that move together: the total is always 100%.
- **Dwarf Fortress work orders:** "make N when stock is below M". In practice the conditions only
  *restart* an order, so batches overshoot (a "less than 9" order with a batch of 10 ends at 19),
  and players fight the counting. The lesson: compare against what the town really holds, and
  move gradually rather than in batches.
- **Timberborn:** workplace priority. When there are too few workers, low-priority buildings empty
  completely. Players ask for a minimum staffing per building. That is the same wish as "some
  stop, a few keep working".
- **Farthest Frontier / Manor Lords** (from forum requests, not official mechanics): players ask
  for idle workers to join a labour pool instead of standing at an empty workplace. That is what
  releasing workers does here.

Take-aways for us:
1. Targets should **scale with the town** (per head) and have a **floor**.
2. The response to a target should be **gradual**: the share of places wanted falls smoothly
   around the target, rather than switching off.
3. Workers no longer needed should be **released** into a free pool: hands for hauling and
   building, and recruits for the army.
4. If sliders are to move together, they must **share one budget**. Here that budget is the
   workforce, and the prediction shows what each setting costs.

## The core mechanism (common to every option)

For each good, a **target** and a **want** curve:

- **Target** = max(floor, per head x people x focus).
  - Example defaults: wood 3 per head, floor 200; food: lean days' worth per head; tools: one per
    worker in a trade that uses them (as today).
  - **Focus** is the slider's multiplier, from 0.5x to 3x.
- **Want**: how much of an industry's places are wanted, from how full the stock is against its
  target (r = stock / target):

  want = 1 - smoothstep(1 - spread, 1 + spread, r)

  `smoothstep` is the S-curve the generator already uses: plain arithmetic, so it stays
  deterministic across machines (no `exp` or `erf`). With a spread of 0.5:

  | Stock against target | 50% or less | 75% | 100% | 125% | 150% or more |
  |---|---|---|---|---|---|
  | Places wanted | all | 84% | half | 16% | none, but one worker stays until twice the target |

  It looks like a normal distribution's cumulative curve, which is the "soft normal distribution"
  asked for. The spread is the width of the bell; a wider spread means smoother, earlier slowing.
- **Active places** per building = want x its places, rounded (largest remainder across the
  industry's buildings). Workers over that number are **released** to the free pool, the one living
  furthest away first. This uses the same path as today's farm helpers (`places()` and the `over`
  release in `assign`).
- **Inputs follow outputs:** when arms are wanted, their iron, coal and wood targets rise by what the
  missing arms need (the recipes are known: `npc.rs:471-483`, `recipe_of`). A war focus then also
  sets the mines and smelter working. One slider, not five.

This replaces most of the hard thresholds in `has_work` with one rule, and it is what frees
workers.

## Options

### Option A: soft targets only (smallest)

- The core mechanism, with fixed defaults per good.
- The town hall's card shows each target group with `-` / `+` steps for its focus (the garrison
  panel's widget). The groups are food, wood, stone, metal, goods and war.
- Cards show active workers (see *Showing who works*).
- **No linking:** each group's focus is independent.
- **Founding:** a group wanted at full for two days with every place filled founds one more
  building of that kind, when there are jobless villagers to staff it and wood to build it.
- About one PR. Small risk.

### Option B: targets plus linked focus sliders with a forecast (recommended)

Option A, plus a **town plan panel** opened from the town hall:

- **Sliders:** one per group (food, wood, stone, metal, goods, war).
  - A slider sets the group's **weight**. The weights are shown as shares that always add to
    100%, so raising war visibly lowers the others' shares. That is the "adjust one, the others
    adjust" behaviour.
- **Forecast per group:**
  - stock, target, yesterday's change, and days to the target
  - **workers wanted** (want x places) against **workers it would get**
- **How a short workforce is shared:** when more workers are wanted in total than there are, they
  are shared by weight: every group gets its share, and what a group cannot use flows to the
  others (water-filling). So moving war up moves workers from the other groups in the forecast at
  once, before the town follows.
- **Presets:** Peace, Build-up and War economy, each a set of slider positions; then fine-tune.
- **Founding** as in A, but driven by the forecast: a group whose days-to-target is long and whose
  places are all filled founds more buildings. Under War economy that means weaponsmiths,
  arrowsmiths, smelters and mines.
- Needs a new slider widget (dragging is already tracked) and a rate estimate per worker.
  - The estimate comes from each building's `made` per worker-day, and from recipes where there is
    no history yet.
- About three PRs: core and display, panel and forecast, founding and war cascade.

### Option C: a labour budget (most control)

- The sliders **are** the workforce: war 30%, food 25% and so on, of all working villagers.
- Targets only decide when a group's share may fall idle and be lent out.
- `assign` is rewritten around shares instead of the work order. This is the Settlers model.
- **Strength:** the most direct control over how many are free for the army.
- **Weakness:** it asks the player to manage people, not goods. It fights the current work order
  (`Promote`), and the town no longer balances itself when a stock runs out.
- About three to four PRs, with more rework of existing code.

## Showing who works (for any option)

- **D1, present workers (recommended):** a card says "AT WORK 1/2", counting only those working
  there right now. At night, or with no work, it says 0/2, with the places reserved as slots.
  The places shown are today's active ones (`places()`), with the kind's most in grey (for
  example "1/2 of 4").
- **D2, assigned workers:** the count is everyone holding the job. With release (as above) it
  drops to 0/2 when no work is wanted, but stays 2/2 at night while they sleep.

## Living near the work (for any option)

- **H1, the nearer worker takes over (recommended):**
  - A new hire is the free villager living nearest the workplace, not the workplace nearest the
    villager.
  - Every few days, two workers of the same trade swap places if both walks get shorter.
  - Simple, nobody moves house, and the commute shrinks.
- **H2, workers move house:** when a bed is free much nearer a villager's work, they move there
  (and their family with them). More realistic, more to get right: pantries, children, partners
  working elsewhere.
- **H3, both:** H1 first, H2 later.

## Defaults to start from (to be tuned)

| Group | Goods | Per head | Floor | Spread |
|---|---|---|---|---|
| Food | all edible goods | lean days x 1 | 100 | 0.5 |
| Wood | wood | 3 | 200 | 0.5 |
| Stone | stone | 1 | 80 | 0.5 |
| Metal | iron ore, iron, coal | 0.5 | 30 | 0.5 |
| Goods | tools, barrels, ale, leather, cloth | by demand as today | - | 0.5 |
| War | arms, armour, arrows | for the garrisons' places as today, x focus | - | 0.5 |

## Decisions (owner, 2026-11-18)

1. **Option B:** soft targets plus linked focus sliders with a forecast.
2. **Wide curve:** spread 0.5. All places are wanted at half the target, half at the target and
   none at 1.5 times; one worker keeps going until twice the target.
3. **D1, present workers:** a card counts only those working there now (0/2 at night and when no
   work is wanted). The places stay reserved as slots.
4. **H1:** the nearer worker takes over. New hires are the free villagers living nearest the
   workplace, and workers of a trade swap places when both walks get shorter.

## Phases (one PR each; tests, docs, screenshots)

| Phase | What | Checked by |
|---|---|---|
| 1 | Targets per group (per head, floor, focus 1x), the want curve, active places per building, surplus workers released (the furthest-living first), one kept until twice the target; cards show present workers and today's places; hard thresholds in `has_work` give way to the targets | Tests: a full wood stock lets woodcutters go but one; at half the target every place is filled; those let go are jobless and are recruited first |
| 2 | The town plan panel from the town hall: a slider widget, a weight per group shown as shares of 100%, the forecast (stock, target, change, days to target, workers wanted and got), the workforce shared by weight when short (water-filling), presets Peace, Build-up and War economy | Tests: raising war moves workers from other groups in the forecast and then in the town; shares add up to 100% |
| 3 | War and founding: input targets follow output targets through the recipes; villagers found more buildings of a group that stays short with every place filled, when there are free hands and wood | Tests: a war focus starts the mines and smelter and founds a weaponsmith when the arms stay short |
| 4 | The nearer worker takes over: hires by distance from the workplace, same-trade swaps every few days | Tests: two workers living across each other's work swap; the total walk shrinks |

## Sources

- Banished Wiki, [Resource limits](https://banished.fandom.com/wiki/Resource_limits) and
  [Town hall](https://banished.fandom.com/wiki/Town_hall);
  [Banished: setting resource limits](https://gamepressure.com/banished/setting-resource-limits/z26084)
- [The Settlers III (Wikipedia)](https://Www.Wikipedia.org/wiki/The_Settlers_III);
  [The Settlers III controls (StrategyWiki)](https://strategywiki.org/wiki/The_Settlers_III/Controls);
  [Settlers 4 tool production (GOG forum)](https://www.gog.com/forum/the_settlers_series/settlers_4_toolsmith_not_producing)
- Dwarf Fortress Wiki, [Work orders](https://dwarffortresswiki.org/Work%20orders);
  [conditions restart, not stop (bug tracker)](https://dwarffortressbugtracker.com/view.php?id=9972)
- [Timberborn: per-slot job priorities (feature request)](https://timberborn.featureupvote.com/suggestions/297296/comment/697837)
- [Idle workers into the labour pool (Crate forum)](https://forums.crateentertainment.com/t/make-idle-workers-especially-farmers-join-the-labor-pool/122161)

## Outcome

- Phase 1 (2026-11-18): targets for food, wood, stone and metal (coal, iron ore, ingots), the
  smoothstep want curve, `Building::wanted` and the general release in `assign`, a day's idleness
  letting any other workplace's people go, `Game::at_work` on the cards ("At work 1/2", "Off work
  0/2" at night, "Not needed now 0/2"). The goods and war groups stay on their demand rules
  (`carpentry_but`, `armament_but`) until phase 3. In the `ui` scenario's village after twelve days:
  34 of 94 villagers free against 21 of 97 before; wood 450 against a target of about 376 (751
  before); food and stone about as before. Test: `woodcutters_ease_off_around_the_wood_target`.
  The 10,000-villager bench: 1.9 ms a tick, the same as main (2.1 ms).
- Phase 2 (2026-11-18): the town plan panel under the hall's pinned card - a slider per group
  (food, wood, stone, metal and now war), shares that always add up to 100 (`reshare`), the
  presets Peace, Growth and At war (named so the three fit the panel), the forecast per group,
  and the hands shared out by the shares when short (`share_out`). The war group's aim is the
  garrisons' wants times its focus. The hands the plan can share leave out workers at unplanned
  trades ahead of every planned trade, so the work order still decides between trades (found
  when the work-order test failed). Bench 1.7 ms a tick. Tests:
  `plan_shares_move_together_and_share_out_the_hands`, `raising_a_share_moves_workers_to_it`.
- Phase 3 (2026-11-18): the arms still wanted raise the aims for wood, iron, coal and iron ore
  (`war_inputs`, worked out once a plan pass into `Game::plan_extra`), and the villagers found
  another workplace for an industry under half its aim with every place filled (`plan_short`, a
  rule in `settle` after the garrisons' first smiths), while there are jobless villagers to work
  it. Bench 1.9 ms a tick. Tests: `a_war_focus_raises_the_aims_for_what_arms_take`,
  `villagers_found_another_workshop_the_plan_is_short_of`.
- Phase 4 (2026-11-18): the nearer worker takes over, once a day at midnight (`nearer_hands`):
  same-trade swaps when both walks get `SWAP_GAIN` shorter, and a free villager living
  `COMMUTE_GAIN` nearer than a workplace's furthest worker takes that place. Not built as planned:
  hiring itself still goes by the villager's nearest workplace (`assign`); the midnight
  take-over brings a nearer free villager in within a day, without rewriting `assign`. Reach is
  judged from the home's door, as in hiring (from the middle of the house the way-finding field
  never reaches - the first try swapped nobody). Bench 1.7 ms a tick. Test:
  `workers_living_by_each_others_work_swap`.
