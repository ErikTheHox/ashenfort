# A small company's camp: tents and fire

**Status: being worked on (2026-12-06).**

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

## To do

1. `config::CAMP_SMALL` (20): a camp whose company has fewer soldiers grows nothing - no fence,
   no watchtowers, no clutter. Counted each day, so a company grown to 20 gets them from then.
2. A test: a company of fewer than 20 camped past its fifth day has none of them; one of 20 has.
3. Docs: `gameplay.md` (the camp), `architecture.md`, the test list.
