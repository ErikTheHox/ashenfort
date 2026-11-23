# Smiths: where they stand, how many, and what they keep

The owner, 2026-11-23: a smithy where it is needed, not bound to the smelter, and the smithies
spread out; an arrowsmith where it is needed - by the archery range, by the walls and towers; and
the weaponsmiths that multiply looked into. "We need an amount stored based on population size;
having them ready to go when supply goes low is not bad - just so we do not overproduce weapons
we can allocate."

## What was measured (2026-11-23, four towns of their own with the stand-in defence, 28 days)

The weapons were never overproduced: the stores never held more than the garrisons wanted. What
multiplied was the workshops and the hands standing in them.

- The worst town (181 people, before the workshops fetched their own): 10 weaponsmiths with 20
  smiths, one smelter, no iron in store all year; spears 2 of 20 wanted, shields 1 of 40, mail 0
  of 52. Four arrowsmiths with nothing wanted of them, 35 iron on their shelves.
- After the workshops' day's stock (`Building::day_units`: 15 iron a weaponsmith, 14 an
  arrowsmith or smithy): 5 weaponsmiths and one going up, 4 arrowsmiths, 2 smelters; 3 iron in
  store, 51 at the weaponsmiths, 39 at arrowsmiths making wooden arrows, none at the smithy; 11
  of 13 farms, foresters and mines under one tool a place; swords 6 of 20, mail 0 of 45.
- Another town: 4 smelters and a fifth going up with no ore to smelt.
- Two towns with no iron at all: 4-6 arrowsmiths each for one archery range.

Why:

- `Game::plan_short` founds another smith when the stores hold under half of what is wanted,
  every one of its kind is built and fully staffed, and something can be made (`armament`). It
  does not ask whether those that stand are waiting for metal. The same holds for the smelters:
  ingots under half the aim and every smelter staffed, though the ore is what is short.
- `Game::arming` counts the iron on every smith's shelf as metal for each of them, so a smith
  with none of its own "has work" (`has_work`) and keeps its people.
- `haul::supplies` gives an arrowsmith a day's iron whatever it is making.
- What is wanted (`Game::arm_wants`) is a kit for every free place in a garrison up to
  `KIT_STOCK` (20) each, mail for every soldier without, and `ARMS_FLOOR` (10) of each weapon
  with no garrison: nothing to do with how many people there are.

## Phase 1 - where they stand (done, 2026-11-23)

- **Smithy** (`Game::found_smithy`): 40-100 px from a store that takes tools and iron, at the
  one with the most places of work that use tools within `SMITHY_GATHER` (400 px) and no smithy
  within that of them; never within `SMITHY_SPACING` (400 px) of another; after the first only
  where `SMITHY_PLACES` (12) such places stand together. The rule of one for every 150 people is
  gone: a smithy forges some 27 tools a day and a worker wears one out in 16 days, so one serves
  some 400 hands and more of them only shorten the carry.
- **Weaponsmith and arrowsmith** (`Game::found_smith`): by a swordsmen's garrison or an archery
  range with none of its kind within `SMITH_NEAR` (200 px); an arrowsmith then by a tower,
  ballista or arrow supply with none within `SMITH_NEAR_WALL` (300 px).
- The smelter stays between its mines (`Game::found_smelter`).

Measured after: weaponsmiths 59-120 px and arrowsmiths 42-105 px from their garrison; the smithy
72 and 365 px from the hall where it stood 870 and 795 px out by the smelter. The smiths still
multiply, now about the garrison: phase 2.

## Phase 2 - stop the multiplying (done, 2026-11-23)

Built as below (`Game::iron_spare`, `tools_iron`, `supplies_at`, `arming` by a smith's own shelf,
`plan_short`'s `busy`). Measured after, the two towns with iron at day 27: 4 weaponsmiths each
(7 and 4 after phase 1, 10 at the worst before), 3 and 4 smelters with ore for them (5 with none
before); every want met - swords 20 of 20 and 30 of 20, mail 21 of 20 and 20 of 20; tools at
the workplaces 53 for 32 places and 63 for 39, one workplace under a tool a place (in each of
the two runs before, one of the two towns had next to none: 10 for 47 places, and none for 39);
103 and 87 iron left in store where there were 0 to 5. The
arrowsmiths are as many as before (4-5): theirs is wood, never short - phase 3's cap. Iron
already on a shelf when a smith turns to something else stays there till it is wanted again.


- Another workshop only when those that stand are busy, not waiting for what they work on:
  weaponsmiths, arrowsmiths and smelters.
- Iron only for what is being made: an arrowsmith on wooden arrows fetches none, a smith with
  nothing wanted of it none.
- A smith has work only with metal it can get itself - on its own shelf or in the stores. One
  without lets its people go after a day, as the other workshops do, and takes them on again when
  the stock runs low.
- Scarce iron goes to tools first, then swords, then mail, then arrows: the tools speed the mines
  that dig the ore.

## Phase 3 - a reserve by the people (done, 2026-11-23)

Built as below (`ARMS_SHARE`, `PEOPLE_PER_WEAPONSMITH`, `PEOPLE_PER_ARROWSMITH`; the people are
`Game::pop`, soldiers counted; a cap of 100 allows a second from 101 people). And another
smelter only while the stores hold a day's ore for it: on one map seven stood with no ore in
store, a lump at the mine counting as ore to smelt. Measured after, the four towns at day 27:
3 and 2 weaponsmiths on the two maps with iron (about 250 and 170-240 people), 2-3 arrowsmiths
on all four (4-6 before), 3 smelters at most where the ore is short; shields, swords and mail
all above what is wanted (24 of each at about 250 people; 20 a garrison before, whatever the
town's size).

What it costs: with two arrowsmiths instead of five the arrows fill more slowly - 353 of 486
and 273 of 414 sheaves at day 27, where four and five had them full by days 23 to 27. Three quivers in store
for each bowman (`QUIVERS_IN_STORE`) is a large aim - 9 sheaves a place - and an arrowsmith
makes about 18 sheaves a day. If the bowmen run dry in a long game, raise the arrowsmiths' cap
before the reserve. A company of 60 hired at once is armed more slowly too: a weaponsmith makes
about 7 swords or mail a day.


- Wanted of each weapon: 10% of the people, never under `ARMS_FLOOR`, never over the free places
  in the garrisons it could be handed out in.
- At most one weaponsmith for every 100 people and one arrowsmith for every 150.

Each phase: a test, and the four towns run again. The aim: 2-3 weaponsmiths at 180 people.
