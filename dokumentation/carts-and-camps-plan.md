# More carts, and camps in clearings: plan (2026-11-18)

Goal (owner, 2026-11-18): use carts and horses more - they are one of the game's best looks -
perhaps with more workers at the hauling stations. Travellers and newcomers should spend up to an
hour finding a clearing, however small, to camp in; camping in a forest, they fell some trees to
fit.

## What there is

- A hauler setting out from a store with a load takes a cart if the store has one: a hand cart
  (3 loads) or, with a spare horse fed that day, a horse cart (6 loads, half again as fast).
- Every mine keeps its own horse cart: once 10 of its output wait, its first miner drives it to
  the nearest store with room and back (`Building::cart_away`, `Npc::mine_cart`).
- The logistics center: 3 haulers with a cart each all day, 4 horses at its rail; the carpenter
  makes a cart for every 25 people and a horse cart for every 60.
- Newcomers and travellers more than 400 px from the hall at bedtime camp where they stand on
  the road (`make_camp`: a fire, a tent for every two), forest or not.

## Decisions (owner, 2026-11-18)

1. Cart uses, all four: a bigger logistics center, timber wagons, harvest wagons, a trader's
   wagon.
2. Camp search: up to an hour, on the way - from an hour before dark they look along and beside
   their road for a small clearing; the first found is their camp; at dark, the clearest spot
   seen.
3. Trees on the camp's ground: the grown-ups fell them before pitching, a few logs feed the
   fire, the rest are left lying; the clearing stays.

## Phases (one PR each)

| Phase | What |
|---|---|
| 1 | A bigger logistics center: 6 haulers, 8 horses at its rail, a horse cart for every 30 people |
| 2 | Timber wagons: a woodcutter keeps a horse cart, as a mine does; once 10 logs wait, one woodcutter drives them to the store |
| 3 | Camps in clearings: the hour's search, felling to fit, logs left |
| 4 | Harvest wagons: at harvest a farm's grain goes to the store by horse cart from its barn |
| 5 | A trader's wagon: every few days a trader drives in on an old road, sells goods at a market or the hall for coin, and drives out |

## Outcome

- Phase 1: `Kind::Logistics` 6 places, `RAIL_SPOTS` 8 (the rail along the whole front, 3.5 px
  apart), `HORSE_CART_PEOPLE` 30. Seen in the `carts` scenario (`cart_yard.png`, its center now
  given 10 horses).
- Phase 2: timber wagons. `Kind::own_cart` generalises a mine's own cart to the woodcutter's hut
  (no gin horses): a horse sent and fed as a mine's (hay brought to the hut), logs stacked at the
  hut (`output_of` is wood) while it has its horse, the wagon driven by the woodcutter who brings
  the tenth log. The hut's horse is kept out of the spare horses, or haulers would have taken it.
  Test: `woodcutters_drive_their_logs_in_a_timber_wagon`.
- Phase 3: camps in clearings. The hour's search (`look_for_camp`), felling to fit
  (`fell_for_camp`, stopping once nine tenths of the ground is clear - felling to bare ground took
  the whole night), logs left lying (`Game::logs_lying`). A chosen spot is a `Camp` with nobody
  in it, not drawn, forgotten by day if the group got in. Tests:
  `a_group_in_the_forest_fells_trees_to_camp`, `a_group_at_dusk_camps_in_a_clearing_it_finds`.
- Fix (2026-11-18): the owner saw a horse flying to a camp. The search kept the best spot seen
  anywhere about the group, and at dark every member drifted straight to it, up to 360 px - a
  rider glided over the forest. Now the search looks only along the group's road ahead and 40 px
  either side, a member joins the camp only within 50 px (else camps where they are), and a rider
  does not fell. The forest test checks nobody moves more than 80 px once stopped.
