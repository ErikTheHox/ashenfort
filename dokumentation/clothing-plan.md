# Clothing (plan)

Status: plan, 2026-11-19, with the owner's choices (end of this file). Phase 1 (clothes and the
weaver) built 2026-11-19: the goods Wool and Clothes, the weaver, villagers fetching and wearing
clothes, the winter pace and the extra cold, founding; newcomers arrive dressed (a set good for
`CLOTHES_DAYS`), so the first winter does not catch everyone at once. Phase 2 (the sheep farm)
built 2026-11-19: lambs a lamb for every three head (four would not fill the pen in one spring),
shearing over the first days of summer as the shed has room (it holds 15), the farms' sheep gone,
wool spun in winter when there is no hemp. Phase 3 (leather coats) built 2026-11-19: armour first,
then coats while people go without; a coat taken before clothes, three years, a cold off each
cold night; villagers found a leatherworker for coats too (wool, hides or leather, people going
without). Phase 4 (art) done 2026-11-19: the wool, clothes and coats icons and the weaver's and
sheep farm's menu pictures generated with PixelLab, replacing the stand-ins. Changed 2026-11-30
(the owner's): coats are the weaver's - 2 yarn and a unit of leather, coats first, coats and
clothes to one aim - and the leatherworker makes armour only (`gameplay.md`).

## The owner's ask (2026-11-19)

> Cloth will during the winter make the npc move in full spead, if not dressed, then they get a
> cold debuff, and loses some movment speed. they will also die faster if their hose is colder.
> so lets make the weaver start working, and add leather coats with woul. Lets also make a
> dedicated sheep farm. plan what we need for this. coloring the npc is not realy needed.

## What there is

- **Hemp** is a farm crop: while food is not short, up to a third of the farms grow hemp or hops.
- **Yarn:** in winter the farmers spin hemp from the stores into yarn in the barn (a unit every
  `SPIN_TICKS`, 240) and carry it to a store. Nothing uses it. (Since 2026-11-29 the spinner
  spins wool and hemp all year, and the farmers no longer do: `gameplay.md`.)
- **Sheep** are one of a farm's animals (`SHEEP`, on the poorest land): milk and meat, no wool.
- **Leather:** the tannery tans hides (3 hides + 1 wood -> 3 leather); the leatherworker makes
  leather armour from 2 leather, for bowmen.
- **Cold:** each winter night a villager gains cold where they sleep - 3 without a home
  (`COLD_HOMELESS`), 1 in a house with no heat (`COLD_UNHEATED`), none in a heated house, a tent,
  the hall or a tavern - and freezes at 10 (`COLD_LIMIT`; 5 for children and the old). Clothes
  play no part.
- **Walking speed** depends on the ground, the paths, deep snow (`SNOW_PACE`, 0.7) and a horse
  cart. Nothing about the walker.
- Villagers' colours show their trade; the owner does not want clothes shown.

## What to build

### Goods (appended to `Cargo`)

| Good | Made by | From | Used for |
|---|---|---|---|
| Wool | Sheep farm, at shearing | the flock | coats; spun into yarn (if chosen) |
| Clothes | Weaver | 2 yarn | worn: warm enough to keep full speed in winter |
| Coat | Leatherworker | 2 leather + 1 wool | worn: as clothes, and warmer at night (if chosen) |

Each needs its place in the top bar, its icon (PixelLab; a stand-in and an `art-todo.md` entry
on the VM, which has no key) and its rows in every `[_; GOODS]` table.

### Buildings

- **Weaver (new).** A cottage with a loom in a lean-to, 2 workers. 2 yarn -> 1 set of clothes.
  Works while the stores hold fewer clothes than the people without warm clothing for the
  coming winter, plus a small reserve. Villagers found one once yarn is in store and people
  are going without, in the industry quarter.
- **Sheep farm (new).** A fold and a shearing shed, and a large fenced pasture behind (like the
  horse farm's pen), on poor land outside the town. A flock that grows to its size with lambs
  each spring; shorn in early summer for wool by the head; old ewes slaughtered in autumn for
  meat and hides. 2 workers. Villagers found one when wool is short.
- **Leatherworker.** Also makes coats (2 leather + 1 wool), while people go without; armour
  first while a garrison wants it.

### Villagers dressed

- Each villager - children too - wears nothing warm, clothes or a coat (`Npc::wear`), until it
  wears out: clothes after 2 years, a coat after 3 (`Npc::worn_out`, a day).
- From autumn, a villager with nothing warm, or with it wearing out before spring, goes for some
  on the way home of an evening, as for fuel: a coat if a store has one, else clothes. No
  household stock.
- **In winter, with nothing warm:**
  - walking outdoors at `COLD_PACE` (0.8) - "cold" in the villager's note;
  - each cold night (no heat at home, or no home) one more cold than now: 2 in an unheated
    house, 4 without a home - so they freeze sooner.
- **Dressed:** full speed; cold as now. **In a coat:** full speed, and one less cold a night
  than now (0 in an unheated house, 2 without a home), if coats are to be warmer.
- The house card and the town screen show how many go without for the winter.

### Soldiers

Soldiers in the field in winter are left out of this first round (they have camps and fires).

## Phases (one PR each; tests, docs, screenshots)

1. **Clothes and the weaver.** The goods Clothes (and Wool, so the tables change once); the
   weaver; villagers fetching and wearing clothes; the winter pace and the extra cold; the
   villagers founding a weaver. Test: undressed walk slower in winter and gain more cold;
   dressed walk at full speed; the weaver turns yarn into clothes and the village gets dressed.
2. **The sheep farm.** The building, its pen and flock, shearing, lambs, slaughter; wool to the
   stores (and to the spinners, if chosen); the farm's own sheep pasture as decided; founding.
   Test: a sheep farm shears wool in summer and keeps its flock.
3. **Leather coats.** The coat good; the leatherworker's choice between armour and coats; coats
   worn and their warmth. Test: coats made from leather and wool, worn first, warmer at night.
4. **Art.** Goods icons and the two buildings' menu pictures (PixelLab), or stand-ins listed in
   `art-todo.md`.

## Questions (recommended answers first)

1. **Who makes the clothes?** Recommended: the weaver, straight from yarn (one building).
   Or: the weaver makes cloth and a tailor sews it (two buildings, one more good).
2. **What does a coat do beyond clothes?** Recommended: also warmer at night (one less cold).
   Or: the same as clothes, only longer lasting.
3. **The farm's own sheep.** Recommended: they go - sheep only at the new sheep farm (farms on
   poor land keep cattle or grow potatoes). Or: farms keep sheep too, without wool.
4. **Wool's uses.** Recommended: coats, and spun into yarn in winter like hemp. Or: coats only.

Numbers to start from (to be tuned): clothes 2 yarn, coat 2 leather + 1 wool, `COLD_PACE` 0.8,
one cold more a night undressed, clothes 2 years, coats 3 years, a flock of 16 shorn for 1 wool
a head.

## The owner's answers (2026-11-19)

- **Clothes:** the weaver, straight from yarn.
- **Coats:** warmer at night too - one less cold a night than clothes.
- **The farm's own sheep:** they go; sheep only at the sheep farm.
- **Wool:** coats, and spun into yarn in winter like hemp.
- **Colours:** villagers are not shown dressed differently.
