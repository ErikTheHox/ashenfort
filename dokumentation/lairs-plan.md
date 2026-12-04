# Lairs of the dead (plan, 2026-12-03; built the same day)

The rules as built are in [military.md](military.md), *Lairs*; where this plan differs, they hold.

The owner's ask (2026-12-03): the world starts with groups of the dead already on it, which do not
move or attack unprovoked. They keep to the outer 25% of the smallest map and 40% of the largest,
away from the roads. They guard mines and quarries - stone and coal with plain skeletons, iron with
a giant, sulphur and crystals with two or more - and some live in camps: a necromancer, 20-40
skeletons and hounds. The player should need a small militia early to clear them.

"Lair" here is either kind: a **guard** on a resource, or a **camp** of its own. (`camp` is taken in
the code: the settlers' and the soldiers'.)

## 1. How other games do it

From guides, wikis and forum posts, not the developers' own documents, unless it says so:

- **Warcraft III** (Blizzard's own guide): most creeps guard gold mines or neutral buildings; the
  tougher the camp, the greater the reward; strike one and the whole camp comes; they chase a
  limited distance, then go home; once killed they never return.
- **They Are Billions:** most of the infected stand on the map from the start and come to noise.
  Settlements of them pay out resources when destroyed, and are walled off until the colony can.
- **Diplomacy is Not an Option:** clear the weakest camps first, early, and again after the first
  wave; camps drop loot, and clearing them opens land for quarries and farms.
- **Game Developer, on creep camps:** they are best as a choice of risk against reward; a camp that
  gives nothing becomes "a speed bump".

Taken from these: a lair wakes as one, chases only so far, never comes back, and **always pays**.

## 2. What was measured (2026-12-03, a throwaway test)

The dead walking onto a company at its post, flat ground, no armour, three seeds each. A necromancer
was not in these fights, and an attack on a lair may go differently.

| The dead | 10 militia | 20 militia | 20 militia, 10 bowmen |
|---|---|---|---|
| 10 skeletons | no losses | no losses | no losses |
| 20 skeletons | **all lost** | 3-5 lost | 0-2 lost |
| 15 and a giant | 4-5 lost | 0-2 lost | 0-1 lost |
| 20 and 2 giants | **all lost** | 10-15 lost | 4-5 lost |
| 20 and 3 giants | **all lost** | **all lost** | 3-8 lost |
| 30 and 4 hounds | **all lost** | **all lost** | 14-16 lost |
| 40 and 6 hounds | **all lost** | **all lost** | **all lost** |

So a first company of 10 can clear 10 skeletons, and a camp of 40 is work for a real army.

## 3. Where they lie

- **The band:** within 25% of the side from the edge on the 3072 map, 28% on 4096, 40% on 8192.
  With the start in the middle that leaves some 770-860 px round it free on every size.
- **At least 800 px from the start** as well: a valley's start is not in the middle, and on the
  largest valley it lies inside the band.
- **None west of a valley's start:** that land is safe (the owner, 2026-11-23).
- **At least 200 px from an old road.** Newcomers camp up to 40 px beside it and a hound sees 120.
- **The home hills** lie about 600 px out, so by these rules the first mine of every ore is free and
  nothing forces an early militia. Proposed exception: **8 skeletons on the home hills' iron**. The
  other four stay free.

## 4. Who lies there

| Lair | The dead | Cleared by |
|---|---|---|
| Home iron | 8 skeletons | 10 militia |
| Stone (every other one) | 10 skeletons | 10 militia |
| Coal (every other one) | 15 skeletons | 20 militia |
| Iron | 15 and a giant | 20 militia |
| Sulphur | 20 and 2 giants | 20 militia, 10 bowmen |
| Crystal | 20 and 3 giants | 20 militia, 10 bowmen |
| Camp | a necromancer, 20 skeletons at the band's inner side to 40 at the edge, 2-6 hounds | 30 soldiers to a real army |

Half the stone and coal is left free so that there is always somewhere to expand. Camps lie in
clearings away from the nodes: 3 on the small map, 5 on the normal, 21 on the large. By the nodes
counted on two seeds of each layout, the guards come to some 300-500 dead on a normal map and
1,300-2,200 on the largest. (As built, camps and all: 320-600 and 1,440-2,530.)

**Small groups besides** (2026-12-04, the owner: "scattered across the map in clusters"): 13, 24 and
96 on the three sizes, 5 to 15 skeletons each; some 120-170, 260-330 and 1,290-1,400 dead more. A town
of the villagers' own grows as before (`audit`, 33 days, four maps: 251, 242, 222 and 260 people;
251, 242, 229 and 260 without).

## 5. How they behave

- **Asleep** they stand still and harm nobody; a villager may walk past.
- **They wake, all together,** when a soldier comes within 100 px of any of them (a bow reaches 90).
- **They chase up to 300 px** from the lair, then walk home and sleep. They never march on the town.
- **Nothing can be built within 80 px** of a lair, by the player or the villagers, until it is
  cleared: that is how it guards its mine.
- **Cleared, it is gone for good** and leaves a stack of goods for the haulers, larger for a camp.

## 6. How it is built

- **`Game::lairs`**, a list of its own, not `Game::skeletons`. Any of the dead in `skeletons` means
  war today: `at_war`, the music, the skull's count, nobody moving away, soldiers on attack not
  camping. Sleepers would leave the town at war for good. Apart, they also cost next to nothing: one
  look for soldiers per lair every 20 ticks.
- **Waking** moves them into `skeletons`, marked with their lair, so soldiers fight them as any of
  the dead. `step_skeleton` gets one branch for the marked: prey within the leash, else home.
- **The necromancer** of a lair raises the fallen at the lair, marked as its own. A raid's raises
  them on the map's edge, from where they would march on the town.
- **Drawing and the war map** take the sleepers too. (A right click on one is a plain move there.)
- **Saves:** an older save has no lairs and gets none.

Phases, a commit each: (1) placing and drawing; (2) waking, chasing, going home; (3) no building by
a lair, and the stack it leaves; (4) `gameplay.md`, `military.md`, pictures.

Tests: where lairs may lie, on each layout and size; a sleeping lair is no war; a woken one goes home
and sleeps; a mine is refused until its lair is cleared.

## 7. The owner's answers (2026-12-03)

All three as recommended, and to build all of it.

1. **Guard the home hills' iron** with 8 skeletons? Recommended: yes. It is the only thing here that
   asks for militia early. (Later that day, the owner: the home sulphur and crystal too, with two and
   three giants.)
2. **No building by a lair** until it is cleared? Recommended: yes. The other way is to let builders
   go there and be killed.
3. **A stack of goods** from a cleared lair? Recommended: yes. Without it a camp that guards no mine
   gives no reason to attack it.
