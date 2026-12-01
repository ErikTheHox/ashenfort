# Roadmap

## Decisions

| Topic | Decision |
|---|---|
| Stack | Rust, macroquad as a thin window shell, everything else drawn and simulated on the CPU |
| Scale | 4096×4096 pixel map, 10,000+ villagers |
| Size of things | Everything at twice the old scale, so villagers can show what they do (an axe or sword swing needs a 4-pixel tool on a 4-pixel body). Started 2026-11-16 with the homes (a house 21×21, a town house 45×25, their rows and streets) and grown villagers (4×3, facing, walking, swinging tools); then the town hall (57×41), farm (barn 29×17, silo 15 across), warehouse (37×21) and tavern (65 wide); then the workshops (mill, bakery, smithy, brewery) and the three mines; then the woodcutter, forager, market, dock, stable, fire pit, well and guard post, with door lights, boats and market stalls to match. Each has textured roofs or stonework, windows lit at night where people live or drink, and things in the yard. Then the roads: a two-by-two footstep, walkers straying up to three pixels and walking twice as fast (1.4 px a tick), wear blurred over four cells, old roads and old bridges twice as wide, and the bridge 17 wide. The trees, animals and the map generator are still at the old scale; the map itself stays 16384 across, so it plays like a map half that size |
| Player role | A god, not a ruler: marks sites; villagers build, and provide for themselves |
| Buildings | Any position, any angle, drawn in code |
| Day and night | Dark nights with firelight |
| Army | Indirect only: no unit selection |
| End game | Endless escalation; the score is years survived |

## Milestone 1 — the living village (done)

Map, town hall, houses, farms, fire pits, villagers with a daily routine, immigrants, roads worn
in by foot traffic, crops that grow in stages, food, four seasons with consequences, day and
night, smoke, construction by villagers, self-founded buildings, births and old age.

Brought forward at the player's request: woodcutters, foragers, stone, coal and iron mines with
storage slots, warehouses and store capacity, wood as building material and fuel, heated houses,
four crops chosen by the farms themselves, bees and honey, porches, playing children, one
world light with shadows.

Also brought forward: taverns and travellers, a market with coin, mill and bakery, a river with
fords and fishing docks, a night watch with lamps, heating by season with coal worth two logs,
speed ×8, neighbourhood fire pits and evening strolls (for cross streets), old roads to the
map's edges, farms and lodges founded outside the town.

Then water: wells and thirst, fields richer near water, watermills, a river that runs edge to
edge with forks and pools and no fords, wooden bridges (chainable), a build menu by category,
houses founded in rows along streets, lumpy pens whose fences block paths, a larger tavern,
longer build times for the trades' buildings; fishing as a main food source; fences where
fields meet roads; 90% daylight in summer and 40% in winter; four permanent old roads (six until 2026-11-16) with old
bridges; two crops on a wheat farm; lamps at every door; buildings 2.5 times as costly in
wood; travellers as the main source of new villagers; a closer zoom; mines with a headframe.

Then: a map four times the area (16384 px across) with a further zoom-out step, winter yarn
spinning on farms, pixel-art goods icons and building-shape menu tiles, simulated wind turning
windmills (and setting their speed) and carrying smoke, rows of five houses with cross
streets, lamp light trailing behind the watch, a larger tavern, forest farms that start with
animals, lighter snow on roofs, longer piers, smaller quarries.

Then: barley and a brewery (ale drunk at the tavern first, cheering the work), fish stocks
in the water that docks empty and that grow back, fishing boats, houses that keep and fetch
their own fuel, the homeless sheltering in the hall or tavern on winter nights, town houses of
stone for two households from 100 people, horse farms whose horses power the mines, guards
paid in coin on day and night shifts with guard posts on the roads in.

Asked for and still to design: house levels that need space and resources to upgrade; stone
circles and solstice festivals that boost those who take part for eight days; taxes from 100
people, split between building, roads and bridges, and the military.

Not yet: sound, save and load.

## Milestone 2 — economy

- Blacksmith turning iron and coal into weapons and tools, in a set proportion.
- Ropewalk or weaver (hemp): the first use for it. Hops for the brewery. *(The tanner for
  hides is done, 2026-11-18: hunter's lodges bring in meat and hides, the tannery tans them
  into leather, and the leatherworker makes its armour from that.)*
- Alcohol as a morale good for soldiers and traders; it lowers what trades cost by about 5%.
- Traders: arrive at the end of spring, leave once about 80% of their stock is sold, or at the
  end of summer at the latest. Barter or coin is still to be decided.
- Stone as a building material; paved and wooden roads laid where traffic is heaviest.
- Taxes, and a government view with sliders for how they are spent.
- Crystal mines.
- Weapons from the smithy (it makes tools now), in a set proportion to tools.
- A weaver turning yarn (spun by farmers in winter) into cloth; wool from sheep as a second
  source of yarn.
- Every store with its own stock, and carters moving goods between them.
- Houses in at least four layouts, and higher levels of house; level-one houses get a kitchen
  garden (tomatoes, cucumbers, hemp), town houses do not.
- A pagan religion: stone circles and holy places in nature, not churches.
- Wooden roads laid by the town on its key streets when there is wood to spare.
- Water for livestock and for brewing; demons that cannot cross deep water, making bridges the
  choke points.
- A town settings screen (what the town spends wood on, job priorities).

## Milestone 3 — the threat

- Demons in the trees hunting immigrants on their way in.
- Walls and gates drawn at any angle.
- Raids.

## Milestone 4 — late game

- Magic fuelled by crystals. *(Planned 2026-12-01: [magic-plan.md](magic-plan.md).)*
- Immigration drying up.
- An endlessly growing horde; score in years survived.
- Save and load, sound.

## Open questions

- Stone, iron, hemp and hops pile up with no use yet. Which consumer first: blacksmith, brewery,
  stone buildings or roads?
- Should hunger, cold and crowding also cause unrest, or only death?

Decided 2026-11-15: jobs are steered by a ranked list of trades; every store gets its own stock
and carters move goods between them; houses move up a level by themselves; traders deal in coin.

Decided 2026-11-16, in this order:
1. Rows of six houses. Docks fish within 200 px of the pier tip. Foragers gather more. A new
   village marks out a start beside the hall, and at most a quarter of it fells trees. *(done)*
2. Farms side by side share the land. Each farm sows the ground nearest its own barn, reaching
   further out with neighbours. Farmers clear forest in the off-season, and spare hands are released.
   *(done)*
3. Loose stone lies on the ground, a one-time resource. A storage yard holds wood, stone, coal
   and iron, with one founded beside remote woodcutters and mines. *(done)*
4. Every store holds its own stock. Goods go to the nearest store with room, people eat where
   there is food, and carriers even out the stores. *(done)*
5. Hay, mowed from meadow and given as straw by wheat, feeds horses (hay only, since 2026-11-18).
   Mines work two horses on a fenced capstan, with a feeding pen. The horse farm has a pen. *(done)*
6. A carpenter makes barrels, carts and horse carts from wood. Barrels go to the brewery, add
   storage, and keep fish and meat from spoiling. *(done)*
7. a. Stores pull, empty or keep each good - worked out from what stands around them, and set by
      the player on a store's panel. That gives the haulers their loads: toward those who use the
      goods, and into workshops. Idle crews carry their own goods out first. *(done)*
   b. Haulers carry with carts. A logistics center has dedicated haulers and horse carts at a
      hitching rail; each horse cart in use needs a fed horse. *(done)*

## Life in the village (decided 2026-11-16)

For the villagers with free hands, and for how the village reads at a glance. It comes before 7b.
Bubbles are small (7 x 7) and hidden when zoomed out; breaks and talks cost real working time
(breaks about a twentieth of the day, and never while food or wood is short).

1. Bubbles, talk and rhythm: icon bubbles over heads, villagers who meet stop to talk, each keeps
   their own hours, and a pause before the turn when standing about. *(done)*
2. Places to be: named spots on buildings that villagers claim and face - tavern tables and
   lanterns, benches round fire pits (which grow a little) and outside workplaces for breaks;
   lamps lit only while someone is home or at work. *(done)*
3. Watching and moments: idle villagers and children watch work and building; children chase
   through anything walkable and keep to the porch after dark; a finished building gets a small
   crowd, a burst of hearts and a flag, and its first resident moves in with a bundle. *(done)*
4. The market is stocked by the haulers' pull, and people fetch food and water there while a stall
   is minded; people walking at night keep together. *(done)*

## The living world (decided 2026-11-17)

For how alive and how gritty the village looks. Everything here is for the eye except the
children's chores, graves (walked round) and carts keeping to their ruts.

1. Carts: solid at any angle, following the road round bends, bigger (hand cart 6×5 with shafts,
   horse 9 long, wagon 7×9), the load showing; carts standing at the stores. *(done)*
2. Wheel ruts in a sparse layer, carts straying less so they share ruts; old roads rutted for
   good. *(done)*
3. Weather: showers, wet ground and puddles, thunderstorms with lightning, cloud shadows, dust
   behind carts. *(done)*
4. Children's games (ring, tag, follow the leader, ball, kites, snowballs and snowmen,
   puddles) and chores (kindling, gleaning, water) that bring in a little. *(done)*
5. Clutter and animals: marks on the ground by trade, woodpiles by fuel, hens, dogs, cats,
   crows. *(done)*
6. Dark grit: graves for every death, bones and blood after raids, burned shells, the stocks, a
   gibbet by the watchtowers, the homeless in rags, drunks weaving home. *(done)*

7. Graveyard as a building (decided 2026-11-17): a standing stone by a gate and a round fenced
   ground behind it, like the horse farm's pen; placed by the player or founded by the
   villagers well out of the town when the dead wait; a gravedigger who fetches the dead from
   where they lie and buries them; haulers with carts cart the dead to its gate. Graves are
   gone after two years, their plots free again (decided 2026-11-17). *(done)*

8. Fire (decided 2026-11-17): lightning strikes about once a year near the village, setting a
   building alight or starting a forest fire that burns a small patch and dies; villagers near
   any burning building, the dead's fires included, form a bucket line from the nearest water;
   a building saved stays charred and works on. The town hall is marked with a well against
   its wall. *(done)*

9. The valley (decided 2026-11-17): on full-size maps the start lies in a valley - a mountain
   range round three sides (a new ground nobody crosses, shaded rock with snowy crests), the
   sea along the fourth, three ways in (two passes and a gap by the shore) that the old roads
   come through; the river runs from the range to the sea; larger lakes outside. The dead come
   in through one way in, and their route shows while a wall is in hand. *(done; dropped
   2026-11-18, see 10)*
10. An open, varied world (decided 2026-11-18): no valley; mountain ranges anywhere, with
   saddles, clear of the start and the old roads; a fjord coast from the south or west on some
   maps; thinner streams, wadeable at their thin tops; marsh only where it can drain into water;
   four map types (Fjord coast, Highlands, Lake land, River plains). *(done:
   [world-generation-plan.md](world-generation-plan.md))*
11. The town plan (decided 2026-11-18): soft targets per group of goods, growing with the town
   and never under a floor; workers let go where none are wanted, so more are free for the army;
   linked sliders with a forecast and ready-made plans in the town hall; war raising what arms
   take and more workplaces founded where short; the nearer worker takes over. *(done:
   [town-plan-plan.md](town-plan-plan.md))*

Not done: mourners at the graves and funerals; empty houses falling
into ruin; stumps where trees were felled; ruins and a stone circle in the wild.

Places villagers could use next, on the same seats-and-facing mechanism (`Kind::seats`): a well
to draw water at and talk by; a notice board at the town hall to read; market stalls to browse;
a hitching rail at the logistics center (7b); a porch seat at each house; a pier end to sit on;
graves to visit.
