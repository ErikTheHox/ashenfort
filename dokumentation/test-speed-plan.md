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
