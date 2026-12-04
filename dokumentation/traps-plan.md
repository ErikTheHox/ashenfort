# Traps

**Stakes and powder mines are built** (2026-12-04, the owner: "stakes and "power mine" sounds
intresting so lets go ahead and implement these"), on a build tab of their own with the walls. How
they work: the building table in [gameplay.md](gameplay.md). Pitch is not built.

Measured (`assault`: 150 skeletons, a gatehouse, 60 bowmen on the wall, four maps; slain of the 150):

| Bare wall | Stakes | Stakes and 12 mines |
|---|---|---|
| 61 to 63 | 69 to 73 | 84 to 90 |

A wave comes to the same stretches of wall with stakes as without. Of 300 skeletons nearly all take
one wound, and 9 sections are worn through.

What follows is the research before it was built (the owner: "lets look into traps, what can we
potentialy do"). From the [genre comparison](genre-comparison.md): Stronghold has stake pits and pitch
ditches; here the only thing lying before a wall is a moat, and it hurts no one.

## How the dead come (from the code)

- A wave halts 354 px from the nearest building or wall (`RAID_MUSTER`: just outside the cannons'
  reach), then storms. A raiding party comes straight in with no halt.
- Tower bowmen reach 175 px, cannons 324. **A trap 20 to 170 px out is crossed under fire.**
- The bloated burst 20 px around them (`BLOAT_REACH`): felled 20 px out or more, they harm no wall.
- The dead wade a moat because its water does not turn their way aside. A trap that does the same is
  walked into, and a wave cannot go round it.
- Each step of the dead already looks at the ground it is on (`climb_pace`, which makes a moat
  slow). A trap can hurt there.
- The dead stand packed at a wall: a blast there would fell two or three times as many as in the
  open, so a fire shell has a most it can fell. A trap needs one too.

## The options

| Trap | What it does | Cost | Builds on | Size |
|---|---|---|---|---|
| **Stakes** | A band drawn as a moat is, 20 px and more out. Each of the dead crossing it is slowed and takes a wound (a skeleton has 3); a stretch breaks after so many and the mason mends it | Wood | The moat's drawing and digging, the mason | Medium |
| **Powder mine** | A barrel buried anywhere. Goes off with three or more of the dead on it, as a fire shell where it lands: up to ten within 10 px take 6 wounds, which fells a skeleton or an armoured one. Used once, then filled again | 1 barrel of black powder | `blast()`, as it is | Small to medium |
| **Pitch ditch** | A band the bowmen set alight: burns the dead in it for some seconds, then has to be filled | Wood and coal | The moat's drawing; a fire that stays is new | Medium to large |

**Against each kind** (the kinds not named: as a skeleton):

| | Stakes | Powder mine | Pitch |
|---|---|---|---|
| Armoured (arrows glance off) | Slowed, wounded | Felled | Wounded |
| Giant (40 wounds) | Tramples and breaks them | Hardly hurt | Hardly hurt |
| Hound (1) | Felled | Felled | Felled |
| Crow | Flies over | Flies over | Flies over |
| Bloated (2) | Slowed, easier to shoot far from the wall | Felled far from the wall | Felled far from the wall |

**Left out:** hidden pits (stakes do the same with less), and oil at the gatehouse (the dead climb a
wall anywhere, so few come by the gate).

## Proposed

1. **Stakes first:** the early game has nothing cheap that hurts the dead, and wood is at hand.
2. **Powder mines second:** they give the powder maker a use besides cannons, and counter the armoured.
3. **Pitch only if those are not enough.**

Nothing of the town's is harmed by any of them, as with fire shells. Each is measured with the
`assault` scenario before and after, as the cannons were, so a wall does not become safe on its own.

