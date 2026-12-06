# Smoke's tail in the painted world (2026-12-06)

`before-after.png`: the painted look (F3) west of the town hall, 1,500 frames into a ready-made
town, magnified. Left before: under thin smoke the painting took the light of the open pixel to
its left on each row, so the fading puffs left horizontal streaks of shadow. Right after: the
light under the smoke is kept (`Frame::under`), and the smoke lies over the painting as drawn.

`pale.png` (later the same day; the owner: "the smoke still have some artifact of shadow like
properties before disaperaing"): a fire pit's smoke drifting over grass by day, 4 screen pixels
to a world pixel, the painted look above and the pixel look below, before on the left and after
on the right. The tail faded to grey 140, darker than the painted grass and about as dark as the
pixel look's, so thin smoke greyed the grass as a shadow would. It now fades to 206
(`SMOKE_PALE`), and its tail lies over the ground as a haze.
