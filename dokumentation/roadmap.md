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

Brought forward from milestone 2 at the player's request: woodcutters, hunters, stone and coal
mines, wood and coal as fuel, heated houses.

Not yet: sound, save and load, building costs.

## Milestone 2 — economy

- Iron and crystal mines.
- Blacksmith producing weapons and tools in a set proportion; coal as its fuel.
- Taxes, and a government view with sliders for how they are spent.
- Buildings cost materials, which villagers carry to the site. Stone gets its first use here.
- Paved and wooden roads, laid where traffic is heaviest, funded from taxes.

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

- How much should villagers decide for themselves once there is an economy — do they also found
  workshops and mines, or only what they personally lack?
- Should hunger, cold and crowding also cause unrest, or only death?
- Stone has no use yet. Building costs, walls or paved roads first?
