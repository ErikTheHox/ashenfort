# The painted people (prototype)

The villagers and the plain skeletons drawn from painted parts at the nearest view, with the
painting on (2026-12-05, the owner's choice: `../npc-fidelity-plan.md`, *The prototype*).
Magnified (8 screen pixels to a world pixel), from the window under Xvfb.

- `parts.png` - the nine parts: above, each plan as `tools/people_plans.py` draws it; below,
  as PixelLab's edit by text painted it (`tools/paint_parts.py`). A villager's body, head, hand,
  axe and log bundle; a skeleton's shoulders, skull, hand and rusted blade.
- `woodcutters.png` - woodcutters at a tree, three times enlarged: left, the frame's pixel
  figures; right, the painted ones, each turned to the trunk with the axe in the right hand.
  (Two runs of the test town: the camera went to the first woodcutter at a tree, not the same
  one each time.)
- `skeletons.png` - six skeletons by the town hall, twice enlarged: above, the pixel figures;
  below, the painted ones, each turned to where it walks.
- `town_hall.png` - the whole window round the town hall, as `skeletons.png` was taken: the six
  painted skeletons left of the hall's door, among the frame's pixel art.

Made with the selftest on a test town (`--selftest FILE --town 40 --painted`) and a patch,
not kept, that put the camera on a woodcutter or set six skeletons by the hall.
