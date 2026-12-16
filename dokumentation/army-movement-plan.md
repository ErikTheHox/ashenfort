# Army movement: responsive moves and FALL BACK (plan, 2026-12-16)

The owner: moving an army back "feels stuttery"; "When I move, I want it
to move." Not realistic, a good feel, for groups of 10-20 soldiers.

## Why it stutters (src/sim/war.rs)
- A company's way is remade only every 10th tick; soldiers walk an old
  path up to 20 ticks before replanning (`advance`, `go_to`).
- Sent behind itself, a company turns to face the way it goes: every place
  in its formation swaps sides, the front rank walks through the back.
- Its facing follows each 8-way step of its field: the block swings at bends.
- Struck on the march it fights back for FIGHT_BACK_TICKS, blades chasing.
- Bowmen halt to shoot (`halts_to_shoot`) on the player's moves too.

## Chosen (the owner's answers)
1. Fix the feel: a move acts the same tick; a short move behind is a step
   back, still facing the enemy, a little slower, no shuffle; the facing
   turns smoothly; a plain move is not interrupted (Ctrl-move still fights).
2. A FALL BACK order: the picked companies break off, run faster to the
   spot and form up there; they take less damage while they run.
