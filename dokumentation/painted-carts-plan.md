# Painted carts

The owner, 2026-12-06: "We also need to render the horse carts, they are still the old design"
- after every horse was painted (`npc-fidelity-plan.md`, *The animals*, the horses: "the
wagons left pixel art").

## Asked and answered

- **Which carts:** all of them - the horse carts (a hauler's wagon, the settlers' covered
  wagon, the fire wagon) and the hand carts (plain, and the fire brigade's water cart), so no
  cart is left pixel art beside painted people (recommended).
- **Loads:** two painted load pictures - a heap of sacks and crates, and a stack of logs for
  wood - laid in the bed, tinted to the good's colour, as the painted people carry a sack in
  its colour (recommended).

## What there is

The frame draws each cart from a function of its own place (`render/mod.rs`): `wagon` (a bed
nine long and five wide on four wheels, shafts ahead; planks, a load, or canvas), `fire_wagon`
(a wagon's bed, red rim, a water tank), `hand_cart` (a bed four by four on two wheels) and
`water_cart` (a hand cart with a barrel). They are drawn on the road (`carts_pass`), parked at
their buildings, at the mines (an ore hand cart) and passing through (`life.rs`). Their horses
already go through `render::steed`: painted at the nearest view with the painting on.

## Work

1. The pictures, seen from straight above, the shafts up the picture: the wagon's bed and
   wheels, its canvas, the fire wagon, the hand cart, the water cart; the load heap and the
   log stack. Plans in `tools/people_plans.py`, painted by `tools/paint_parts.py`, laid into
   `assets/painted/people.png` by `tools/people_atlas.py`, as the horses were.
2. Drawn as the horses are: at the nearest view with the painting on, each cart goes to the
   painted figures (`figure::Beast`, new kinds) instead of the frame, everywhere a cart is
   drawn; the load tinted to its good.
3. Shots in the window, painted; docs; merged.
