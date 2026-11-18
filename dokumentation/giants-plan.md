# Giants and ballistas (plan)

Status: built 2026-11-18. Phase 1 (giants, PR #67) with GIANT_BLOW an eighth (eight blows a
section, about 40 s at speed 1) rather than a quarter. Phases 2 and 3 (bolts and the ballista)
in one PR, since bolts are made only for ballistas; a ballista looses at once and is wound
again (rather than on a fixed beat), bolts fly at 8 px a tick and strike within 6 px. A small
town keeps one guard on duty, so its ballista is worked at half pace until the town grows.
Changed the same day at the owner's word: ballistas are staffed like towers - their own crew of
two (STAFF BALLISTA), or two of a company posted by one - and the guards never take them up.

The owner's ask (2026-11-18): "the wall breaking enemy, maybe a giant, that clubs the wall.
balistas to kill it, all damage types still works". And: "no npc will repair if the enemy is
close to the repair site".

## How things stand

- **The dead** (`sim/dead.rs`) come every RAID_DAYS (3) in groups of RAID_GROUP (4) skeletons,
  more groups as the years go by. They follow `dead_far`, a map-wide flow field on
  `Nav::dead_costs`: walls and moats cost COST_CLIMB, so the dead climb walls (WALL_CLIMB_PACE)
  and wade moats; gatehouses stop them and they set them alight. They kill villagers, wound
  soldiers and set timber buildings alight. A skeleton has SKELETON_HP (3).
- **Damage:** an arrow 1 (a wooden one bites half the time), a sword or spear 2, a cavalry charge
  3 (`war.rs` `fight`, `fly_arrows`).
- **Walls** (`sim/wall.rs`) are stake lines cut into sections, each a building with a `Piece` of
  pixels; `Piece::stamp(world, progress)` lays as much of it as `progress` says, the rest a
  trench. Towers are buildings set on a wall; the dead's way goes round them.
- **Town guards** man the towers (`npc.rs` `rounds`: the guards on duty spread over
  `Game::towers`), TOWER_ARCHERS up on each.

## The owner's answers

- **When giants come:** part of a raid from the 4th on, by chance, not certain on any one raid;
  several can come at once, and after a while every raid has some.
- **The ballista:** a small building of its own, placed anywhere, crewed by two town guards like
  a tower.
- **Its bolts:** a new good, BOLTS, made by the arrowsmith from wood and iron, carried to the
  ballistas as arrows go to the towers.
- **Repairs:** builders raise a broken wall section again by themselves - but no one works on a
  site while the dead are near it.

## The design

### Giants (phase 1)

- **One of the dead** (`Skeleton::giant`), so everything that already finds and hurts the dead
  finds and hurts it: arrows, swords, spears, cavalry, the towers. GIANT_HP (40).
- **In a raid:** from raid GIANTS_FROM (4), each raid rolls GIANT_ROLLS (2) times, one more
  every GIANT_ROLL_EVERY (6) raids; each roll brings a giant with a chance that starts at
  GIANT_CHANCE (0.25) and grows by GIANT_CHANCE_GROW (0.05) a raid up to GIANT_CHANCE_MOST (0.9).
  From raid GIANT_ALWAYS (16) on, at least one comes. All by hash of the raid, so it is the same
  every time a game is played.
- **Walking:** with the dead, at GIANT_SPEED (half their pace), along the same way in. It does not
  climb: where the way leads into a wall or a gatehouse it stops and clubs it, every GIANT_SWING
  ticks, each blow knocking GIANT_BLOW of a section's build work off it. A section with nothing
  left standing is a gap (`Piece::stamp` lays it as a trench); the giant walks through, and so do
  the dead behind it. Moats it wades.
- **Repair:** a broken section is a site again (not built), first in the builders' list; builders
  bring the wood and raise it as they built it. No villager goes to work on a site with one of
  the dead within REPAIR_SAFE of it (this holds for every site, not only walls).
- **In the town:** it smashes timber buildings rather than setting them alight: blows take build
  work off, and at none the building falls to a ruin. Stone (the town hall, the armory) it cannot
  break. A blow kills a villager outright, and wounds a soldier GIANT_WOUNDS (2).
- **Seen:** a figure about three times a villager's size, grey-skinned, with a club swung over
  the shoulder and brought down; on the war map a larger red mark. Its remains a large heap of
  bones.

### Bolts (phase 2)

- `Cargo::Bolts`, appended. The arrowsmith makes them as one of its products (the pinned card
  switches it off and on): wood brought to it and a unit of iron from the stores for
  BOLTS_MADE bolts, BOLT_TICKS a batch. A new icon (PixelLab).

### The ballista (phase 3)

- `Kind::Ballista`: a small timber platform with the bolt-thrower on it, placed anywhere
  (behind the wall, on a rise), from the military menu. Wood and some iron to build.
- **Crew:** it is one of `Game::towers` for the town guards, who man it two at a time
  (BALLISTA_CREW). With its crew there and a bolt in store it looses one every BOLT_RELOAD ticks
  at the nearest giant within BALLISTA_RANGE (twice a bow's), else at the nearest skeleton.
- **The bolt** flies like an arrow, faster; where it comes down within reach of one of the dead
  it does BOLT_HIT (10).
- **Its store** holds bolts, carried to it by the haulers (`haul::supplies`), as arrows go to a
  tower.
- **Seen:** the platform, and the bow arms on it turned toward what it aims at; a bolt in flight
  longer than an arrow. A building card (PixelLab).

## Phases (one PR each; tests, docs, screenshots)

1. **Giants:** the raid's make-up, the walk, clubbing walls and gatehouses, the gap, the repair
   (and no work near the dead), smashing buildings, the blows; the figure. Tests: a giant breaks
   a wall section in its way and walks through the gap; builders raise it again only once the
   dead are gone; arrows and swords bring a giant down; the raid's make-up over many raids.
2. **Bolts:** the good, the arrowsmith making it, its icon. Test: an arrowsmith makes bolts.
3. **The ballista:** the building, its crew, its bolts carried to it, shooting. Tests: a crewed
   ballista with bolts brings down a giant at a range no bow reaches; with no bolts it does not
   shoot.
