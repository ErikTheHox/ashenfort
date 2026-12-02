# The main army and raiding parties (plan, 2026-12-02; parts A and B built)

The owner's ask (2026-12-02): "By the last wave of year 2 we want 150 skeleton to attack. we
dont need to scale army by population, a fixed wave size if preferable. first attack can be 20
skeletons. this shall be considered the main army. Plan how we can do smaller raiding parties,
forcing the player to keep his army up more of the time, raids can start after the second wave,
can occure while the current main army is attacking. See how other game handles large amount of
attacking enemis, take some inspiration from they are billions."

Two parts: **A**, the waves as they are, renamed the *main army*, sized by a fixed table and not
by the town's people; **B**, *raiding parties*, small bands between and during the main army's
attacks. Section 6 lists what was left to the owner; section 7 the answers.

## 1. The waves today

All of it is in `src/sim/dead.rs` (`raid_day`, `raid_size`, `raid_mix`), the figures in
`config.rs`.

**When.** The first wave comes at dawn on the middle day of autumn in Y1 (`first_raid`), then
every 6 days for 4 gaps, every 4 days for 2, then every 2 days (`raid_day`). A year is 32 days
(4 seasons of 8). The new game page's FIRST WAVE moves all of it 0, 6 or 12 days later
(`wave_later`). Measured (a throwaway test, the default FIRST WAVE):

| Wave | Day | When | Skeletons today, 0 people | All the dead today, 0 people |
|---|---|---|---|---|
| 1 | 20 | Y1 autumn, day 5 | 6 | 6 |
| 2 | 26 | Y1 winter, day 3 | 9 | 11 |
| 3 | 32 | Y2 spring, day 1 | 12 | 14 |
| 4 | 38 | Y2 spring, day 7 | 13 | 16 |
| 5 | 44 | Y2 summer, day 5 | 13 | 17 |
| 6 | 48 | Y2 autumn, day 1 | 14 | 18 |
| 7 | 52 | Y2 autumn, day 5 | 15 | 20 |
| 8 | 54 | Y2 autumn, day 7 | 15 | 20 |
| 9 | 56 | Y2 winter, day 1 | 16 | 21 |
| 10 | 58 | Y2 winter, day 3 | 17 | 23 |
| 11 | 60 | Y2 winter, day 5 | 18 | 24 |
| 12 | 62 | Y2 winter, day 7 | 19 | 26 |

So **wave 12 is the last wave of Y2**, whatever FIRST WAVE is chosen (the years are the dead's
own, `years_in`).

**How big.** `RAID_GROUP` (4) and one more for each `RAID_PEOPLE` (50) of the town's people,
times `FIRST_RAID` (1.5), the first three climbing by `RAID_RAMP`, then 5% more a wave
(`RAID_GROWTH`). From Y2 a second rule by the year (`WAVE_PEOPLE`: a share of the people that
grows tenfold a year) takes over once it is the larger, which in Y2 it never is. From Y3
(`WAR_YEAR`) at least 100 (`WAR_FIRST`), ten times that a year later. The people count: a
town of 150 has 7 in place of 4 in the first factor, so about 1.75 times the table above
(computed, not measured): some 10 at the first wave, some 33 at the last of Y2.

**The other dead** come on top of the skeletons, each by its own rule: hounds from wave 2,
giants from Y2 by the field (`giants_wanted`: 1 at wave 5, 2 by wave 10), necromancers from a
quarter into Y3 (`NECROS_YEAR`; none in the first 12 waves), crows and the bloated later;
armoured skeletons are a share *of* the skeletons.

**Already in place for part B.** Each wave is its own `Muster` (by its raid number), rises
by one or more bodies on the map's edge (`wave_bodies`), marches, halts, and storms on one
horn. A wave can rise while the last is still on the field: `raise_dead` does not wait for the
field to be clear. The small ways in rest a few waves after one is used (`path_rests`).

## 2. How other games do it

From store pages, press and community guides (not the developers' own documents):

- **They Are Billions** (survival): a fixed number of big swarms in a game (the wiki says 10),
  announced hours ahead, from the map's edge, the last from all sides and much the largest.
  Between them the threat never stops: infected wander the map and come in one or a few at a
  time to test the walls, and *noise* (fighting, some buildings, snipers' shots) draws more of
  them in. Lesson: **the big waves are set pieces on a known clock; the small ones are
  constant, small, and drawn to what the player does.**
- **Age of Darkness: Final Stand:** by day the player expands; each night small bands of
  monsters pay short visits; a few times a game a *Death Night* sends a great swarm from a
  known place, announced a day ahead. Lesson: **two layers, a steady small threat and rare
  big ones, each with its own warning.**
- **Diplomacy is Not an Option:** waves on known days, shown on a counter; later waves from
  several spawn points at once. Lesson: **several fronts at once is what makes late waves
  hard,** not only their size.

What fits Ashenfort: it already has the set pieces (the main army, its countdown, its several
ways). It lacks the constant small threat, so a town can stand its soldiers down and put them
back to work between waves at no risk. Raiding parties are that small threat.

## 3. Part A: the main army by a fixed table

**Rule.** The main army's skeletons by the wave's number alone, not by the people: 20 at the
first, 150 at the twelfth (the last of Y2), each wave the same share larger than the last.
That is 7.5 times over 11 steps, about 20% a wave:

| Wave | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | 11 | 12 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| Skeletons | 20 | 24 | 29 | 35 | 42 | 50 | 60 | 72 | 87 | 104 | 125 | 150 |

Because the waves come closer together through Y2 (6, 4, then 2 days apart), the dead grow
fastest in Y2's last season, as now.

**What changes in the code.**

- `raid_size(wave)` becomes the table's rule: `MAIN_FIRST` (20) times `MAIN_GROWTH` (about 1.2)
  to the power of the wave's number less one, with `MAIN_Y2_LAST` (150, wave 12) to fix the
  growth. `RAID_GROUP`, `RAID_PEOPLE`, `FIRST_RAID`, `RAID_RAMP`, `RAID_GROWTH`, `WAVE_PEOPLE`,
  `WAVE_PEOPLE_YEAR` and `WAVE_PEOPLE_A_YEAR` go.
- Y3 on (open, section 6): the table goes on at the same 20% a wave, or Y3's own rule
  (100 at its start, tenfold a year) is kept but from 150. Today's Y3 rule would start Y3
  *smaller* than Y2 ended (100 after 150), so it has to change either way.
- The armoured stay a share of the 150; the other kinds stay on top as now (open, section 6).
- FIRST WAVE: the table goes by the wave's number, so a later first wave is the same war
  started later, as now.

Small: one function and the constants, the tests that assume a size by the people, and the
docs (gameplay.md, military.md, enemies-plan.md).

## 4. Part B: raiding parties

A raiding party is a small band of the dead that comes in on its own, without the main army's
march, halt and horn, and goes for what is least defended.

**When.** From the day after the second wave (Y1 winter, day 4 with the default FIRST WAVE).
Each dawn a roll, the same for a map and a day every time (`hash01` on the seed and the day,
as the giants' dice): a party that day with chance `PARTY_CHANCE` (proposed 0.5, one every
other day on average), rising at an hour of its own by the same dice, more likely at night.
On a main army's day too: it may come while the main army is attacking. Never two parties
on the field at once (simple, and a check on the worst case).

**How big.** A share of the last main army: `PARTY_SHARE` (proposed a fifth), at least
`PARTY_LEAST` (proposed 4). With the table above: 5 after wave 2, 10 by mid Y2, 30 by the end
of Y2. Skeletons, hounds from the start (they are quick, so a party arrives before the player
can answer slowly), the main army's share of armoured; no giants, necromancers or bloated
(they are the main army's).

**From where.** Not the main army's way: another side, or on a walled map another way in, a
side gorge as likely as any. A party may come by a way that is resting (`path_rests`): it is
small.

**What it does.** It skips the main army's muster: no halt before the town, no horn. It walks
straight in, and goes for the *least defended* place, the opposite of the main army's pull to
the garrisons (`GARRISON_PULL`): the workplace or home farthest from any soldier, a tower or a
wall (farms, foresters, mines, the clay pit, outlying houses). There it kills villagers and
strikes the building, as the dead do now. Soldiers that come within reach it fights, as any of
the dead. It does not turn back: it stays till it is felled, mindless as the rest.

**Warning.** None ahead of time (They Are Billions' wanderers have none): when the party
rises, a mark on the war map and a short horn note (a sound of its own, lower than the main
army's); the war panel says RAIDING PARTY FROM THE NORTH - 8. The main army's countdown stays
as it is.

**Why it makes the player keep an army.** A town that disbands between waves to put its
soldiers back to work loses an outlying farm or its foresters to a party of 10 every other
day. A company of bowmen in a tower, or a few swordsmen posted by the outlying work, answers
it. During a main army's attack a party from another side splits the defence.

**What it reuses.** `wave_bodies`/`raise_bodies` to rise a body on the map's edge, the dead's
walking and fighting as they are, `Muster` with one new mark (a party: no halt, no horn). New:
the daily roll, the party's target (a pull of its own in place of the garrisons'), the war
panel's line and the horn note. Saves: new fields with serde defaults; a save from before has
no party on the field.

## 5. Phases

1. **The main army by the table** (part A): `raid_size` and the constants, tests, docs.
   Measured with headless towns of the `long` kind: the sizes as the table, the giants and the
   rest as before.
2. **A party rises** on its days, from another way, sized by its rule, with a war map mark and
   the panel line. Measured: the days, sizes and ways over Y1 and Y2 on several seeds.
3. **A party's target:** the least defended place in place of the garrisons. Measured with the
   `swords` field battle's set-up and a town with outlying farms: a party goes for the farm,
   not the garrison.
4. **The horn note** (one sound made).
5. **Balance, played** (the owner's): `PARTY_CHANCE`, `PARTY_SHARE`, the table's ends.

Each phase its own PR.

## 6. Left to the owner

1. **What the 150 counts.** The skeletons alone (armoured among them), the hounds, giants,
   necromancers, crows and bloated on top as now; or every one of the dead together 150.
2. **Y3 on.** The table goes on at 20% a wave (with a wave every 2 days, some 2,700 by Y3's
   end); or Y3's own rule from 150 (tenfold a year: 1,500 by Y3's end); or something else.
3. **How often a party comes:** every other day on average (proposed), every day, or one
   between each two main waves.
4. **A party's size:** a fifth of the last main army (proposed: 5 to 30 in Y2), or a fixed
   small number.
5. **Its target:** the least defended place (proposed), or the nearest building on its way.
6. **Warning:** none till it rises (proposed), or a short countdown as the main army's.

## 7. The owner's answers (2026-12-02)

1. The 150 counts **the plain skeletons only**: the armoured come on top of them, as the other
   kinds do.
2. **On at 20% a wave** after Y2.
3. A party **every other day on average**.
4. A party's size: **15% of the last main army, plus 15% of it times a random 0 to 1** (15% to
   30%).
5. It goes for **the least defended** place.
6. **No warning at all**: no countdown, no horn, no mark on the war map.

Part A (phase 1) built the same day, and part B (phases 2 and 3, the party and its target) after
it; phase 4, the horn note, dropped with the warning. Built as planned but: a party is skeletons
and armoured only (no hounds: they roam about a muster, and a party has none); it picks its
target first and rises on the edge most in line with it, so it often comes by another side than
the main army without a rule for it; it may come with another party still on the field.
