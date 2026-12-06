# The owner's backlog

Asks from the owner not yet built, newest last, as he gave them (2026-11-19). Take one, mark it
with your session's id while you work on it, and strike it through (with the PR) when merged.

1. ~~**Town sounds:** research how other games do a town's sound (voices, footsteps, doors) so it
   does not sound bad or repetitive; for now the town's own beds are gone and music carries it.~~
   (2026-11-20: researched - `audio-plan.md`, *Town sounds: research*; its five recommendations
   wait for the owner)
2. ~~**Rain, seen:** the rain's streaks fall too fast; slower, and at the same pace whatever the
   game's speed (stopped while paused).~~ (2026-11-20: they ran on real time already; now 0.6-0.85
   screen heights a second, was 1.4-2.4)
3. ~~**Turning:** buildings turn through 12 set angles to start with.~~ (2026-11-20)
4. ~~**Houses snap to sites too**, not only to standing houses; a snapped building still turns,
   and snaps again after.~~ (2026-11-20: sites already counted; the snapped house was locked to quarter
   turns of the row)
5. ~~**Felled trees:** the tree that falls has a crown as big as the standing trees'.~~ (2026-11-20)
6. ~~**Removing a site** nobody has cleared yet (a yard placed and at once removed) leaves no bare
   footprint behind.~~ (2026-11-20)
7. ~~**Fishing dock:** the pier half as long; it fits a river badly.~~ (2026-11-20)
8. ~~**Loose stones:** bigger (about 8 px across), of varied sizes, grouped in fields rather than
   scattered - as Banished does.~~ (2026-11-20)
9. ~~**A building's card:** what it made yesterday and over the past year.~~ (2026-11-20)
10. ~~**A pig farm**, for meat and hides.~~ (2026-11-20)
11. ~~**Farms:** no horse pen.~~ (2026-11-20)
12. ~~**Animal farms' cards:** the pen's stock - how many animals, and the most it holds.~~ (2026-11-20)
13. ~~**Top bar:** the "no work" icon a hammer (like the forester's wood), named "Available workers".~~ (2026-11-20)
14. ~~**Clay pit:** square, with two work buildings at its side.~~ (2026-11-20)
15. ~~**Notifications:** in the middle of the top of the screen, as wide as a top-bar plaque and
    three times as tall, each dismissable; to start with "The dead have come" and "A trader has
    come".~~ (2026-11-20)
16. ~~**Traders:** clicking the trade circle, or any trader's tent, opens the trade window -
    without picking the trader out.~~ (2026-11-20)
17. ~~**The trade window:** two columns, sell and buy; each good with `-` and `+` buttons as the
    garrison's hire size has, and a field to type the amount in.~~ (2026-11-20)
18. ~~**Animal pens** cannot be placed over buildings: placing a farm, its pen may today land on a
    standing house.~~ (2026-11-20)
19. ~~**Water and wells:** water no longer a good, and nobody works at a well - a strange building,
    little used.~~ (2026-11-20)
20. ~~**The menus** as the owner's mock-up (2026-11-19): top bar of goods plaques, play/speed/date
    and settings top right, the build menu as wide tabs at the bottom (Homes, Food, Industry,
    Storage, Town, Arms, Military), small square buttons (map, statistics, world, help) at the
    left, a framed minimap bottom right.~~ (2026-11-20: the planks drawn in code - smooth dark wood, rivets, gold when chosen; tabs
    with PixelLab pictures above their names; left buttons; minimap; gear)
21. ~~**Hay:** too little, even with several farms - find why and fix.~~ (this PR)
22. ~~**Foresters fell in their own area**, not 500 px off in another's: today nearly all fell
    round one of the first foresters.~~ (this PR)
23. ~~**Contentment's icon** a heart.~~ (2026-11-20)
24. ~~**Horse carts first:** a logistics hub's haulers use its horse carts before its hand carts
    (today none does, with many haulers) - a horse cart carries the most.~~ (2026-11-20: they did
    already, with a horse fed that day; the horses went unfed for want of hay - the hay cutter, and
    feeding once hay comes, PRs #170 and #172; `chain_hay_and_horses_to_horse_carts`)
25. ~~**Production cards, as Whisker Wood's** (the owner's screenshot of its sawmill, 2026-11-19):
    what goes in and what comes out (`Logs 1 > 233.0 s > Planks 5`), how far along the work is,
    with a round progress ring - made once as a reusable component, with a border - the workers
    with + and - and their count (3/3), tabs Production / Logistics / Statistics.~~ (2026-11-20: the recipe band and the ring; workers
    +/- and the three tabs - this PR, `Command::Staff`)
26. ~~**Store cards, as Whisker Wood's warehouse:** by default only what is there - a capacity bar
    (306/377), then the goods as icons with counts, in groups (raw food, raw material, ores,
    refined, supplies); the limits and logistics on a tab of their own.~~ (2026-11-20: tabs, capacity bar,
    only what it holds; goods grouped by kind - this PR)
27. ~~**Day and night the same length all year** - in summer the sun is up at 3 while everyone
    sleeps, which is confusing.~~ (this PR)
28. ~~**Hay, a chain of its own:** a hay cutter's workplace (asked 2026-11-19, "this is key chain").
29. ~~**The weaponsmith:** never barrels on its card - only weapons; and weapons always made
    while the town has none, whenever the iron is there.~~ (this PR)
30. ~~**Smoke** only from a workshop at work.~~ (this PR)
31. ~~**Soldiers ford rivers** as the dead can (asked 2026-12-05: "lets make rivers fordable for soldiers
    like the enmy can" - "but lakes is not fordable, or passable").~~ (2026-12-05: soldiers wade a
    river at the dead's pace, a company on guard keeps its own bank, lakes stop everyone; this PR)
32. ~~**Roads on stone darker**, so they show (asked 2026-12-05: "MNake rods on stone visible by making it
    darker").~~ (2026-12-05: worn rock up to 35% darker at a packed road, in both looks; this PR)
33. ~~**Smoke's tail** looks like a shadow (2026-12-06: "Smoke has some artifacts in the end of it , it
    goes into shadow like looking"; "i see it on selected buildings as well, that the green overlay
    disapears where there is smoke").~~ (2026-12-06: painted, the light under smoke kept, see-through
    blends stacked; this PR)
34. ~~**Tab to the next number field** (2026-12-06: "when tabbing in the stats menu i want the next menu
    item to be selected. i mean next number input benth it. lets make this for all inputs in the game like
    yards, barns, producing buildings").~~ (2026-12-06: Tab sets the figure and types the one below,
    Shift and Tab the one above, round; the statistics, stores' targets, workshops' orders, the debug
    tools' wave; this PR)
35. ~~**Smoke's tail still like a shadow** (2026-12-06: "the smoke still have some artifact of shadow like
    properties before disaperaing").~~ (2026-12-06: the tail fades to a pale grey, 206 not 140, a haze
    over the ground in both looks; this PR)
36. ~~**Faster far zooms: the fog of war on the graphics card** (2026-12-06: "reserch how we can do the render
    better, how can we render the world faster" - "do toyr recomendations and continue"). Phase 1 of the
    render research's option 1; clouds and light after.~~ (2026-12-06: the fog drawn by the window's
    shader, `--cpu-fog` to compare; 1.5 to 2.5 ms off the processor far out on 4 cores; clouds and
    light not drop-ins, `performance-plan.md`; #352)
37. ~~**Checkbox border as the buttons'** (2026-12-06: "the white in the checkboxes feals wrong can you
    change the border to have the smae border color as the buttons"; chose bronze, gold on hover).~~
    (2026-12-06: the buttons' bronze rim, warm gold when pointed at; #356)
38. ~~**A shadow with nothing to cast it**, painted, by night and day (2026-12-05: "se this shadoe at
    the center of the picture"; 2026-12-06: "still some shadow artifact on the running game").~~
    (2026-12-06: a puff of smoke in its last moment, blended at no alpha, lit the painting under it
    by its grey; such a blend now changes nothing; this PR)
39. **The painted world at 4K** (2026-12-06: "this is the frame rate on a high zoom right now" - 7 a
    second at 1x on 3840 x 2070 - "continue with the improvments you can think of"). The land's
    textures worked out faster and kept while the view stands still, STATS' PAINTING row (this PR);
    next, by what PAINTING shows on the owner's PC: the land's shares and the light worked out by the
    graphics card. **The plan** (2026-12-06: "i want the high resolution perfect pixel look for
    everything ... induvidual crops, same for trees ... "LOD" levels", "go all out"):
    `painted-far-plan.md` - ~~A, nothing worked out beyond the map's edge~~ (#373); B, the standing
    world kept on the graphics card in pieces - ~~the trees~~ (2026-12-06: 28 to 140 ms of a frame
    to 2; the woods from afar now the same trees, the shadows cast by the card), the ground next;
    C, the light by the card; D, what moves; E, fields as single plants.
40. **Painted fields plant by plant** (2026-12-06: "The farms are strange, they look like I-frame that
    the farm fields are not part of this world. can we go back to handle more like individual plants or
    how does the houses do it" - "none straight lines close to straight but it it is manual work not
    industry" - "same goes for hoses farms": the kitchen gardens). ~~Step 1: each crop's plants drawn one
    by one in rows along the farm that wander, the kitchen gardens' rows wandering too (painted look
    only, plants cut from today's field pictures).~~ (2026-12-06: near, plants on tilled earth, stubble
    strewn on reaped land; from 4 world pixels to a frame pixel out the tiled pictures blurred to their
    colour, my own choice; `painted-plan.md`, `painted/field_plants*.png`; #368) ~~Step 2: the
    straight borders between two farms' land and between a farm's two crops bent (the game's rules,
    both looks).~~ (2026-12-06: the line wanders up to 9 px either way over 40 px or so, my own
    figures; `farm-borders/README.md`)
41. **A faint band beyond the map's edge** (seen 2026-12-06 while measuring, not asked): the fog of
    war is taken from the nearest square of the map, so where the map's edge is explored the dark
    beyond it shows unfogged, a slightly lighter band out to the screen's edge from far out. Make
    all of it beyond the edge as dark as the unexplored.

The owner's choices for the interface (2026-11-20): the mock-up's screens (top bar, time
controls, build tabs, left buttons, minimap) in one go; the left buttons open the town screen,
production statistics, the war panel and help; the cards as Whisker Wood's (25, 26) on the same
parts.

Built:
- ~~Sound: the town's day and night beds, the tavern's and gate's sounds gone; rain over the
  music; four new soft, melodic day tunes; music louder; 30% more wood at a game's start~~ (#168).
- ~~Tents of the homeless named "HOMELESS TENT"; a site's tree outline gone once its trees are; a forester takes 4 (was 2); a fire pit without wood smoulders red, not grey-blue~~ (#169).
- ~~Foresters chop only their own felled trees; 4x more hay a mown pixel, 2x a day; a hub's horses fed once hay arrives~~ (this PR).
- Prioritising a site under construction: already there (#96) - pin a site's card and click the
  star at its top right.
