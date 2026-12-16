# Army movement: responsive moves and FALL BACK (plan, 2026-12-16)

The owner: moving an army back "feels stuttery"; "When I move, I want it
to move." Not realistic, a good feel, for groups of 10-20 soldiers.

## Why it stutters (src/sim/war.rs)
- A company's way is remade only every 10th tick; soldiers walk an old
  path up to 20 ticks before replanning (`advance`, `go_to`).
- Sent behind itself, a company turns to face the way it goes: every place
  in its formation swaps sides, the front rank walks through the back.
- In a fight it faces the nearest one of the dead, so it wheels whenever
  another becomes nearest - a flanker turns the whole line, even 90 degrees
  off the mass of them.
- A bowman who moved more than half a step that tick does not shoot: as
  the line wheels, its bowmen walk to their new places instead.
- Struck on the march it fights back for FIGHT_BACK_TICKS, blades chasing.
- Bowmen halt to shoot (`halts_to_shoot`) on the player's moves too.

## Chosen (the owner's answers)
1. Fix the feel: a move acts the same tick; a short move behind is a step
   back, still facing the enemy, a little slower, no shuffle; the facing
   turns only when it must; a move back (a step back or a FALL BACK) never
   stops to fight back or for its bows; a forward march still fights back
   when struck (the owner, 2026-12-05).
2. A FALL BACK order, Alt with the right click (or the FALL BACK plank,
   then a click): the picked companies break off, run faster to the spot
   and form up there facing the way they came; they take less damage while
   they run.
3. Bowmen in a fight: the company faces the middle of the dead near it,
   turning only when they are well off to the side; a bowman with one of
   the dead in reach stands where he is and shoots, out of formation, unless
   he is far from his place.

## Built (2026-12-16)
- As planned, but a long move back keeps the ranks as well: its soldiers
  turn and walk, the formation keeps the way it faced, and faces the dead
  again there - no turning about at either end, nobody walking through
  anybody. Details in [military](military.md) (*A move back*, *FALL BACK*,
  *Facing in a fight*). Not built: groups pacing to arrive together, and a
  staged (leapfrog) fall back.
