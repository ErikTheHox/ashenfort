# The battle music fades when the enemy disengages (2026-12-05)

The owner, 2026-12-05: "when enemies disengage make the battle music stop lets fade it out over
like 5s".

**Status: being worked on.**

To do:

1. Read how the battle music starts and stops now (`audio.rs`), and what "the enemy
   disengages" is in the game: no fighting any more, the dead gone from sight or turned back.
2. When it is over, fade the battle music out over 5 seconds, then stop it.
3. A test of the rule that ends it; the docs (`audio-plan.md`, `architecture.md`).
