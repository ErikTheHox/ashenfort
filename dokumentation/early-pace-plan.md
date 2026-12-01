# A slower first year - plan (2026-11-27)

The owner, 2026-11-27: the weaponsmith should come "roughly same time or a few days after the
first wave" so that the militia and the bowmen meet it, the building at the start of a game
should go slower, and "in the best of world, the player will not have time to reach end tech
before first day of the next year". Then: wood from building in the forest as slow as the
forester's, and the levers for a slower path to iron tools.

## Measured before (the villagers building, the stand-in's garrisons)

A year is 32 days; the waves come on days 20, 26 and 32.

| Full-size map, seed 1 | The villagers | Arms chain rushed from day 2 |
|---|---|---|
| Fletcher built | 12.5 | 2.7 |
| Woodwright built | 14.6 | 2.7 |
| Iron mine built | 9.7 | 4.8 |
| Weaponsmith built | 14.5 | 10.6 |
| First sword | 14.7 | 12.2 |
| First tools | 20.5 | 19.5 |
| First mail | 23.6 | 19.5 |

- A menu-started game has AUTO BUILD unticked: the player places everything, and a weaponsmith
  needed only a forester, a woodwright and a brick kiln marked.
- Cost was no brake: the towns held about 2,300 wood on day 20.
- Wood by source, full-size map, seeds 1-3, days 1-24: building sites 60-81%, foresters 14-35%,
  farmers 0-4%, free hands under 1%. A site clearer made 22-25 wood a day at the axe, a forester
  14-16: full pace against 0.7, no carrying, no planting day, and 10-20 hands clearing at once.
- On seed 2 the coal lies 1,222 px from the hall (the villagers reach 900): no coal mine, so the
  iron mine stays locked and the villagers never have iron.

## Built (PR of 2026-11-27)

1. **The forester's pace for felling** (`Game::fell_ticks`): site clearers, charcoal burners
   and free hands. Not the farmers on their own land: at the forester's pace a farm in thick
   forest sowed a third less its first spring (594 px against the test's 900), for 0-4% of the
   wood, and the owner had asked for faster farm clearing on 2026-11-26.
2. **Iron arms come with the waves** (`Game::opens`, `Game::mail_in`), for the player and the
   villagers, while the raids are on: iron mine day 16, weaponsmith day 20 (the first wave),
   ballista and mail day 32 (the third wave, the first day of the second year). *The ballista's
   and mail's lock taken off on 2026-12-01 (the owner: "i dont like artificial locks"); the iron
   mine's and the weaponsmith's later that day (the owner: "no building should be locked to a
   timestamp"): no building waits for a day.*
3. **Iron step by step**: a smelter needs an iron mine built, a smithy a smelter built.
4. A garrison's company waiting for its kit holds no other back (swordsmen with no sword kept
   the same garrison's bowmen from being raised: `Game::enlist`).

The figures after are in gameplay.md, *No building waits for a day* (which keeps them since the lock went, 2026-12-01), and the PR.

## Not built - the other levers, for when these are not enough

| Lever | What it does | Control | Work |
|---|---|---|---|
| Fewer fellers on a site | Two at most, in place of three or four | Indirect | Tiny |
| Sites only fell | The logs wait for a forester to cut up: foresters the only wood | The hardest brake, slows all building | Small |
| First firing | A new smelter makes nothing for N days | Exact | Small |
| Iron in the price | A smithy costs 10 iron to build | Indirect | Small |
| Slower recipes | One tool from an ingot, slower smelting | Slows the spread, not the first tool | Tiny |
| An ore roasting pit | Iron ore and wood in, roasted ore out, burning for days as the charcoal kiln: before all iron, so tools, swords and mail together | Its burn days | Large: a building and a good |
| The same calendar for the town | Summer: brick kiln, potter, tannery, coal mine. Autumn: brewery, horse farm, hauler, leatherworker, weaver. Winter: smithy, armory, tavern, alehouse, town house, fire brigade. Food never locked | Exact | Small |

Not recommended: population thresholds (immigration is automatic, so they are a noisier
calendar, and they clash with the population padlock), and raising wood costs again.
