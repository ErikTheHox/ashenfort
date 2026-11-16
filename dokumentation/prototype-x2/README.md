# Prototype: twice the scale, homes and villagers

Screenshots from branch `scale-x2` (2026-11-16), taken with the headless scenarios
(`--scenario gallery`, `--scenario look`). "Before" is `main` at `39073bf`.
What changed and why is in [roadmap.md](../roadmap.md) (*Size of things*).

Only the homes and the grown villagers are at the new scale. The town hall, the other buildings, trees,
animals and roads are still at the old one, which is why the houses now dwarf the town hall.

## Every pose of a grown villager

A row for each facing: south, east, north, west. The columns, left to right:

- standing
- walking, two frames
- carrying a load
- axe chop, four frames: wind-up, overhead, strike, hold
- hammer, two frames
- sword slash, five frames: right side to left side

![Every pose, close up](poses.png)

## The homes, with the villagers to scale

A house facing south and one turned, then a town house.

![Homes and poses](homes_and_poses.png)

## All buildings at game scale

| Before | After |
|---|---|
| ![](gallery_before.png) | ![](gallery_after.png) |

## The village, spring noon and night

| Before | After |
|---|---|
| ![](village_noon_before.png) | ![](village_noon_after.png) |
| ![](village_night_before.png) | ![](village_night_after.png) |

## What to look at

- **Villager size (4×3):**
  - The sword slash reads clearly.
  - The axe chop reads, mostly in the strike frame.
  - The two walking frames are mirror images: one hand forward and the other back, then the other way round.
- **Job colour:** seen from above, the head covers the middle of the shoulders. A villager's job colour now shows on 2 of the figure's 8 pixels, against 2 of 4 on the old 2×2 villager.
- **Houses (21×21):** hip lines, darker roof courses, a 3×3 chimney, the porch in front, and the woodbox and kitchen garden behind.
- **Not done yet:**
  - window glow at night
  - the other buildings, trees, animals, roads and the map generator at the new scale
