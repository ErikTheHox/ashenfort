# Final Defense — documentation

A straight top-down, extremely pixelated, gritty end-of-the-world city builder. The last
community against the demon horde. Written in Rust.

**Status:** milestone 1, *the living village*. No combat, no deep economy yet.

The player is a god, not a ruler: you mark where buildings should stand, the villagers build
them — and build for themselves when they lack a roof, food or a fire.

## Contents

| File | What it covers |
|---|---|
| [running.md](running.md) | Building, running, controls, headless scenarios, tests |
| [architecture.md](architecture.md) | How the world, simulation, navigation and renderer work |
| [roadmap.md](roadmap.md) | Decisions taken and what comes after milestone 1 |

## Source layout

```
src/main.rs            argument parsing: window or --headless
src/app.rs             the window (the only code that uses macroquad)
src/ui.rs              camera, build tools, HUD
src/headless.rs        scripted scenarios that write PNG screenshots
src/config.rs          every tunable number
src/world.rs           pixel layers and map generation
src/time.rs            calendar
src/rng.rs             deterministic random numbers and noise
src/sim/mod.rs         game state, tick, placing and removing buildings
src/sim/building.rs    building kinds, footprints, staged construction
src/sim/npc.rs         villagers: daily routine, walking, building
src/sim/farm.rs        fields: sowing and harvest sweeps
src/sim/nav.rs         cost grid, flow fields, path smoothing
src/sim/settle.rs      what villagers found on their own
src/render/            compositor, palettes, light, smoke, font
tests/sim.rs           five integration tests
```
