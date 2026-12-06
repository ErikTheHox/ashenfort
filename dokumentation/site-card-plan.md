# A building site shows the site's card (2026-12-06)

The owner, 2026-12-06: "my paving yard is being built but when i click on it it gives the modal
of the finished building, i am expecting the "under construction" modal giving me progress and
need, it was 9% build when mouse hover the buidling. check this for all buildings under
constructions, even add test".

**Status: built (2026-12-06).**

**Why.** A building with a panel of its own has two tabs, the panel's and the card's
(`Session::tabs`), and opened on the panel. The garrison, the towers and the hall have their
panels only once built, so their sites opened on the site's card; but a town planner's (PLAN)
and a paving yard's (ROADS) have theirs on the site too - to be set before it is built (the
owner's, 2026-11-25) - so a click on their site showed the panel, as the finished building's,
the site's card a tab away. And a town hall's site (the hall is `Game::hall` from the moment it
is marked out) showed the town plan, not its card.

**Built.**

- `Session::on_card` (`ui/card.rs`): a site opens on its card, any other on its panel;
  `store_tab` now holds those turned from their first tab (`turn_tab`, from the card's panel tab
  or the panel's planks). `card_shown`, the paving yard's and planner's panels and the planks'
  pressed tab ask it.
- A town hall's site shows its card (`card_shown`) and does not open the town plan
  (`plan_panel`).
- Test `a_site_opens_its_sites_card` (`ui.rs`): a paving yard's site made every kind the build
  menu offers (but walls and moats, whose line has its card) in turn, each clicked: its site's
  card alone - with the rule as it was it fails at the town planner. Its ROADS a tab away; let
  go and clicked anew, its card again; built, its ROADS first. A town hall's site: its card, not
  the plan.
