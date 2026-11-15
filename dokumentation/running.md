# Running

## Build and play

| Where | Command |
|---|---|
| Windows (the real target) | `cargo xwin build --release --target x86_64-pc-windows-msvc`, then run the `.exe` |
| WSL window (development) | `cargo run --release` |

The Windows `.exe` lands in the cargo target directory under
`x86_64-pc-windows-msvc/release/final-defense.exe`. Copy it to `dist/` (git-ignored) to start it
from Explorer at `F:\dev\final-defense\dist\final-defense.exe`.

WSL on the development machine has only a software GPU. The game still runs there at 60 fps
because the picture is drawn on the CPU, but Windows is where it should be played.

Options: `--seed N` (default 1) picks the map, `--size PIXELS` the map edge (default 4096).

### Build output location

The repository sits on a Windows drive, which is slow from WSL. Put cargo's output on the Linux
side with a local, git-ignored `.cargo/config.toml`:

```toml
[build]
target-dir = "/home/<you>/.cache/cargo-target/final-defense"
```

## Controls

| Input | Action |
|---|---|
| `W` `A` `S` `D`, arrows, right-drag | Move the view |
| Mouse wheel | Zoom (1:1 out to 1:8) |
| `T` `H` `F` `P` | Mark a town hall, house, farm, fire pit |
| `X` | Remove a building or site |
| `Q` `E` | Turn the building being placed |
| `R` | Let it face the town hall again |
| Left click | Mark the site (the tool stays active) |
| Right click, `Esc` | Put the tool away |
| `Space` | Pause |
| `1` `2` `3` `4` | Speed ×1, ×2, ×4, ×8 |
| `F1` | Help |
| `F2` | Pixel size |
| `F11` | Fullscreen |

Start by marking the town hall. Six settlers arrive and build it. From then on they found
houses, farms and fire pits themselves when they need them; anything you mark is built first.

## Headless scenarios

`final-defense --headless --scenario NAME [--ticks N] [--out DIR] [--seed N] [--size N]`
runs without a window and writes PNG screenshots (default directory `shots/`).

| Scenario | What it does |
|---|---|
| `map` | The generated map at every zoom and in every season |
| `village` | Marks out a small town and follows it for a year (or `--ticks`) |
| `settle` | Marks only the town hall: everything else is built by the villagers |
| `look` | The village at chosen moments: noon, dusk, night, each season |
| `bench` | A ready-made town of about 10,000; prints tick and frame times |

`final-defense --selftest FILE.png` opens the window, runs for 240 frames, saves what is on
screen and quits. It proves the window path works on a given machine.

## Tests

`cargo test` runs five integration tests (`tests/sim.rs`):

1. Foot traffic wears an unbroken, narrow path.
2. Wheat spreads only within reach and gives way to a building.
3. Routes go around buildings; a newcomer reaches the town hall.
4. Villagers build what is marked, and found a house and a farm on their own.
5. The same seed and actions give the same world.

## Measured performance

Development machine (24 threads), `--scenario bench`, 10,185 villagers, paced at speed ×8:

| | |
|---|---|
| Simulation tick | mean 1.0 ms, 99th percentile 5 ms, worst 25 ms |
| Needed at ×8 and 60 fps | 2.7 ticks per frame |
| Frame at 480×270 | 5–8 ms depending on zoom (smoke is the largest part) |
