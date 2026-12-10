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
