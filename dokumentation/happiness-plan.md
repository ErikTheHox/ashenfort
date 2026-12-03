# Contentment, unrest and house tiers (plan)

**Taken out 2026-12-03** (the owner): contentment and unrest are gone, each villager has bonuses
instead, and a house's next roof a flat price (`npc-bonuses-plan.md`). The rest is kept as it was.

Status: plan, 2026-11-19, with the owner's choices (end of this file). Phase 1 (contentment)
built 2026-11-19: the needs reckoned daily by tier (pottery waits for the kiln), contentment, a
tavern near by worth 15 more, the house card and the town screen; no effects yet. Every house is
tier 1 until phase 3 (until then the roofs keep their old thatch or shingles at random). Phase 2
(effects) built 2026-11-19: work pace (only the work itself, so a mill grinds some 8% more with
happy millers than unhappy ones), births, newcomers and staying by the town's draw, taxes by tier.
Phase 3 (tiers) built 2026-11-19: roofs by tier (cottages and town houses start under thatch),
shingles earned after a happy season (10 wood carried to the house, a roofer's 1,200 ticks); tiles
wait for the kiln (phase 5). Phase 4 (unrest) built 2026-11-19: a household unhappy two seasons
leaves by an old road, not while the dead are on the map; no strikes (as the owner chose).
Phase 5 split in two (the owner: the kiln replaced by two buildings, a tile kiln and a potter,
fed by a clay pit that must stand by water). 5a built 2026-11-19: clay and roof tiles, the clay
pit and the tile kiln, tile roofs for tier 3. 5b built 2026-11-19: the potter, pottery fetched
home and lasting three years, a tier 2 need. All phases built.

## The owner's ask (2026-11-19)

> but 5 we also want to expand on, an agent has been working on clothing. so the unreset we want
> to start with, plan what and how it will effect, a happy state on quality and even upgradable
> houses with tiers. using tiled roofs to define different levels of state like 3 states of house
> qualities.

## What there is

- **Needs only kill.** Hunger and cold (now with clothing) kill (thirst did too until 2026-11-20) when they run too long;
  nothing makes anyone unhappy or slower first. The roadmap's open question - "should hunger,
  cold and crowding also cause unrest, or only death?" - is still open.
- **Ale** is the one mood today: the more of the grown-ups had ale the evening before, the faster
  the farmers, foresters and miners work, up to a tenth (`ALE_CHEER`).
- **Newcomers** decide to come at about 12 a day while there is food to the next harvest (three in
  ten of that in winter), up to 48 waiting. Travellers stay at 3% a day, 10% if the town is fed,
  10% more with a tavern (`STAY_CHANCE`). Births go by season (`BIRTH_CHANCE`).
- **Taxes:** a coin a day for every 5 grown villagers.
- **Houses:** a cottage (`House`) is roofed in thatch or wood shingles at random when it is marked
  (`style`, a hash); a town house (two households, from 100 people with stone) in clay tiles. The
  three roofs already exist - thatch in streaks, shingles in staggered rows, tiles in ribs. No
  house ever changes. The roadmap decided on 2026-11-15 that "houses move up a level by
  themselves", but it was never built.

## What to build

### Contentment, house by house

Each lived-in house has a contentment of 0 to 100, its household's. Each day it moves a few
points toward what its needs being met is worth, so it never flips overnight:

| Tier | Roof | Needs (each adds to the score) |
|---|---|---|
| 1, a cottage | thatch | food in the pantry, water, warm (fuel in winter) |
| 2 | wood shingles | the above, and: everyone dressed for winter, pottery in the house, a market within reach, a fire pit within reach |
| 3 | clay tiles | the above, and: ale of an evening, three kinds of food or more eaten in the week, safe (none of the household killed, and no fire set by the dead within reach, this season) |

A tavern near by (within 200 px) lifts a household too, at any tier (the owner, 2026-11-19). Since 2026-11-21 "near by" is a 20 second walk along the way there, and an alehouse counts too (`gameplay.md`, contentment).

States: **happy** from 70, **content** 40 to 70, **unhappy** under 40. A house at a higher tier
expects more: a tier 3 house without ale or variety is less content than a cottage with all a
cottage needs.

### Tiers, shown by the roof

- Tier 1 thatch, tier 2 wood shingles, tier 3 clay tiles - for cottages and town houses alike.
  Every house starts at tier 1 (thatch).
- **Up a tier:** a household happy for a whole season, its tier's needs all met, marks its house
  for improving. It is a small site job for the builders: wood for shingles; roof tiles for tiles.
  When done, the house is drawn again under its new roof. A tier once reached stays.

### Clay, the tile kiln and the potter

- As built (the owner, 2026-11-19): three buildings. A **clay pit** stands by water and digs
  **clay** (a good). The **tile kiln** fires clay, with wood, into **roof tiles** (for tier 3
  roofs). The **potter** makes **pottery** (pots, jugs and bowls) of clay. (The plan was one tile
  kiln with its own pit, making both.)
- **Pottery** is a household good: a house fetches a load from the stores, as clothes are fetched,
  and it lasts a few years. It is one of a tier 2 house's needs - so a town needs a kiln for its
  shingled houses to be fully happy, which they must be to earn their tiles.
- Villagers found a kiln once houses are reaching tier 2.

### What it changes

- **Work:** a happy household's grown-ups work a tenth faster (as ale does), an unhappy one's a
  sixth slower.
- **Children:** more often in happy houses, seldom in unhappy ones.
- **Newcomers:** word gets round - the town's average contentment makes the 12 a day anything
  from half to half again, and travellers more or less likely to stay.
- **Taxes:** a higher tier pays more (tier 2 twice, tier 3 three times a cottage's share).
- **Unrest** (as decided - slower work and fewer children, above, then leaving; no strikes): a
  household unhappy two seasons on end packs up and leaves by an old road, its house empty for
  the next newcomers. Nobody
  leaves while any of the dead are on the map (the owner, 2026-11-19): when war surges, people
  are trapped in the town, however unhappy.

### Shown

- The roof is the tier, at any zoom.
- The house card: tier, contentment (happy, content, unhappy), and which needs are met, as icons.
- The town screen: how many houses are happy, content and unhappy, and at each tier.
- The top bar (2026-11-19): the average contentment, green rising or red falling since the day
  before; pointing at it, the happy, content and unhappy count and why it moved
  (`Game::daily`: the average and how many houses went without each need, today and the day
  before).

## Phases (one PR each; tests, docs, screenshots)

1. **Contentment:** the needs per household, the daily score, the house card and town screen. No
   effects yet, so it can be seen and tuned first.
2. **Effects:** work pace, births, newcomers and staying, taxes.
3. **Tiers:** the roofs by tier, the improving job and its materials, the needs by tier.
4. **Unrest:** leaving.
5. **The tile kiln:** clay, roof tiles and pottery; pottery as a household good and need. (Before
   phase 3's tile roofs can be earned; it may come right after phase 2.)

## Questions (recommended answers first)

1. **What tier 3's tiles are made of.** Recommended: a tile kiln, a new workshop that burns roof
   tiles from clay it digs at a riverbank, with wood - a new good and chain, like the others. Or:
   stone, with no new building.
2. **How hard unrest bites.** Recommended: slower work, fewer children and newcomers, and a
   household unhappy two seasons leaves. Or: only slower work and fewer newcomers, nobody leaves.
   Or: all that, and the unhappy also stop work for days at a time (strikes).
3. **Down a tier?** Recommended: no - a tier reached stays; only contentment falls. Or: a house
   unhappy a whole year drops a tier (patched with thatch).
4. **What a higher tier gives.** Recommended: more taxes, faster work, more newcomers. Or: also a
   bed more per tier.

## The owner's answers (2026-11-19)

- **Roof tiles:** a tile kiln - and pottery (made there too; written in above as a tier 2 need).
- **Unrest:** slower work, fewer children and newcomers, and a household unhappy two seasons
  leaves.
- **Down a tier:** no; a tier reached stays.
- **What a higher tier gives:** more taxes, faster work, more newcomers. (Since 2026-11-25, the
  owner: no more taxes; faster work, shingles 5% and tiles 10%, `ROOF_PACE`.)
