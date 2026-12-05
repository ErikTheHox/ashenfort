# The people drawn finer (research, 2026-12-05)

The owner, 2026-12-05: "lets look into npcs, how can we do this! reserch what you think is the
best option to handle these we ofcourse what better fidality". Till now (painted-plan.md, the
owner's answer of the same day) villagers, soldiers, animals, the dead and carts stay pixel art
drawn over the painted world.

**Status: being researched.** To find out, before any choice:

1. How the figures are drawn now (`src/render/figure.rs`): their size, frames, poses, and what
   they show (jobs, loads, arms, armour, the dead's kinds, animals, carts).
2. How the painted world is drawn - its resolution against the world's pixels at each zoom -
   and what drawing many figures costs.
3. The ways it could be done, weighed: painted sprite sheets (PixelLab, as the buildings),
   figures rendered from 3D models, painted parts animated in code (cut-out), and the pixel
   figures refined. What each costs in generations, work and frame time, and how it fits the
   painting.
4. A recommendation, with what the owner has to decide.
