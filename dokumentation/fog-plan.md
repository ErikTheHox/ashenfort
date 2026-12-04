# The fog of war

Built 2026-12-04. The owner: "Lets create fog of war in the game, reserch how we can handle it how far
will npc see, what about towers. how can we represent the main army over the fog of war, the main troup
should still be marked somehow, raiding parties does not need to be marked"; "also make it toggleable in
the debug menu".

## The rules

- **Land:** all of it is seen from the start. Where none of the town's own are near it is grey and dim.
  Till the town hall is marked out it is clear, to find it a place.
- **The dead** are seen only where somebody sees them, and only those are counted (the top bar, the war
  panel and its button, the necromancers), marked on the war map, or clicked to attack.
- **How far:** villagers and buildings 160 px, soldiers 240, towers and the town hall 450 (`SIGHT`).
  Not from a moat, stakes, a powder mine, a bridge or a stack of goods: nobody is there. By night as by day.
- **The main army:** a skull on a red plate where the middle of each of its bodies is, on the minimap, and
  on the map while that middle is in the fog. Not how many.
- **Raiding parties:** no mark.
- **Lairs:** hidden till seen, then known for good. Building on one not yet seen is refused all the same,
  which gives it away.
- **Off and on:** FOG OF WAR in the debug tools (`F8`, COMMANDS).

## Why these figures

The dead walk 10 px a second at speed 1. So a house has 16 seconds' warning, and a tower 45.

| What sees | Must see at least | Because |
|---|---|---|
| A villager | 64 | flees from the dead that near |
| A soldier | 100 | wakes a lair that near |
| A tower | 324 | the cannon's reach |
| A tower, of an army | 354 | where the main army gathers before it storms |

## Other games

Most real-time strategy games have three states: never seen, seen before, in sight now. Enemies show
only in the last ([StarCraft II](https://liquipedia.net/starcraft2/Fog_of_war)). Age of Darkness marks
its Death Night wave with a red skull on the minimap
([patch notes](https://steamdb.info/patchnotes/11962268)), and has a watchtower that tells which side it
comes from ([patch notes](https://steamdb.info/patchnotes/8857379)). How far things see in They Are
Billions was not found.

## How it works

`src/sim/sight.rs` keeps it, `src/render/fog.rs` dims the land. Nothing in the game goes by it, so it is
kept by whoever draws the game (`Game::look_out`, from `Session::frame`): a game nobody draws, as most
tests and headless runs are, has no fog. Only a lair's being known is saved.

Cost: 0.8 ms to work out with 10,400 villagers on the largest map (a trial of the same method), every 10
ticks; drawing it about half a millisecond a frame at 1920 x 1080 on four cores.
