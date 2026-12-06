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

## Built (2026-12-06)

**The pictures.** Six, each 128 pixels, plans in `tools/people_plans.py` drawn to the frame's
own measures (a horse cart's cell 14 world pixels across, a hand cart's 8), painted by
`tools/paint_parts.py` ("..., seen from directly overhead, a smooth painting with fine detail,
not pixel art, plain white background, no horse, no shadow"), 10 generations each, 60 in all,
each good at the first seed: a horse cart (planks, four spoked wheels, shafts), the settlers'
covered wagon (canvas over hoops), the fire wagon (red sides, a water tank in iron hoops), a hand
cart, the water cart (a barrel along it), and a pale heap of sacks and crates. In the atlas's
cells 17 to 22 (`tools/people_atlas.py`; `people.png` now six rows).

**Where they are drawn.** Every place a cart was drawn calls `render::cart` (kind, load), which
at the nearest view with the painting on hands it to the painting as a `figure::Beast` of a cart
kind, else draws the frame's sprite as before: a hauler's on the road (`carts_pass`), one parked
at home for the night, the carts passing through, the stores' and the logistics center's
(`life::clutter_pass`), the forester's hand cart, the fire brigade's fire wagon or water cart, a
mine's and a mason's horse carts (`horses_pass`), and a mine's ore hand cart (`people_pass`).
`Painted::people` draws the cart with a shadow, lit where it stands, then its load: logs (the
villagers' log bundle along the bed), or the heap tinted to the good's colour as a whole
(`render::load_tone`, `load_colour` averaged over a bed) - a horse cart two heaps, one turned
round, a hand cart one. Under canvas, and in the fire carts, nothing shows. The horse after it,
the hauler over both.

Test: `painted_carts_are_left_to_the_window`. Screenshots: `painted-people/carts.png`,
`carts_window.png`.
