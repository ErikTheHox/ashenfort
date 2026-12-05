# Leftovers of the building audit (plan, 2026-12-05)

The building-by-building audit of 2026-12-04 (PR #279) fixed 17 faults. These were found
beside them and not yet checked; the owner, 2026-12-05: "yes start with it". Each is first
shown by running it - only then fixed, with a test where it is worth one.

## Not yet checked

1. A charcoal burner's or an idle workshop's materials lost when it is pulled down. **Fixed**
   (shown: an unlit kiln's 30 wood, a weaponsmith's 20 between orders gone from the stack).
2. A house's firewood lost when it is pulled down. **Fixed** (the same cause: 12 logs gone).
3. A destroyed army tent's number taken by the next building put up. **Fixed** (shown: a house
   put up after a kitchen tent was brought down was the camp's kitchen from then on).
4. No gap in a moat when a gatehouse is cut into the wall later. **Fixed** (shown: 213 moat
   pixels before a gatehouse cut in after its moat; stakes the same).
5. The hire panel red beside a full armory. **Fixed** (shown: the war map's no-kit sign up
   while five recruits were kitted from the armory beside it).
6. The thunder mortar missing from `Kind::work`. **Fixed** (shown: 100 px from a mortar the
   dead's way put the town 428 px off - at the hall - against 88 px from a cannon tower).
7. "HORSES NOT FED" on the day horses arrive. **Fixed** (shown: a mine's three horses came at
   0.03 of the day with 20 hay there, unfed and idle till the next morning).
8. A kiln stopped with 1 to 4 coal left. **Fixed** (shown: 4 coal at a kiln, its 50 wood
   stacked, cold three days running).
9. Forage counted to the forager's own workplace, wherever it was brought. **Fixed** (shown:
   an idle weaponsmith's card listed 26 food its workers had gathered for the stores).

## Fixed, but not run again against what showed them

10. A farm's potatoes and straw past 15 lost. **Holds for the potatoes** (run again, a wheat
    farm two years on four maps: every potato made counted in or still at the barn). **Straw
    fixed again**: its pile, full at 255 - the stores without room - counted 57 more as made on
    one map and dropped them; now straw past a full pile is left on the field, not counted. (No
    test: a farm's crop takes two years' run, 50 s.)
11. A joined town house at half health. **Holds** (run again: two cottages joined stand at
    8000 of 8000, health 100%, nothing to mend).
12. Goods counted twice (200 meat counted as 365). **Holds** (run again: a pig farm made 128
    meat in 14 days, 3 still in its yard, and the town counted the other 125 once).

## Then

13. Wounds that heal (`genre-comparison.md`, item 4): a fed soldier resting at the garrison
    or in camp loses a wound a day. **Built** (a soldier on the camp's night watch is not
    resting, and heals none that night).
