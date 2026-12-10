# A faster test run (plan)

Status: started 2026-12-07 at the owner's ask ("look into the test suit, how can we improve
performance of the test for ashenfort?").

## Measured (2026-12-07, this VM, 4 cores, `main` at f6d33a6f)

- Building every test binary from nothing: 70 s; after one changed file in `src/sim/`: 59 s.
- Running them (`cargo test --release`): **543 s**, 705 tests, all passing.
  - `tests/sim.rs`: 224 s, every core busy (its 430 tests' times summed, over 4).
  - The other 37 binaries, one after another: 319 s, mostly waiting on one long test each
    (`land` 58 s, `blocks` 53 s, `audit_proofs` 36 s, `old_roads` 29 s, `roads` 19 s), each
    using about 2 of the 4 cores.
  - The ten slowest tests are a quarter of all test time.

## The owner's choices (2026-12-07)

1. **cargo-nextest**: every binary's tests in one pool across the cores. No code changes;
   `cargo test --release` still works.
2. **The heaviest tests do less:**
   - `every_ore_on_the_home_hills` (`tests/land.rs`, 58 s): one seed per map size.
   - `the_villagers_build_their_houses_in_blocks` (`tests/blocks.rs`, 53 s): fewer towns, fewer
     days.
   - `hunters_and_foragers_share_their_woods` (`tests/sim.rs`, 52 s): fewer runs, and what else
     makes it cheaper.
   - `households_have_children` (`tests/sim.rs`, 50 s): one year instead of two, and what else
     makes it cheaper.

Each still checks what it checked; the run measured again at the end.

## The tests made lighter (2026-12-07)

Measured alone on this VM before and after (one test at a time, every core free):

| Test | Before | After | What changed |
|---|---|---|---|
| `every_ore_on_the_home_hills` | 58 s | 15 s | seeds 1, 5 and 7 (one a size: lake land, plains, the fjord coast, as before) for 1-4, 5-6 and 7 |
| `the_villagers_build_their_houses_in_blocks` | 53 s | 24 s | two towns of seven days for three of ten; at least 40 houses for 60. On every pair of seeds 1 to 6 at seven days: at least 86% in blocks (80% asked), 60% in rows (50%), 53% back to back (25%) |
| `hunters_and_foragers_share_their_woods` | about 41 s | 9 s | the hunters and the foragers in one town (three runs for six), on a map 1,024 across for 2,048. One hut, three and one in the open: hunters 94, 96 and 0 (apart on 1,024: 95, 98 and 0; on 2,048: 81, 99 and 0), foragers 118, 238 and 0 (120, 254 and 0; 122, 248 and 0) |
| `households_have_children` | 12 s | 4 s | a year for two: four born, the first in its first four days and grown by the end. The second year cost twice the first (newcomers: 60 villagers to 548); holding newcomers off would save only a quarter more |

## The run after (2026-12-07, this VM)

| | Wall | |
|---|---|---|
| `cargo test --release`, before | 543 s | |
| `cargo test --release`, the four tests lighter | 478 s | -12% |
| `cargo nextest run --release`, the four tests lighter | **352 s** | -35%; 714 tests, all passing |

Under nextest `walkers_are_moved_ahead_on_all_cores` failed at first: it asks the walking on all
cores to be 1.25 times as fast as each in turn, and with other tests beside it on the cores it
was 1.24. `.config/nextest.toml` gives it the machine to itself (`threads-required`). The suite's
other timed tests (`tests/npc_speed.rs`) set two ways side by side on one thread, which load
slows alike; they pass beside others.

On many cores the gain is larger: one file after another, most of the run was the long tests of
the smaller files on two cores or so each, while nextest runs them side by side.
