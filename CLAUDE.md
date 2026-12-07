# Ashenfort - notes for Claude

A top-down, extremely pixelated, gritty end-of-the-world city builder in Rust. The owner plays it
on Windows; development runs in WSL on the owner's machine and on a Linux VM. The full
documentation is in `dokumentation/` (start at `dokumentation/README.md`).

## What the game is for (the owner, 2026-11-18)

The city builds itself; the player is the commander in chief who places the defences and raises
the army. The town must **grow faster than the player can follow** - large waves of newcomers,
sites marked and built by the villagers on their own - until defending it is all he can keep up
with. Walls and defences are therefore quick to place and reshape, at a massive scale. The game
**scales to the limit of the machine** (the owner's is a 24-thread PC; the agents' VMs have 4
cores - measure there, but build for many cores). If a figure in `config.rs` holds growth back,
say so.

**Lie wherever it cannot be seen.** Accuracy goes before frame rate: what is off screen or too
small to see when zoomed out may be worked out less often, in bulk, or as figures in a table, as
long as nothing on screen gives the trick away and outcomes stay right on average
(`dokumentation/performance-plan.md`).

## Working rules (the owner's)

- **Done means merged.** When an agent finishes a task it merges its branch into `main` and
  deletes the branch (local and remote) once nothing more is on it, so work always starts from a
  clean state.
- **Branches.** Never commit on `main`. Work on a feature branch, commit as soon as a change is
  done (the owner's `resetRepos` script wipes uncommitted work under `~/dev`). When a piece of
  work is done - tests pass, docs and logs updated - push, open the PR and merge it without
  waiting to be asked. Then delete branches, local and remote, that are merged and hold nothing
  more (check `gh pr list --state open` first: another session may be using one).
- **Every commit** includes the refreshed token count: run `python3 token-usage.py --agent NAME`
  right before committing and stage `token-usage.md` and `token-usage.csv`. NAME is the name
  the owner gave the agent when starting it (`main` if none was given; `--agent` may then be
  left out). On a merge conflict in the csv, join both sides' rows by id, keeping each row's
  `agent`, and rerun the script; on one in `token-usage.md`, take either side and rerun.
- **`chat-history.txt`** keeps the owner's prompts and answers, per session, oldest first, and at
  the end a dated list of merged PRs. Add new prompts verbatim (leave out keys, addresses and
  emails) and each merged PR.
- **Agents side by side.** The owner may run more than one agent on the project at once, each
  in its own session on its own branch.
  - **Token count:** each row of `token-usage.csv` carries the agent that counted it (the
    `agent` column, shown in the "By agent" table of `token-usage.md`). Run inside a session,
    the script counts only that session's own transcripts (by `CLAUDE_CODE_SESSION_ID`), so
    agents never write each other's rows. The rows are kept in one block per agent, `main`
    last, so two agents' commits add lines in different places of the file.
  - **Chat history:** each agent writes the owner's prompts to it under its own
    `== Session <first 8 characters of its session id> ==` heading, a new one placed just before
    the list of merged PRs, and adds its own PRs to that list. On a merge conflict there,
    keep both sides' lines, in time order.
  - **Branches and PRs:** never delete or merge another agent's branch or PR; check
    `gh pr list --state open` before deleting branches. Merge `main` into the branch before the
    PR when another agent has merged since.
- **Document behaviour** in `dokumentation/`: `gameplay.md` (rules of the world, building table,
  what villagers found), `architecture.md` (how the code works), `running.md` (controls, the
  headless scenarios, the test list), plans as `*-plan.md`. Update them in the same commit as the
  change. Screenshots go in a folder per topic with a README.
- **Ask before large changes**, with recommended answers first; then build in phases and commit
  each. Be direct and brief in replies.
- **Nothing visibly teleports.** On screen, villagers, carts, horses, boats and goods all travel;
  goods are carried to where they are used (`haul::supplies`). Check every change for jumps the
  player could see. Off screen anything may be shortened (see "Lie wherever it cannot be seen").
- **The owner's shell is WSL** (user `erik`, on his Windows PC). Give one command per message and say
  which machine it runs on. Never print or write tokens.
- **Commit with the owner's GitHub no-reply address and the name `Erik`**, never a real address
  or his surname (the repository is public; its history was written anew on 2026-11-28 to take
  the addresses, the surname, his old login and the old sound out). In a new clone: `git config
  user.email 26688043+ErikTheHox@users.noreply.github.com` and `git config user.name Erik`.
  Pull requests are numbered from 1 again since late that day; older numbers are those of the
  private `ashenfort-archive`. Never push from a clone made before it. The repository is
  public: before every push, nothing private in it (names of keys only, no addresses, no
  surname).
- **`main` takes pull requests only** (a GitHub ruleset: no push straight to it, no force-push,
  no deleting it), and GitHub's secret scanning refuses a push with a key in it. **A pull
  request from outside** (a fork; anyone's but the owner's agents') is the owner's to judge:
  never merge it, and never build or run its code on the owner's machines (a `build.rs` runs
  on a build) before he says so.

## Build, run, test

- A new Ubuntu or WSL machine: see `dokumentation/running.md`, *Setting up a machine* - in short
  `sudo NEEDRESTART_MODE=a apt-get install -y build-essential pkg-config libasound2-dev python3
  python3-pil git gh ffmpeg xvfb xdotool imagemagick` and Rust from rustup. Linux builds need
  `libasound2-dev` (the sound, `kira` over `cpal`); the Windows build does not.
- `cargo build --release`; `cargo nextest run --release` runs the tests, every file's in one
  pool across the cores (about 6 minutes on a 4-core VM; `cargo install --locked cargo-nextest`
  once; `.config/nextest.toml`). `cargo test --release` runs the same one file after another
  (about 8 minutes) - still the way for a test run by hand (`--test NAME -- --ignored`).
- Release builds: `tools/build.sh` (every build this machine can make, into `dist/`;
  `tools/build.sh windows-x64` for one; `--list` says what there is). The Windows builds need
  `cargo-xwin` (`cargo install --locked cargo-xwin`). GitHub builds all four - Windows and
  Linux, x64 and ARM64 - by `.github/workflows/build.yml` (`running.md`, *Release builds*).
- A release is a tag, `v` and `Cargo.toml`'s version (`git tag v0.2.0 origin/main && git push
  origin v0.2.0`): GitHub builds it, attaches the files to a release and puts them on
  ashenfort.com - downloads and demo (`running.md`, *Making a release*). Tag only when the
  owner asks for a release.
- **Release notes** (the owner, 2026-11-30): with every new tag, write the release's notes as a
  game update notice for players, not GitHub's generated list - `gh release create vX.Y.Z
  --verify-tag --title vX.Y.Z --notes-file NOTES.md` right after pushing the tag (or `gh release
  edit` on one already made). Go through everything merged since the last tag (`git log
  vPREV..vX.Y.Z --merges --format=%s%n%b`, the PRs' bodies, `chat-history.txt`) and pick out what
  changes in play; list it in order of how much it changes the game for the player, the biggest
  first. Say what the player will notice, in the game's words: never the code, never PR numbers,
  never who did what or "by @...". Leave out icon, picture and sound changes unless they are
  major, and fixes nobody could see.
- With the repository on a Windows drive under WSL (`/mnt/c/...`), cargo's build folder goes
  on the Linux disk (`running.md`, *Build output location*): there it has crashed the compiler.
- Look at changes, do not guess: `./target/release/ashenfort --headless --scenario NAME --out
  DIR` writes PNGs (scenarios: `map`, `ui`, `farms`, `carts`, `gallery`, `walls`, `market`, ...;
  see `running.md`). Use `--size 2048` for a quick `ui` run. Read the PNGs before calling a visual
  change done.
- `cargo fmt --check` is not clean on `main`; do not reformat unrelated code.

## Code map (short)

- `src/config.rs` every tunable number. `src/world.rs` pixel layers (ground, cover, canopy,
  wear) and map generation; `src/terrain.rs` height grid, erosion, drainage.
- `src/sim/` the game: `mod.rs` (Game, tick, placing, stores), `building.rs` (Kind, footprints
  as Parts, materials per pixel, `Pose`), `npc.rs` (villagers' states and work), `sweep.rs`
  (farm fields), `haul.rs` (what is carried where), `settle.rs` (what villagers found on their
  own), `war.rs`, `dead.rs` (the dead: raids, their fronts, each one's step), `tide.rs` (the
  land's height to the dead round the town: `horde-plan.md`), `lair.rs` (the dead asleep on the
  map), `trap.rs` (stakes and powder mines), `sight.rs` (the fog of war), `squares.rs` (points by square: who is near a place without a look over everyone),
  `nav.rs` (4 px cost grid and flow fields).
- `src/render/` compositor and passes; `src/ui.rs` and `src/ui/card.rs` the interface;
  `src/ui/menu.rs` the title, game, settings and key menus; `src/scene.rs` the title's scene; `src/ui/scroll.rs` the scrollbar; `src/ui/tools.rs` the debug tools (F8: the sound list `src/ui/sounds.rs`, COMMANDS, ENEMIES; the game's side `src/sim/debug.rs`, the peaceful town `running.md`); `src/save.rs` saves; `src/clock.rs` the time (a browser's too); `src/audio.rs` what is heard, played by a device - `src/audio_kira.rs` (Windows, Linux) or `src/audio_web.rs` (a browser: the page's Web Audio, `web/ashenfort.js`); `src/browser.rs` and `web/` the browser build;
  `src/settings.rs` settings and key bindings (`settings.txt`).
- A new building kind touches: `Kind` enum and `KINDS`, `name`, `parts`, `build_work`,
  `wood_cost`/`stone_cost`, `jobs`, `material`, `ui.rs` (menu, `kind_makes`,
  the card status line), a menu picture (`tools/building_icons.txt`, `assets/ui/buildings/`,
  `art::BUILDINGS`, at its place in the menu), `haul.rs` (`supplies`, `trades`), `settle.rs` if villagers found it,
  docs. A new good: `Cargo` (append at the end, with `Cargo::ALL` and its name), `GOODS`,
  `barn_takes`/`yard_takes` in `config.rs`, `Game` stock field and `stock`/`stock_mut`, a place in the top bar (`ui::TOP_*`),
  `render/art.rs` `GOODS` (and an icon PNG, see the PixelLab skill).
- **Black powder** (`config::BLACK_POWDER`, `dokumentation/black-powder-plan.md`): the sulphur
  mine and what follows from it are behind that one switch - a new kind of theirs goes into
  `Kind::black_powder`, a new good into `Cargo::black_powder`, so that off, none of it shows.
- **Magic** (`config::MAGIC`, on only with `BLACK_POWDER`; `dokumentation/magic-plan.md`): the
  same for its kinds and goods, `Kind::magic` and `Cargo::magic`; ask `in_game` whether a game
  has a kind or good under both switches.
- **The count** (`Game::count`, gameplay.md "The count", the owner's corner stone): what is
  made is counted - in the stores, where it was made, in hands and carts - until its user has
  it, and nothing leaves the count any other way. So: take a load in hand only with
  `Npc::take_up` / `take_load` (never assign `cargo` and `carry`); set goods down with
  `put_whole` or `put_over`, never drop what does not fit; show the player `count`, not
  `stock`. `tests/audit.rs` prints what VANISHED in a whole game.
- **The browser build** (`tools/build.sh web`, `architecture.md` *In a browser*): the game also
  runs on `wasm32`, where there is one thread, no clock and no files. In code the window runs,
  ask `clock` for the time (never `std::time::Instant::now` or `SystemTime::now`), spawn no
  thread without a `wasm32` way round it, and let what a page cannot do go by
  `config::IN_BROWSER`. Check with `cargo build --release --target wasm32-unknown-unknown`.
  The sound there is files beside the game that the page fetches (`audio/`): a new thing the
  sound device does needs doing in both `audio_kira.rs` and `audio_web.rs` (and the script).
- The sim is deterministic: no `sin`/`cos`/`atan2` in sim geometry that must match across
  machines; use `Game::unit` and plain arithmetic.
- Saves (`src/save.rs`) carry over from build to build (since 2026-11-24: `save::lenient` never
  refuses - a field a save has not got reads as zero, false, empty or None, one the game no
  longer has is passed over; `architecture.md`, *Saves*). So kinds and goods can still change
  freely, but a new saved field must make sense as zero in an old save (or be made anew when it
  is, as `dead::Muster::shaped`). New state in `Game` needs `serde` derives (the compiler says
  which); caches made again on loading get `#[serde(skip)]`.

## Art

UI art and goods icons are made with PixelLab: see `.claude/skills/pixellab/SKILL.md`. Images
still to be generated (stand-ins in the game today) are listed in `dokumentation/art-todo.md`.
Sounds and music are made with Stability AI's Stable Audio: `tools/stability.py` (the key in
`STABILITY_API_KEY`, never printed; it needs `ffmpeg` and `c2patool`), the lists in
`tools/sounds.txt` and `tools/music.txt`; `python3 tools/stability.py batch` (`tunes` for
music) makes those not made yet. Look at a new sound's levels and spectrogram (`ffmpeg`)
before committing it. **Every `NAME.ogg` is committed with the `NAME.c2pa` the tool writes
beside it** - Stability's Content Credentials, which its terms forbid dropping (`ASSETS.md`);
`python3 tools/stability.py check` reads them all. No sound from a service whose terms keep
its files out of a public repository (ElevenLabs: `dokumentation/audio-plan.md`, the last
section, lists which do and which do not).
