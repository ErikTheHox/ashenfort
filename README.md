# Ashenfort

**The end of the world, and a town.** A top-down, extremely pixelated, gritty city builder
written in Rust. Build a town, wall it, raise an army and hold the line against the dead. When
the town gets too big to handle, let the villagers loose to build it themselves.

![The game: a town in autumn, the interface over it](dokumentation/readme/play.png)

| | | |
|---|---|---|
| ![The town in autumn](dokumentation/readme/autumn.png) | ![The dead before the wall](dokumentation/readme/horde.png) | ![A night attack, houses burning](dokumentation/readme/night-attack.png) |

- **Let the villagers loose.** The town is yours to build. When it gets too big to handle,
  build a town planner: inside its area the villagers found the houses, farms, workshops and
  stores they need, while newcomers arrive in waves.
- **You defend it.** Walls drawn as lines across the map, gatehouses where roads cross them,
  towers, garrisons, companies of swordsmen and bowmen up on the walkways.
- **The dead come in waves** - skeletons, giants that break walls, more of them every time.
- **A world that lives.** Seasons, weather, night and firelight; goods are carried to where
  they are used and nothing teleports; a new map every game (fjords, highlands, lakes, plains).
- **It uses the whole machine.** The world is drawn on the CPU across every core, and the town
  is meant to grow until the machine is the limit.

Status: in development, playable. The newest release is on [ashenfort.com](https://ashenfort.com)
to download (Windows and Linux, x64 and ARM64) and to try in a browser - or build it (below).
The rules of the world are in [`dokumentation/gameplay.md`](dokumentation/gameplay.md).

## Supported systems and builds

| Build | Rust target | State |
|---|---|---|
| Windows x64 | `x86_64-pc-windows-msvc` | The main target: where the game is played |
| Windows ARM64 | `aarch64-pc-windows-msvc` | Builds and runs |
| Linux x64 | `x86_64-unknown-linux-gnu` | Builds and runs; where most of it is written (WSL, Ubuntu) |
| Linux ARM64 | `aarch64-unknown-linux-gnu` | Builds and runs (WSL on ARM) |
| macOS | - | Not tried |
| Browser (WebAssembly) | `wasm32-unknown-unknown` | A demo: one thread, the small map, one save kept by the browser; the sound fetched as it plays (`tools/build.sh web`) |

To run it: a 64-bit Windows 10 or 11, or a Linux with ALSA sound. The more cores the better;
the largest map a new game offers (8,192 x 8,192 px) takes about 350 MB of memory. The graphics card only puts
the finished picture on screen.

Each build is **one file**: the art and the sound are built into it.

## AI first

This project was built entirely with **[Claude Code](https://claude.com/claude-code)**. The
author of this repository has never written a single line of Rust in his life - but has more
than ten years of experience as a developer. Every prompt is kept, and what it cost
([How it is made](#how-it-is-made)).

## Building

You need **Rust, stable, 1.88 or later** (from [rustup](https://rustup.rs)).

### Linux, or WSL on Windows (Ubuntu)

```
sudo apt-get install -y build-essential pkg-config libasound2-dev
cargo run --release
```

`libasound2-dev` is for the sound. In WSL the game opens in a window of its own; it is meant
to be played from the Windows build, though.

### Windows

- **From WSL or Linux (how it is done here):** `cargo install --locked cargo-xwin`, then
  `tools/build.sh windows-x64` (or `windows-arm64`). Nothing from Visual Studio is needed:
  `cargo-xwin` fetches Microsoft's libraries by itself the first time. Start the `.exe` in
  `dist/` from Explorer.
- **On Windows itself:** install Rust with the MSVC toolchain and the *Desktop development with
  C++* part of the Visual Studio Build Tools, then `cargo run --release`.

### Every build at once

```
tools/build.sh            # every build this machine can make, into dist/
tools/build.sh --list     # what there is, and what this machine can make
```

| Made by | Windows x64 | Windows ARM64 | Linux x64 | Linux ARM64 |
|---|---|---|---|---|
| `tools/build.sh` on an x64 Linux or WSL | yes | yes | yes | - |
| `tools/build.sh` on an ARM64 Linux or WSL | yes | yes | - | yes |
| GitHub Actions ([`build.yml`](.github/workflows/build.yml)) | yes | yes | yes | yes |

`tools/build.sh web` (after `rustup target add wasm32-unknown-unknown`) builds the browser
demo into `dist/web/`, on any machine.

The files land in `dist/` as `ashenfort-VERSION-BUILD[.exe]`. On GitHub, *Actions > Build > Run
workflow* makes all four, each on a machine of its own kind; pushing a tag `v...` also attaches
them to a release.

**WSL with the repository on a Windows drive** (`/mnt/c/...`): keep cargo's build folder on the
Linux disk - the Windows drive is slow from WSL and has crashed the compiler. `tools/build.sh`
does so by itself; for plain `cargo`, add a git-ignored `.cargo/config.toml`:

```toml
[build]
target-dir = "/home/<you>/.cache/cargo-target/ashenfort"
```

## Running

```
ashenfort                      # the game: title menu, new game, load
ashenfort --seed 7             # that map every game (else a new one each time)
ashenfort --map fjord          # a kind of map: fjord, highlands, lakes, plains
ashenfort --layout valley      # how its mountains stand: valley, passes, open
```

Saves and settings are kept in `%APPDATA%\Ashenfort` on Windows, elsewhere in
`$XDG_DATA_HOME/ashenfort` or `~/.local/share/ashenfort`. Controls, options and everything
else: [`dokumentation/running.md`](dokumentation/running.md).

### Without a window

The game draws itself with no window, which is how changes are looked at and how the pictures
on this page were made:

```
ashenfort --headless --scenario ui --size 2048 --out shots    # PNGs of the interface
ashenfort --headless --scenario promo --out shots/promo       # the website's pictures (and this page's)
```

The scenarios are listed in [`running.md`](dokumentation/running.md), *Headless scenarios*.

### Tests

```
cargo test --release
```

## Environment variables

**None is needed to build or to play.** Two keys are read if set, by the tools that make new
art and sound - what they made is in the repository:

| Variable | Read by | For |
|---|---|---|
| `PIXELLAB_SECRET` | `tools/pixellab.py` | Making new art with PixelLab |
| `STABILITY_API_KEY` | `tools/stability.py` | Making new sound with Stability AI's Stable Audio (it also needs `ffmpeg` and `c2patool`) |

## What it is made with

| | |
|---|---|
| Language | Rust, edition 2024. No game engine and no ECS |
| Window and input | [macroquad](https://macroquad.rs) - in `src/app.rs` only; it puts the finished frame on screen |
| Drawing | The game's own CPU renderer (`src/render/`): pixel layers composed across all cores with [rayon](https://github.com/rayon-rs/rayon), then enlarged with hard pixel edges |
| Simulation | The game's own, deterministic, 20 ticks a second (`src/sim/`): flow-field pathing; the same game from the same seed on every machine |
| Sound | [kira](https://github.com/tesselode/kira) over cpal (WASAPI on Windows, ALSA on Linux), Ogg Vorbis; in a browser the page's own Web Audio |
| Saves | serde, written as CBOR ([ciborium](https://github.com/enarx/ciborium)) and deflated ([flate2](https://github.com/rust-lang/flate2-rs)) |
| Pictures | [image](https://github.com/image-rs/image) (PNG) |
| Art and sound | Generated by machines: the art with [PixelLab](https://www.pixellab.ai), the sound and the music with Stability AI's [Stable Audio](https://stability.ai/stable-audio) - once, by the scripts in `tools/`, and committed. Every sound has its Content Credentials beside it (`.c2pa`) |
| Tools | Python 3 (`tools/`, `token-usage.py`), ffmpeg, c2patool, cargo-xwin, the GitHub CLI |

### Recommended tools

| Tool | For |
|---|---|
| [Claude Code](https://claude.com/claude-code) | The agent that does everything: the code, the builds and tests, the art and sound through their tools, the pull requests |
| [rustup](https://rustup.rs) | Rust, and the targets for the other builds |
| [cargo-xwin](https://github.com/rust-cross/cargo-xwin) | The Windows builds from Linux or WSL |
| `build-essential`, `pkg-config`, `libasound2-dev` | Building on Linux |
| Python 3, with Pillow | The art and sound tools, the token count |
| ffmpeg | The sound tools; later the trailer |
| Xvfb, xdotool, ImageMagick | Running the real window on a machine with no screen |
| git and [gh](https://cli.github.com) | Branches and pull requests |
| An editor with rust-analyzer | - |

Setting up a new machine, line by line: [`running.md`](dokumentation/running.md), *Setting up
a machine*.

## Where things are

```
src/main.rs         arguments: the window, or --headless
src/app.rs          the window (the only code that touches macroquad)
src/sim/            the game: villagers, buildings, hauling, war, pathing
src/world.rs        the map: pixel layers and map generation
src/render/         the renderer
src/ui.rs, src/ui/  the interface and the menus
src/headless.rs     the scenarios that run without a window
src/config.rs       every number that can be tuned
assets/             art and sound, built into the program
tests/              the tests
tools/              build.sh, and the art and sound scripts
dokumentation/      the documentation
```

The website is in a repository of its own, `ashenfort-site`, beside this one.

Start at [`dokumentation/README.md`](dokumentation/README.md):
[the rules of the world](dokumentation/gameplay.md),
[how the code works](dokumentation/architecture.md),
[running and testing](dokumentation/running.md), and the plans.

## How it is made

The whole game is written with [Claude Code](https://claude.com/claude-code), by prompting:
every prompt is kept in [`chat-history.txt`](chat-history.txt), the tokens it took are counted
in [`token-usage.md`](token-usage.md), and the notes the agents work by are in
[`CLAUDE.md`](CLAUDE.md). Until 2026-11-28 the game was called *Final Defense*, and the older
prompts call it that.

## Licence

Ashenfort's code, its art and its sound are free and open source under the **MIT licence**
([`LICENSE`](LICENSE)): do what you want with them.

- **The art, the sound and the music were generated by machines** (PixelLab; Stability AI's
  Stable Audio), none of it drawn, played or recorded by people. What their makers' terms ask
  is in [`ASSETS.md`](ASSETS.md): keep each sound's `.c2pa` file (its Content Credentials) with
  it, do not pass the sound off as people's work, and train no models on either.
- The game is built on open-source Rust crates, each under its own licence:
  [`THIRD-PARTY.md`](THIRD-PARTY.md).
