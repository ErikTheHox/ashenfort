# The fog of war

Built 2026-12-04. The owner: "Lets create fog of war in the game, reserch how we can handle it how far
will npc see, what about towers. how can we represent the main army over the fog of war, the main troup
should still be marked somehow, raiding parties does not need to be marked"; "also make it toggleable in
the debug menu".

## The rules

- **Land:** black till one of the town's own has seen it (the owner, 2026-12-04: "exploration will be
  needed"; all of it seen from the start till then), on the map and the minimap. Once seen it stays known:
  grey and dim where none of them are near. Newcomers and guests on the roads explore nothing,
  and since 2026-12-06 see nothing either: no light round them on the way in, so in the dark they are
  dark too (the owner: "imigrants will not have reveal anti shadow untill they reached town"). At the
  town hall's door they are of the village and see as the rest.
- **Building:** only on explored land, for you and the villagers (NOT EXPLORED YET); the villagers open
  mines only on ore that has been found.
- **Saves from before** know the whole map.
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

From search results, the pages themselves not read: most real-time strategy games have three states -
never seen, seen before, in sight now - and show enemies only in the last. Age of Darkness marks its big
wave with a red skull on the minimap, and has a watchtower that tells which side it comes from. How far
things see in They Are Billions was not found.

## How it works

`src/sim/sight.rs` keeps it, `src/render/fog.rs` dims the land. Nothing in the game goes by it, so it is
kept by whoever draws the game (`Game::look_out`, from `Session::frame`): a game nobody draws, as most
tests and headless runs are, has no fog. A lair's being known is saved.

What has been explored the game does go by, so it is worked out in the tick (`Game::explore`, every
EXPLORE_TICKS) and saved (`Game::explored`; `Game::known` asks it). `Game::found_town`, a new game's start,
begins it; empty, all is known: older saves, most tests and headless runs.

Cost: 0.7 ms to work out with 10,400 villagers on the largest map (the `bench` town), every 10 ticks; drawing it about half a millisecond a frame at 1920 x 1080 on four cores.
