# Roadmap

## Decisions

| Topic | Decision |
|---|---|
| Stack | Rust, macroquad as a thin window shell, everything else drawn and simulated on the CPU |
| Scale | 4096×4096 pixel map, 10,000+ villagers |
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

Not yet: sound, save and load.

## Milestone 2 — economy

- Blacksmith turning iron and coal into weapons and tools, in a set proportion.
- Brewery (hops), ropewalk or weaver (hemp), tanner (hides): the first uses for those goods.
- Alcohol as a morale good for soldiers and traders; it lowers what trades cost by about 5%.
- Traders: arrive at the end of spring, leave once about 80% of their stock is sold, or at the
  end of summer at the latest. Barter or coin is still to be decided.
- Stone as a building material; paved and wooden roads laid where traffic is heaviest.
- Taxes, and a government view with sliders for how they are spent.
- Crystal mines.
- Tool workshop: iron and wood into tools that make farmers, woodcutters and miners faster -
  work for idle hands now, and the start of war production later.
- Job priorities: the player ranks the trades, and people are assigned in that order.
- Moving resources between stores (asked for; what exactly is to be decided).
- Houses in at least four layouts, and higher levels of house; level-one houses get a kitchen
  garden (tomatoes, cucumbers, hemp), town houses do not.
- A pagan religion: stone circles and holy places in nature, not churches.
- Bridges over the river.
- Wooden roads laid by the town on its key streets when there is wood to spare.
- Fences between roads and farmland.
- A town settings screen (what the town spends wood on, job priorities).

## Milestone 3 — the threat

- Demons in the trees hunting immigrants on their way in.
- Guard posts that produce soldiers according to budget, equipped by the blacksmith.
- Walls and gates drawn at any angle.
- Raids.

## Milestone 4 — late game

- Magic fuelled by crystals.
- Immigration drying up.
- An endlessly growing horde; score in years survived.
- Save and load, sound.

## Open questions

- Stone, iron, hemp and hops pile up with no use yet. Which consumer first: blacksmith, brewery,
  stone buildings or roads?
- Should hunger, cold and crowding also cause unrest, or only death?
- Should villagers found mines and workshops on their own too?
- Traders: barter or coin? (Travellers already pay coin at the market.)
- What should "moving resources" cover: stores with their own stock and carters between them?
