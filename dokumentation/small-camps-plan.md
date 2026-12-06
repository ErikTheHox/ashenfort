# A small company's camp: tents and fire

**Status: built (2026-12-06).**

The owner, 2026-12-06: "smaller troops like the spawn army should not be building large camps if
<20 soldiers then never build a perimitor just do tents and fire".

Asked, and answered: the kitchen tent and the wood pile stay (the soldiers out at their post eat,
drink and take arrows from the kitchen tent; the wood pile feeds the fires); under 20 soldiers
nothing grows round the camp - no fence, no watchtowers, no crates and barrels.

## What there is

A company's camp (`sim::camp`) is its tents round camp fires, a kitchen tent and a wood pile.
One that stays grows, for the look (`Camp::fence`, `towers`, `clutter`; `Game::keep_camps`): a
fence of stakes round it from its third day (`CAMP_FENCE_DAY`), a little watchtower at each
watch post from its fifth (`CAMP_TOWER_DAY`), and crates and barrels, two a day. Every camp,
whatever its company's size.

## Built

- `config::CAMP_SMALL` (20): `keep_camps` grows a camp's fence, watchtowers and clutter only
  while its company has CAMP_SMALL soldiers or more, counted each day - a company grown to 20
  gets them from then; what grew stays if it falls below. A smaller company's camp is its
  tents round its fire (two fires from 13 soldiers, as before), its kitchen tent and wood pile.
  A company moving into an old camp keeps what grew there (`reuse_camp`, as before).
- Test `a_small_companys_camp_grows_nothing` (`tests/sim.rs`): a company of 10 camped past
  its fifth day - its tents, fire, kitchen tent and wood pile, and no fence, watchtowers or
  clutter; it fails without the rule. `a_camp_that_stays_grows_and_rots_when_left` is now a
  company of 20 (`posted_company_of`).
