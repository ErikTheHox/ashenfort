# The owner's backlog

Asks from the owner not yet built, newest last, as he gave them (2026-11-19). Take one, mark it
with your session's id while you work on it, and strike it through (with the PR) when merged.

1. **Town sounds:** research how other games do a town's sound (voices, footsteps, doors) so it
   does not sound bad or repetitive; for now the town's own beds are gone and music carries it.
2. **Rain, seen:** the rain's streaks fall too fast; slower, and at the same pace whatever the
   game's speed (stopped while paused).
3. **Turning:** buildings turn through 12 set angles to start with.
4. **Houses snap to sites too**, not only to standing houses; a snapped building still turns,
   and snaps again after.
5. **Felled trees:** the tree that falls has a crown as big as the standing trees'.
6. **Removing a site** nobody has cleared yet (a yard placed and at once removed) leaves no bare
   footprint behind.
7. **Fishing dock:** the pier half as long; it fits a river badly.
8. **Loose stones:** bigger (about 8 px across), of varied sizes, grouped in fields rather than
   scattered - as Banished does.
9. **A building's card:** what it made yesterday and over the past year.
10. **A pig farm**, for meat and hides.
11. **Farms:** no horse pen.
12. **Animal farms' cards:** the pen's stock - how many animals, and the most it holds.
13. **Top bar:** the "no work" icon a hammer (like the forester's wood), named "Available workers".
14. **Clay pit:** square, with two work buildings at its side.
15. **Notifications:** in the middle of the top of the screen, as wide as a top-bar plaque and
    three times as tall, each dismissable; to start with "The dead have come" and "A trader has
    come".
16. **Traders:** clicking the trade circle, or any trader's tent, opens the trade window -
    without picking the trader out.
17. **The trade window:** two columns, sell and buy; each good with `-` and `+` buttons as the
    garrison's hire size has, and a field to type the amount in.
18. **Animal pens** cannot be placed over buildings: placing a farm, its pen may today land on a
    standing house.

Built:
- ~~Sound: the town's day and night beds, the tavern's and gate's sounds gone; rain over the
  music; four new soft, melodic day tunes; music louder; 30% more wood at a game's start~~ (this PR).
- Prioritising a site under construction: already there (#96) - pin a site's card and click the
  star at its top right.
