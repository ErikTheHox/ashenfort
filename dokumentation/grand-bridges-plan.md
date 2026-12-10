# Grand bridges: dragged bank to bank, wood then stone

**Status: being worked on (2026-12-06).**

The owner, 2026-12-06: "The brigdes needs rework. lets make a drag feature instead where i drag
from on side to the other. i also want it to be grand and big, first bridge will be wood, i mean
grand design is nice. then it shall be upgradeable for stone for a faster walk speed"

Asked, and answered (all as recommended):

- **The drag:** press on one bank, drag across, release on the other. The deck runs straight
  between the two points; refused unless both ends are on dry land. Up to about 160 px of
  water. Its wood goes by its length.
- **The look:** a 25 px deck (17 before; 17 again that evening, *Thinner* below), a railing on posts, timber piers in the water about
  every 20 px, and a pair of tall posts with lanterns at each end. The stone one the same
  layout, as stone arches and parapets.
- **Stone:** the wooden bridge walks at 1.7x grass, as now (`ROAD_PACE`); stone at 2.0x, as a
  stone road (`PAVED_PACE`). Upgraded from its card as a mine is: stone by its length brought
  to it, builders work it in, the bridge open meanwhile.
- **The town's own bridges** (`settle::found_bridge`): it lays the new wooden ones; stone is
  only ever the player's.

Then, the same day: "make bridges adjustable like walls, i want the grand feal, make the corners
always touch the banks on each side, but we want it to feal like it can be built anywjere. allow
bridges on small "streams" of water". Asked, and answered (as recommended):

- **Drafted like a wall:** dragged out, the bridge is a draft with a marker at each end, to
  grab and move; Enter or a right click builds it, Esc drops it.
- **Its ends snap to the banks, both ways:** wherever an end is let go - in the water or far
  up the land - it lands just onto its bank, both its corners on dry ground. So it can be
  dragged roughly anywhere across, and fits the crossing.
- **Streams too:** a bridge may cross a stream's thin water (`G_DITCH`), not only a river or a
  lake.

## What there is

`Kind::Bridge`: one rectangle (`BRIDGE`, `BRIDGES`), 17 px wide, its half-length `Pose::span`
from 8 to 30 (16 to 60 px). Clicked down; `Game::fit_bridge` sizes it to the water under the
click. Planks (`C_BRIDGE`) with a rail each side (`C_RAIL`); walked at `ROAD_PACE`; a cell of
it costs `COST_BRIDGE` to the flow fields, so people take one only to cross. 50 wood. Painted,
a strip over its pixels (`render::Strip::Bridge`).

## Phases

1. **Drafted and big.** The bridge tool drafts bank to bank as a wall does, its ends snapped
   onto the banks; the bridge 25 px wide, up to about 160 px of water, over streams too; wood
   by length; the town's own fitted the same.
2. **Grand.** Piers in the water, the railing on posts, the end posts with lanterns lit at
   night; the painted view's strip.
3. **Stone.** The upgrade from the card, stone by length, worked in by builders; a stone deck,
   parapets and arches, walked at `PAVED_PACE`.

Each phase tested, documented and committed.

## Built

### Phase 1: drafted and big (2026-12-06)

- `Tool::Build(Kind::Bridge)` drafts as a wall does (`ui.rs`, `Draft`): press on a bank, drag
  or click to the other, the end markers dragged; BUILD (Enter) lays it, DROP (Esc) drops it.
  The window: its length and its wood. (A wall's draft is built by Enter or BUILD, not a right
  click: the bridge's the same.)
- `Game::bridge_across(a, b)` (`settle.rs`, in place of `fit_bridge`): from the first water to
  the last along the line - a stream's too - on past an end in the water, `BRIDGE_ONTO_LAND`
  onto each bank past where the deck's whole width is dry; from the pixels' middles, so the
  same bridge wherever it is pressed. At most `BRIDGE_WATER_MOST` (160) px of water.
  `found_bridge` lays the village's by it.
- 25 px wide (`BRIDGE_HALF_WIDE` 12.5), half-lengths up to 90 (`BRIDGE_LONGEST`); the rail the
  outer 2 px each side. `check_place`: a stream is water to a bridge; both corners of each end
  rest on land (or a bridge).
- `Pose::build_costs` / `build_work`: a bridge's wood (`BRIDGE_WOOD_A_PX`, 1) and work
  (`BRIDGE_WORK_A_PX`, 160) by its length; every reader with a building goes through the pose.
- `COST_BRIDGE` 5, as a road (the owner's answer: people use a bridge as gladly as a road, a
  stream's too; 200 before). The soldiers' search took a bridge as grass because it was dear:
  it takes it at its cost now.
- Old bridges in a save keep their pixels; their footprint is the new width.
- Tests: `a_dragged_bridge_lands_on_both_banks`, `a_bridge_crosses_a_stream_and_is_walked`
  (`tests/sim.rs`, in place of `a_bridge_reaches_six_pixels_onto_each_bank`),
  `a_bridge_is_drafted_bank_to_bank` (`src/ui.rs`). Scenario `bridges`.

### Phase 2: grand (2026-12-06)

- The footprint `BRIDGE_OUT` (2) wider each side than the deck and rails; `Pose::bridge_material`:
  the rails' outer pixel a post (`M_STAKE`) every fourth; a tall post 4 by 3 at each corner, a
  lantern on it (`M_LANTERN`, `bridge_lanterns`), lit at night (`render::light`); a pier's head
  3 px along every `BRIDGE_PIERS` (20) px beyond the rails, more than 10 px from the ends, stamped
  on water only (on a diagonal river a bridge runs on over the land, and a pier stood on the
  bank); `C_NONE` elsewhere beyond the rails.
- Painted: the bridge strip 25 px across (it was 17), along `Pose::front` (a bridge of no span
  drew none); the posts, piers and lanterns show through it.
- `a_dragged_bridge_lands_on_both_banks` checks the built width, the lanterns and the piers.
  `bridges` shoots each bridge close, by day and by night.

### Phase 3: stone (2026-12-06)

- A finished bridge has a card (`card.rs`: none before), its upgrade on it as a mine's:
  UPGRADE: STONE, WALKED AS A STONE ROAD, with what it takes. `Kind::upgradable` takes the
  bridge.
- `Pose::upgrade_cost`: a bridge's `BRIDGE_STONE_A_PX` (1) stone a pixel of its length - and
  40 bricks (`UPGRADE_BRICKS`): the owner's rule of 2026-11-27, "all upgrades require at least
  40 bricks", stands. `Pose::upgrade_work`: `BRIDGE_STONE_WORK_A_PX` (80) a pixel of length
  (a 48 px bridge 3,840; any other upgrade `UPGRADE_WORK`, 2,400). Haulers carry it, builders
  work it in, the bridge open all the while.
- Done (`apply_upgrade`): style `STONE_BRIDGE`, stamped anew. The deck flagstones in courses
  4 px along, their joints staggered (`M_DECK_STONE`, three shades); the rails a parapet of
  blocks (`M_STONE`, `M_MORTAR` every fifth); the end posts stone pillars, the lanterns kept;
  the piers pointed cutwaters. (No arches: seen from above, the cutwaters stand for them.)
- Walked at `PAVED_PACE` (`World::pace_at`). The nav counts the deck as bridge, and the dead
  walk it (`dead::walled`: it is a building material, and they took it for a building).
- Painted: a stone bridge has no strip; the frame's pixels show (no stone texture made).
- A bridge may be placed over another (a chain, or one beside another, as before phase 2):
  `can_place_over` takes the pixels of another bridge's footprint as no building in the way.
  Since phase 2 its posts, lanterns and piers were, and a second bridge over a first was
  refused (`a_site_whose_tree_cannot_be_walked_to_is_built` failed: the full suite's find).
- Tests: `a_bridge_upgraded_to_stone_is_walked_faster` (`tests/sim.rs`),
  `the_dead_walk_a_stone_bridge` (`src/sim/dead.rs`). `bridges` shoots two stone bridges close,
  and the first bridge's card: offered, under way, done. Screenshots: `grand-bridges/`.

### Thinner (2026-12-06, evening)

The owner: "I like the bridges, but make the thinner like 30% thinner". `BRIDGE_HALF_WIDE` 8.5:
17 px across, deck and rails (32% thinner; a deck is a middle row and as many either side, so
17 or 19, and 19 is 24%); the footprint 21 with `BRIDGE_OUT`. The rails, posts, lanterns,
piers, the painted strip and `bridge_across` all go by it.

- A save keeps the half-width its bridges were laid at (the body's `bridge`; none, 0, in one
  from before, whose bridges may be 17 or 25 px). Loaded at another, on the map as saved: a
  bridge with deck or rail pixels past its footprint, out to the widest a bridge has been
  (`BRIDGE_WIDEST` 12.5, and `BRIDGE_OUT`), was laid wider, and every building or bridge pixel
  there is taken up (`C_NONE`); one with none there keeps what stands beside it (another
  building's, beside a bridge from before 2026-12-06). Then every bridge is laid anew (a site
  at its progress) - after all are taken up, since one may cross another. Else the old rails
  and posts would stand in the water beside the deck.
- Tests: `a_dragged_bridge_lands_on_both_banks` checks 17 px; `a_saves_wider_bridge_is_laid_anew_at_its_width`
  (`tests/save.rs`). Screenshots in `grand-bridges/` made again at 17 px.
