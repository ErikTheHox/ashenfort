# Camps and towers (plan)

Status: planned 2026-11-18; all four phases built 2026-11-18 (the camp; a camp that stays; horse pens; towers on walls and their own crews).

The owner's ask (2026-11-18, verbatim in `chat-history.txt`): soldiers stay with their company
till the player dismisses them, and at night the company makes a camp - tents round camp fires,
a kitchen tent, a little wood pile, a watch round it - pitched by the soldiers in moments, struck
before they move. A camp that stays grows a fence, little watchtowers and clutter, and rots away
once left. Riders get a horse pen. Towers go on walls, and a tower can be staffed with its own
group.

## The owner's answers (2026-11-18)

- **Never leave:** a soldier never leaves their company on their own. No walking off to a store
  for arrows (the camp's kitchen tent is their store); the company stays out till sent `HOME` or
  disbanded.
- **Night:** all but the watch sleep in the tents.
  - A company of more than 16 posts a ring of guards facing outward, one for each 8 soldiers and
    at least 4.
  - A smaller company keeps 2 guards by the fire.
  - When the dead come in reach, the soldiers wake, strike the tents, then form up.
- **Towers:** manned by their own group if one is hired (`STAFF TOWER` on the tower's panel,
  4 bowmen who live in it, `DISBAND` to let them go). Otherwise by bowmen of a company posted
  within 60 px, and failing that by the town guards, as now.
- **The second agent** works on the buildings-life plan: new kinds go at the ends of lists.

## The design

### Phase 1: the camp

- **When.** A company out at its post pitches camp from the evening, if:
  - on `HOLD` or `GUARD`: none of the dead are within 500 px of the post;
  - on `ATTACK`: none of the dead are on the map.

  Soldiers keep a longer day than villagers. They stay up till the camp is pitched, turn in
  later and rise earlier.
- **Where.** Within about 90 px of the post, behind its line, never on the dead's side of a wall
  (a company on a wall camps on its inside, by the foot of its stair). Of the places that fit,
  the one with the fewest trees wins, then the nearest: a clearing near by beats the middle of
  a wood.
- **What.**
  - **Tents:** one for every 4 soldiers, up to 6 round each camp fire, every tent facing its
    fire, none on another.
  - **Kitchen tent:** the store (the old field camp, with a new look). It holds food, water,
    arrows and hay, which haulers bring.
  - **Wood pile:** one square, keeping 10 wood for the fires (a hauler's load).
  - **Camp fires:** small rings of stones, not the town's fire pits, lit at night while there is
    wood.
- **Pitching.** Each soldier takes a piece, walks to it and pitches it in moments
  (`PITCH_TICKS`). Trees on its ground are felled first, and their wood is carried to the wood
  pile. No villager builders come.
- **Firewood.** With an empty pile at nightfall (the first night), soldiers fell trees near by
  and carry the wood to it. Each fire burns one wood a night.
- **Night.** All but the watch go into their tents. The watch stands at its posts facing out.
  At dawn the soldiers come out to their places in the line.
- **Striking.** The company does not move off its post while tents stand. Ordered elsewhere, or
  going out against the dead, the soldiers first strike the tents and put out the fires
  (`STRIKE_TICKS` a tent). The kitchen tent and wood pile are left: their goods are set to
  "empty", haulers carry them off, and an empty one is taken down.
- **Stay with the company.** A bowman out of arrows refills only at their camp's kitchen tent
  (or at their garrison when at home). They no longer walk to a store far off.

### Phase 2: a camp that stays

- On its 3rd day the camp gets a fence round it, only for the look.
- On its 5th day it gets a small watchtower for one guard at each watch post.
- Crates and barrels collect over the days, up to a limit.
- A camp left behind leaves its fence and watchtowers; they rot away over some days and are
  gone.

### Phase 3: horse pens

- A company of riders pitches a pen for its horses by the camp, as big as the troop needs.
  Haulers fill it with hay; the horses stand in it at night.

### Phase 4: towers on walls, and their own crew

- **On a wall.** A tower placed on a wall takes the wall's place there, as a gatehouse does. The
  walkway runs into it, and it has its own door on the inside.
- **Its own crew.** `STAFF TOWER` on its panel raises 4 bowmen for it from the villagers, armed
  from the stores; they live in it. `DISBAND` lets them go.
- **No crew hired.** Bowmen of a company posted within 60 px man it; failing that, the town
  guards on duty, as now.

## Tests (80/20)

1. A company at its post pitches camp at nightfall.
   - Tents (one for every 4), fires, a kitchen tent and a wood pile stand behind its line, each
     tent facing a fire.
   - By night all but the watch are inside; by morning they are back in line.
   - Nobody jumps.
2. In a wood, the camp goes to a clearing near by if there is one. Otherwise the trees on its
   ground are felled first, and the wood is in the pile.
3. Moved, the company strikes its tents before its anchor leaves the post. Its kitchen tent is
   emptied by haulers and taken down.
4. No camp with the dead in reach on `HOLD` or `GUARD`, nor on `ATTACK` while any are on the map.
5. On a wall, the camp is on the inside.
6. A bowman out of arrows goes to their camp's kitchen tent, never to a store elsewhere.
