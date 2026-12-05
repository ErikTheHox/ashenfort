# The battle music fades when the enemy disengages (2026-12-05)

The owner, 2026-12-05: "when enemies disengage make the battle music stop lets fade it out over
like 5s".

**Status: built (2026-12-05).**

**The owner's answers (2026-12-05).** Asked what counts as "disengaged": **no blows for 5 s**
(as recommended; against the dead further away, or only a shorter fade) - the battle is the
fighting: the dead striking people, soldiers or buildings, or hit by soldiers, towers or
arrows; 5 s after the last blow the battle music fades out over 5 s, the dead near or not. And
it **starts on the first blow** (as recommended; against on approach as now): the threat's
tunes while the dead march in and muster.

**Till now** (`Game::war`, `audio.rs`): the battle's tunes while any of the dead were within
300 world pixels of any building or soldier (some a screen across - a raid halted to muster
short of the town too); 8 s of fade once none were.

## Built

- `Game::last_blow` (`sim/mod.rs`, not saved): the tick of the last blow between the dead and
  the town. Set in `strike_dead` (`sim/war.rs`: every blow on the dead - soldiers' blades, arrows
  and bolts, shells and their fire, traps, the thunder) and in the dead's step (`sim/dead.rs`: one of them striking a villager, a
  soldier, a cart or a building - its `wait` begun anew; not a necromancer's raising).
- `Game::battle` (`sim/dead.rs`): `Battle` while the last blow is under `BATTLE_LULL` (5 s of
  game time, `config.rs`) old, `Threat` while there are dead on the map, else `Calm`. The music
  asks it once a second (`audio.rs`) instead of `Game::war(300.0)`, which stays the town's
  alarm's.
- `BATTLE_FADE` 8 s to 5 s: the battle's tune fades out over it as soon as the battle is over;
  the threat's or the town's come 20 s after (`WAR_COOL`, as before). A blow meanwhile brings
  the battle's tune back at once.
- Test: `the_battle_is_its_blows` (`tests/sim.rs`): the dead close to the hall striking no one
  a threat; a blow on a villager a battle; still a battle `BATTLE_LULL` - 1 ticks after the last
  blow, a threat at `BATTLE_LULL`.
