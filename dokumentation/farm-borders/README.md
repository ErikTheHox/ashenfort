# The lines between farms' land (2026-12-06)

The owner, on the painted fields: "none straight lines close to straight but it it is manual work
not industry". Step 1 drew the fields plant by plant (`../painted/README.md`); this is step 2, a
rule of the game and so the same in both looks: the line between two farms' land, and the line
where a wheat farm's potatoes meet its wheat, wander.

Three farms 40 px apart on open grass at the end of the sowing (`--headless --scenario farms`,
`farms_sown.png`, the middle of it): wheat with its potatoes behind the barn, potatoes, hemp.

| Before | After |
|---|---|
| ![](sown_before.png) | ![](sown_after.png) |

- Before, the land was split by the straight line halfway between two barns, and the pixels as
  near one barn as the other were nobody's: the two unsown lines down the fields. The wheat
  farm's two crops met on a straight line through its barn.
- After, every line wanders about 9 px to either side (9 along each axis) over a stretch of 40 px or so
  (`config::BORDER_BEND`, `BORDER_WAVE`; `land::bent`). The unsown lines are gone. (The line
  between the first farm's potatoes and the second farm's does not show: the same crop on both
  sides.)

Both looks, the same ground (left the pixel art, right painted, F3): three farms 44 px apart,
potatoes, hemp and wheat, half grown. The painted plants keep to the same lines, each farm's rows
its own. (A test scene, not a played one: the farms set down south of a town of twenty houses
on map seed 3, and their fields laid at one stage by a local rig - over the game's own rule,
`land::owns`. The dark round them is the fog of war.)

![](painted.png)

The figures are dev-1a's own choice, not the owner's: a larger bend shows more but must stay under
a quarter of the wave or so, or a farm could get an island in its neighbour's land
(`architecture.md`). Fields sown before the change keep their crops; where the line has moved, the
farm whose land it is now reaps what stands there.
