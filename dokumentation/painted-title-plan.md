# The title's town, painted (plan, 2026-12-10)

The owner, 2026-12-10: "rebuild the homescreen with the new graphic".

**Until now** the title screen's town (`scene::Scene`, behind the menu) is drawn by the frame
alone: `app.rs` runs the painted world (`Painted::draw`, `Painted::people`) only in a game.

**Now** (the owner's answers, each the recommended one):

- **As the setting says.** With the painted world on (F3, the settings' PAINTED WORLD) and its
  pictures ready, the title's town is painted - ground, woods, buildings, people - by the same
  path as a game's; with it off, the frame's pixels as before.
- **The same view.** The title keeps its framing: 960 x 540 world pixels of the town at dusk.
- No fog: the scene's game has no sight squares, so all of it shows.

## Done (2026-12-10)

- `app.rs`, the title: the scene's renderer gets `painted` (the setting, the pictures ready),
  `gpu_fog` and `kept` as a game's does, before `Scene::draw`.
- `app.rs`, after the frame: `world` is the game's or the title scene's game, view, renderer
  and magnification; the fog's squares, `Painted::draw`, the frame over it and
  `Painted::people` take it from there, so the title goes the game's way. The smooth marks
  (sites, a building in hand) stay a game's.
- Safe going on to a game: the kept tiles' stamps are counted over every `Kept`, the woods'
  pieces made again for another seed or size.
- Checked in the window (`xvfb-run`, `--painted`): dry and in rain, and with the painting off
  as before - [painted-title/](painted-title/README.md). The browser build compiles.
