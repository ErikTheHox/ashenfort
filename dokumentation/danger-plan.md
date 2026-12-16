# More danger: summoner camps, noise, the bitten turn (plan, 2026-12-07)

Status: planned 2026-12-07, the owner's answers in. All three built the same day: phase 1 (the bitten turn), 2 (noise) and 3 (summoner camps). The rules as built are in [military.md](military.md); where this plan differs, they hold.

The owner asked (2026-12-07) what makes other games more dangerous, with enemies on the map. The
answer: Ashenfort has many dead on the map already (lairs, camps, scattered groups, wanderers,
free bands, in `military.md`, *Lairs*), but by the owner's own rules none of them ever comes to
the town. Of the five ideas offered, the owner chose three:

> "Lets do 3, we want a marker for these summoner camps so that they can be detected, at leat in
> the first version. like 3 necomancers summons skeletons, maybe a giant, when a mass have
> spannwed they wave into toward town, these can go straigt on, or use the same path over and
> over again. and do 1 and 2."

The fifth, horde nights (a red moon when every lair marches), is kept for later.

## The owner's answers (2026-12-07)

All four as recommended.

1. **Summoner camps: few, from the first wave.**
   - Counts: 1 on the small map, 2 on the normal, 6 on the large, laid in the lairs' outer band.
   - Each is marked on the map from the first day, through the fog.
   - Summoning starts on the day of the main army's first wave. The mass grows one skeleton at
     a time.
   - About every 3 days the mass marches, half the size of the last main wave: 10 at first, 75
     by the end of Y2. From Y2, a giant comes with it.
   - Each necromancer killed cuts the summoning by a third. Killing all three clears the camp,
     which leaves its loot.
2. **The march goes the dead's way.** This is the way the dead already walk: as straight as
   water and rock allow, and the same every march unless walls change it. Their steps wear a
   trail. They go for the town's building nearest the camp, then on to the next least defended,
   as a raiding party does.
3. **Noise: work and guns, and a woken lair attacks.**
   - Felling, mining, quarrying and gunfire within 300 px of a lair build up its unrest. A few
     hours of work wake it; a shot or two doesn't.
   - Once woken, the whole lair goes for the noisy work, both the villagers and the building,
     then goes home.
   - Noise inside the 700 px safe circle never counts.
   - This overrules "will not move or attack unprovoked" (2026-12-03): noise is provocation.
4. **The bitten turn: villagers, where they fell.**
   - A villager cut down by the dead rises as a skeleton where they lie, within an hour of game
     time (300 ticks, 15 s at speed 1), unless a soldier is within 100 px of the body then.
     Fallen soldiers don't rise.
   - This is an exception to "every enemy rises on the border" (2026-11-25).

## How it is built

Phases, each its own pull request, smallest first.

### Phase 1: the bitten turn

- `remember::Body` gets `bitten: bool` (`serde(default)`: an old save's bodies stay at rest).
  It is set only where the dead strike a villager down (`dead.rs`, `strike`).
- Now and then (with `fade_bones`), each bitten body an hour old is dealt with:
  - With a visible soldier within `BITE_GUARD` (100 px), it is laid to rest for good.
  - Otherwise the body is gone and a skeleton rises at the same spot. Nothing moves: the body
    is replaced where it lies.
- The risen skeleton is one of the dead as any other (`Game::skeletons`): the town is at war,
  and it goes for the nearest of the living as a raid's straggler does.
- A necromancer may still raise a body first; then it rises on the edge, as before.
- **As built, one change:** villagers killed by a lair's dead (sleepers, wanderers, free bands,
  a lair riled by noise) do not rise. Built first for all, `tests/town.rs` lost its town: on a
  2048 map a wanderer killed six villagers out past the safe circle on day 5, they rose, walked
  into the town and took 67 more by day 7 (72 villagers down to 16). That broke the owner's safe
  circle (2026-12-05: "in the resource circle the player starts in I want it safe"). The raids',
  the parties', the summoner camps' marches' and the risen's own victims still rise.

### Phase 2: noise

- `Lair` gets `unrest: f32` and `riled: Option<u16>` (the building it goes for), both
  `serde(default)`. Free bands and summoner camps have neither.
- Every check of the lairs (every 20 ticks):
  - Each villager at loud work within `NOISE_REACH` (300 px) of a sleeping lair adds 1, and
    each shot heard there adds more. Loud work is felling, mining and quarrying; shots are a
    cannon, a mortar, a blast and a crystal mine's blast, noted where they are heard.
  - Noise from within `SAFE_START` of the start counts for nothing.
  - With no noise, unrest cools slowly.
- Past `NOISE_WAKE` the whole lair wakes, set on the building nearest it that made the noise.
  Its dead go for the living within the leash, as a woken lair does, and set that building
  alight. Once it burns or is gone, they go home and sleep.
- Since 2026-12-16 (the owner's): a lair's giants stay at its middle when it is riled, and go for
  soldiers alone; and a lair is riled only onto a building that stands finished and is not alight
  ([military.md](military.md), *Lairs*).

### Phase 3: summoner camps

- A new kind of lair (`Lair::summoner`): 3 necromancers and a guard of 10 skeletons that never
  march. They are laid after the camps, 1, 2 or 6 by map size, by the same rules (the band,
  800 px from the start, off the roads, in a clearing), and 250 px or more from any ore. Each is
  `found` from the start. A camp sends nobody wandering and hears no noise.
- **Summoning.** From the main army's first wave, each living necromancer adds to the camp's
  count every tick. One skeleton is summoned whenever the count is enough for the camp to reach
  its mass in `SUMMON_DAYS` (3) with all three alive. A summoned skeleton rises beside a
  necromancer, with the sound of bones, and stands asleep with the mass.
- **The march.** At its mass (half the last main wave's plain skeletons, at least 10, plus a
  giant from Y2) the mass sets off as a raiding party:
  - Its aim is the town's building nearest the camp.
  - It goes the dead's way, then straight for its aim from 300 px (`PARTY_NEAR`).
  - Once its aim is alight, it moves on to the next least defended building.
  - The guard and the necromancers stay home.
- **Cleared** when its three necromancers have fallen. Its loot is left as a lair's (a camp's
  share), and any of it left alive becomes a free band.
- **The marker.** The camp is known from the start (`found`), so the war map marks its dead as
  it does a lair's that has been found. The minimap shows it as a skull on a green plate. In the
  field, a pulsing dashed green ring round it and its necromancers' staff lights are drawn over
  the fog (`render::summoners_pass`; pictures in [lairs/](lairs/README.md)).

## Tests

Few, for the main way each thing goes:

- **Bitten turn:** a villager struck down rises as a skeleton within the hour. With a soldier
  beside the body, it doesn't.
- **Noise:**
  - A lair with villagers felling near it wakes and burns the lodge. Out of reach, it sleeps on.
  - Inside the safe circle, it sleeps on.
- **Summoner camps:**
  - Every map has its count of camps, each found from the start.
  - A camp summons from the first wave, and its mass marches at the town's nearest building.
  - With its necromancers dead it is cleared.
