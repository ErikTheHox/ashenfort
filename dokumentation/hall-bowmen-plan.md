# Bowmen at the town hall, and the town's first arms (the owner, 2026-12-07)

The owner: "lets make the player start with 2 militia and 2 bowmen. bowmen can be hiered like in
the town hall as well. give the town a full set for 4 miltia and 4 bowmen on the start."

Answers (recommended taken each time):

- The kit is on top of the four who start armed.
- A full set: arms and arrows - 4 wooden spears, 4 wooden shields, 4 bows and 12 sheaves of
  wooden arrows (a quiver of `ARROWS_CARRIED` = 60 each) in the hall's stores from the start.
- The two starting bowmen carry a full quiver of wooden arrows.

## Plan

Done 2026-12-07 (all six). Also, asked and answered "Reserve like militia (Recommended)": the
arrowsmith keeps bows for one company (10) at the hall while it has places free, as the
woodwright does for the militia - else the villagers took the four bows within minutes - and is
founded once bowmen are called for at the hall. Bows only, not their arrows: three quivers each
put 110 wood on every young town's plan (`war_inputs`), and `a_min_target_puts_the_makers_back_to_work`
failed; the villagers take arrows only with a bow of their own.

1. `config.rs`: `START_MILITIA` 2, a new `START_BOWMEN` 2, and the starting arms.
2. `war::arms_of`: the town hall raises bowmen as well as militia.
3. `found_town`: a company of militia and one of bowmen, both raised at once and out; the bowmen
   with full quivers of wooden arrows.
4. The hall keeps nothing, so its bowmen fill their quivers from the yards, as its militia take
   their leather there (`better_kits`).
5. The starting arms put in the hall's stores with the rest of the settlers' goods.
6. Tests: `tests/start.rs` (2 + 2, two companies, the arms in store), a bowman hired at the hall
   gets a bow and arrows. Docs: `gameplay.md`, `military.md`.
