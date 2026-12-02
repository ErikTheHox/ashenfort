# More kinds of dead (plan, 2026-11-19)

Until now the dead are skeletons (3 blows, slow, climb walls, set buildings alight) and, from
the fourth raid, giants (40 blows, club down walls and timber). A raid is 4 skeletons (8 in
later years) every 2 days. Each new kind is meant to ask the player for a different answer.

## The owner's choices (2026-11-19)

- First: **hounds, carrion crows, the necromancer**. Later: **armoured dead, bloated dead**.
- **One new kind every few raids**, as giants come: each from a set raid on, its share growing
  raid by raid, the same for a map every time.
- **Raids grow with the town and the years**, toward hundreds; the dead off screen moved in bulk.
- **Waves scale with the town's age, and at some point kill the town** (owner, 2026-11-19): no
  ceiling - every town falls in the end, and how long it held is the score (the roadmap's
  "endlessly growing horde; score in years survived").
- **Game over and a scoreboard** (owner, 2026-11-19): when the town falls, statistics - the
  killed, immigrants, births, deaths - and how long the world survived, as a scoreboard. And
  **immigrant waves grow with the size of the town**. Planned with the owner after phase 1.
- **Demons in the trees** (owner, 2026-11-19): demons that follow the raids and sneak between
  the trees. A later phase.

## The kinds

| Kind | From raid | Blows | Pace | What it does | The answer |
|---|---|---|---|---|---|
| Skeleton | 1 | 3 | 0.5 (0.35 till 2026-12-02; every kind but hounds and crows walks at it since 2026-11-30) | Walks in on the hall, cuts down whoever it meets, sets alight what it passes, climbs walls | anything |
| Hound | 2 | 1 | 1.6 | Runs with its raid, hunting about it within 120 px of its middle (since 2026-12-01; ahead of it before); scents the living out in the open from 120 px and runs them down; burns nothing; cannot climb a wall, so it prowls outside | raiders, cavalry, walls with bowmen on them |
| Giant | 4 | 40 | a skeleton's | Clubs down walls and timber | ballista, many blades |
| Carrion crows | 5 | 1 | 1.2, flying straight | A flock over walls and water, pecking at the living out of doors; out of reach of spears and swords (but for 3 s after pecking a soldier, since 2026-12-01) | bows, towers, raiders |
| Necromancer | 8 | 10 | a skeleton's | Walks behind its raid and raises the fallen lying near it (`Game::bodies`) as skeletons, each risen on the map's edge where the raid came in (2026-11-25); keeps away from soldiers | raiders and cavalry hunting it; the gravedigger |
| Armoured dead | 10 | 6 | a skeleton's | Iron on the bones: wooden arrows glance off, iron ones bite one time in three; spears and swords as on a skeleton | spearmen and swordsmen |
| Bloated dead | 12 | 2 | a skeleton's | Make for the nearest wall or building and burst there: fire round about, a quarter of a wall section knocked off; burst where they fall too | bows, before they arrive |
| Demons in the trees | later | - | - | Follow the raids and sneak between the trees, under the crowns, unseen till they strike | to be planned |

The figures are a first guess, tuned in each phase. (Hounds: planned at three times a skeleton's
pace, 1.1, but a villager walks 1.4 on open ground and could never be caught; at 1.6 they run
down those in fields and woods, while those on worn paths, 2.4, get away.) Tuned by running raids (`--scenario warstable
--ticks`, the `winter` scenario) and watching them.

## Phases (one PR each: tests, docs, chat history, token count)

1. **Hounds**, and the dead of several kinds in the code: `Skeleton::kind` (`DeadKind`) in place
   of `giant`, each kind's figures in `config.rs`; how many a raid brings (`Game::hounds_in`,
   as `giants_in`); hounds drawn low and four-legged, bone-pale. Every shot now aimed ahead of
   a moving target (`Game::lead`). *Done 2026-11-19.* Three towns to day 36 (`warstable`),
   villagers killed without hounds / with: 19 / 22, 0 / 20, 14 / 12; with shots at where the
   hound was, 127, 161 and 46, and every raider lost on two of them.
2. **Carrion crows**: flying straight over anything, struck only by arrows and bolts; a black
   flapping fleck, a flock of them. *Done 2026-11-19.*
3. **The necromancer**: raising the fallen, keeping off soldiers; robed, a pale light. *Done
   2026-11-19.*
4. **Raids grow** with the town's people and its age, without a ceiling, until a raid kills the
   town; immigrants grow with the town. *Done 2026-11-19* (raid: 4 and one per 25 people, x1.05
   a raid; newcomers: 12 and a tenth of the town a day, a group more per 50 people). The dead
   off screen stepped less often and prey looked up by a grid: not yet needed - 2,000 of the
   dead inside a town of 460 cost 0.5 ms a tick more.
4b. **Game over and the scoreboard** (owner's choices, 2026-11-19): over when no one is left
   alive; this game's figures (days and years survived, immigrants, births, deaths by cause,
   killed by the dead, the dead slain, buildings burnt and smashed, peak people) and a table of
   the 10 longest-lived towns on this machine with seed and map kind; then New game, Main menu
   or keep watching the ruins. *Done 2026-11-19* - with two changes found on the way: no
   newcomers while the dead outnumber the living (else a ruined town never empties), and one
   more of the dead per 50 people, not 25 (towns fell in their first autumn).
5. **Armoured dead**. *Done 2026-11-19.*
6. **Bloated dead**. *Done 2026-11-19.*
7. **Demons in the trees**: following the raids, sneaking under the canopy (the tree map,
   `World::trees`, knows where every crown is); planned with the owner first. *On hold* (owner,
   2026-11-20: "skip that monster for now"). The questions put to the owner, recommended first,
   for when it comes back:
   - What they go after: the woods' edge (woodcutters, foragers, hunters, newcomers on forest
     roads, taken and dragged under the trees); the town's weak side (round the walls through
     the forest); or both.
   - How hidden: unseen and unshootable under the crowns, glowing eyes at night within about
     40 px, seen in the open; or faint shadows, shootable anywhere.
   - What keeps them off: light and open ground (fire pits, lit houses, lamps, towers at night;
     clearing the forest shrinks their ground); or only weapons.
   - When: from the second year (raid 16), one, slowly more; or from the first autumn (raid 6).
