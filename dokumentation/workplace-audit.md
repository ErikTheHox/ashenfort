# Workplace audit (2026-11-24)

The owner: "Test each building, try to make sure it behaves as it should". First pass: the
workplaces, those with places to work at (`Kind::jobs`). Homes, stores, the military, walls and
roads are for a later pass.

## How

- **A town of its own**, `--scenario audit` (`running.md`): from the town hall alone, no raids,
  a year by default (`--ticks` for more). Each working hour every workplace is asked why it is
  not working (`sim::why`). Per kind: built, made against its card's figure for the hours at
  work, a hand's day's work, the share of each answer, full yards split by whether a load could
  be fetched. Also the seams and water near the hall, the town each season, the homes by tier.
  Run on Lake land seeds 1 and 2 at 4096 px, one and three years.
- **Each workplace on its own**, `tests/workplaces.rs`: those a town may never build (the clay
  and metal trades) and the core workshops, placed by the test as the player may place them,
  in a town of their own. Each must be at work some of the time and, in those hours, make at
  least half its card's figure.

## What was wrong, and what was done

| Finding | Done |
|---|---|
| A horse farm's count toward its next foal read as goods waiting: the status overlay showed FULL - WAITING FOR CARRIERS over it most of the time | Fixed: nothing waits there (`Building::made`); `why` says not wanted, or short of hay with its pair unfed |
| `why` said full for a workplace with no places wanted and a few units left (a stone quarry with 5 of its 20) | Fixed: full only with its yard full, else not wanted |
| A mine with its own horse cart was never on the carriers' list: with the cart out and the yard full it stood full | Fixed: a full mine is fetched from too. In the towns audited this was rare (2 looks a year); most of the "full" was the misreport above |
| Clay pit, tile kiln and potter never built: a clay pit is looked for within 320 px of the hall (`CLAY_SEARCH`), and on all four maps checked the nearest water was 409-1169 px away; 178 of 180 homes on seed 1 were tier 2, all short of pottery | The owner: the villagers keep to their build area in a real game; beyond it is the player's. Each works when placed (`tests/workplaces.rs`) |
| Iron mine, smelter, smithy, weaponsmith never built: coal beyond the 900 px mine reach (seeds 2 and 4: 921 and 980 px), and on seed 1 iron at 1,361 px, inside `IRON_SEARCH` (1,600) but outside the build area (1,000 since 2026-11-24) | As above: the player's to place; each works when placed |
| Mass starvation with no raids: newcomers grow the town four- to sixfold in years two and three (218 to 1,299 villagers on seed 1, 229 to 871 on seed 2), the food runs out over the third winter, and 928 and 423 starve | Open: to be looked into next. The same as "a town that outgrows its food" in `audit-2026-11-24.md` (seen there in a raided game); these runs were before its hunger fixes (PR #428) |

## Checked and as designed

Mines at about half their places most of the time (the town plan fills a planned industry by
how short of its good the town is); foresters and others not needed while their goods' stores
are full; sheep farms giving a wool a head a year; mills and bakeries mostly not needed (the food
plan); a farm's total counting the wood it fells clearing its land (so above its card's figure).
A logistics center has no rule in `why` (always "idle"); nobody sees it, its card being a store's.
