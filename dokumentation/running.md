# Running

## Setting up a machine (Ubuntu or WSL)

What an agent, or a new machine, needs before it can build, test and work on the game. Install
with `NEEDRESTART_MODE=a`: without it Ubuntu's needrestart can sit waiting for an answer after
an install, and a command run by an agent hangs.

| What | For | Install |
|---|---|---|
| Rust (stable) | everything | `curl --proto '=https' --tlsv1.2 -sSf https://sh.rustup.rs \| sh -s -- -y`; `cargo` is then in `~/.cargo/bin` (add it to `PATH` if a shell does not have it) |
| A C toolchain and pkg-config | building (some crates compile C) | `sudo NEEDRESTART_MODE=a apt-get install -y build-essential pkg-config` |
| ALSA headers | building on Linux: the sound (`kira` over `cpal`) | `sudo NEEDRESTART_MODE=a apt-get install -y libasound2-dev` |
| Python 3 (and Pillow) | `token-usage.py` before every commit and the art and sound tools; Pillow only for `tools/halve.py` | `sudo NEEDRESTART_MODE=a apt-get install -y python3 python3-pil` |
| git and the GitHub CLI | branches, PRs, merges | `sudo NEEDRESTART_MODE=a apt-get install -y git gh`, then `gh auth login` |
| ffmpeg | making sounds (`tools/stability.py`), looking at them | `sudo NEEDRESTART_MODE=a apt-get install -y ffmpeg` |
| c2patool | making sounds: it writes each sound's Content Credentials beside it (`.c2pa`), and `python3 tools/stability.py check` reads them | `cargo install --locked c2patool` (some minutes) |
| Xvfb, xdotool, ImageMagick | running the real window on a machine with no display (`--selftest`, menus clicked through) | `sudo NEEDRESTART_MODE=a apt-get install -y xvfb xdotool imagemagick` |

All at once:

```
sudo NEEDRESTART_MODE=a apt-get install -y build-essential pkg-config libasound2-dev python3 python3-pil git gh ffmpeg xvfb xdotool imagemagick
```

- **Keys** (only for making art and sound): `PIXELLAB_SECRET` and `ELEVENLABS_API_KEY`, each an
  `export` line in `~/.bashrc`, added by the owner. Never print them. An agent's shell may have
  been started before a key was added: load it with
  `eval "$(grep '^export ELEVENLABS_API_KEY=' ~/.bashrc)"`.
- **The Windows builds** are cross-built from Linux or WSL with `cargo-xwin`
  (`cargo install --locked cargo-xwin`, once; it fetches Microsoft's libraries by itself the
  first time it builds). They need none of the Linux packages above, and nothing from Visual
  Studio.
- Check a machine: `cargo build --release && cargo test --release` should pass.

## Build and play

| Where | Command |
|---|---|
| Windows (the real target) | `tools/build.sh windows-x64` (on a Windows on ARM: `windows-arm64`), then start the `.exe` in `dist/` |
| WSL window (development) | `cargo run --release` (Linux builds need `libasound2-dev` for the sound) |

### Release builds (`tools/build.sh`, since 2026-11-28)

The four builds - `windows-x64`, `windows-arm64`, `linux-x64`, `linux-arm64` - each one file,
the art and the sound built into it; and `web`, the game for a browser (below):

```
tools/build.sh                # every build this machine can make, into dist/
tools/build.sh windows-x64    # one or more, by name
tools/build.sh --list         # what there is, what this machine can make, and why not
```

- Each lands as `dist/ashenfort-VERSION-BUILD[.exe]` (`dist/` is git-ignored; the version is
  `Cargo.toml`'s): start the Windows one from Explorer, e.g.
  `F:\dev\ashenfort\dist\ashenfort-0.2.1-windows-x64.exe`.
- The two Windows builds are made on any Linux or WSL, whatever its processor (`cargo xwin
  build --release --locked --target x86_64-pc-windows-msvc`, or `aarch64-pc-windows-msvc`). The
  Linux build is made for the machine's own processor only: the other needs that processor's
  linker and ALSA.
- If cargo's build folder would be on a Windows drive seen from WSL, the script builds in
  `~/.cache/ashenfort/target` instead (*Build output location*, below).
- **`web`: the browser demo** (since 2026-11-28; `rustup target add wasm32-unknown-unknown`
  once): `tools/build.sh web` writes `dist/web/` - `ashenfort.wasm` (4.8 MB, 1.6 MB gzipped),
  the page that starts it (`web/index.html`, `web/ashenfort.js`), miniquad's loader
  (`gl.js`, from the cargo registry) and, since 2026-11-29, the sound as files of its own
  (`audio/sfx/`, `audio/music/`: 37 MB, each Ogg with its `.c2pa`), which the page fetches
  one after another once the game runs. One thread, the small map, no saves
  ([architecture.md](architecture.md), *In a browser*). A browser will not start it from a
  file: `python3 -m http.server -d dist/web 8000`, then `http://localhost:8000` (from WSL, a
  browser on the Windows side reaches it too). The page's address is the command line:
  `?seed=7&map=fjord`, `?town=100`. The website's copy is brought over by `tools/demo.sh` in
  its own repository.
- **GitHub builds all four** (`.github/workflows/build.yml`), each on a machine of its own
  kind, and checks that each runs (the `title` scenario): by hand from *Actions > Build > Run
  workflow* (`gh workflow run build.yml`), the files kept with the run as its artifacts; and on
  a tag `v...`, when they are also attached to a GitHub release of that name. Run by hand
  2026-11-28: all four built and ran, each in 2 to 6 minutes (Linux ARM64 the quickest, Windows
  x64 the slowest) - which also shows the game builds on Windows itself, with Microsoft's own
  tools.

### Making a release (since 2026-11-28)

A release is made by a **tag**, never by a merge: `main` takes many merges a day, and one run
of the builds is about 35 of GitHub's minutes (Windows counts double while the repository is
private).

```
git tag v0.2.0 origin/main
git push origin v0.2.0
```

1. **The tag is `Cargo.toml`'s version** (`v0.2.0` for `version = "0.2.0"`): raise the version
   in a pull request first. A tag that says otherwise stops the run before anything is built.
2. The *Build* workflow builds the four builds and the web build, checks that each of the four
   runs, and attaches them to a GitHub release of the tag's name:
   `ashenfort-0.2.1-windows-x64.exe`, `-windows-arm64.exe`, `-linux-x64`, `-linux-arm64` and
   `-web.tar.gz`.
3. Its last job, *To ashenfort.com*, writes the tag into the file `RELEASE` of the site's
   repository (`ErikTheHox/ashenfort-site`), by a pull request it merges at once. The site's
   own deploy then fetches the release's files into its image: the four builds under
   `ashenfort.com/download/`, behind the page's download buttons, and the web build as the
   demo at `ashenfort.com/play/`. About a quarter of an hour from the tag to the site.
4. **A trial:** a tag with a hyphen after the version (`v0.2.0-rc1`, the version still
   `0.2.0`) is built and released as a pre-release, its files named `ashenfort-0.2.0-rc1-...`,
   and is not put on the site.
5. **Never backwards:** the job leaves the site alone when it already names that tag or a
   newer one. To put an earlier release back, revert the pull request in the site's repository.

**The secret `RELEASE_TOKEN`** is needed by step 3 and by the site's fetch, and is set in both
repositories (Settings > Secrets and variables > Actions): a fine-grained token of the owner's
(GitHub > Settings > Developer settings > Fine-grained tokens), repositories `ashenfort` and
`ashenfort-site` only, permissions *Contents* and *Pull requests*, read and write. Without it
the release is still made and the last job fails, saying so; set it and run that job again.

Tried 2026-11-28 with the tag `v0.1.0-test1` (deleted since, with its release). **The first
release, `v0.1.0`, was made this way the same day:** tagged 20:57 UTC, all five built and
released by 21:04, on ashenfort.com at 21:05 - the four builds answering under `/download/`
as files to keep, the one fetched back with the release's checksum, the demo the release's.

**A town ready made** (since 2026-11-28): `ashenfort --town HOUSES [--size PIXELS] [--seed N]`
opens the window on a town of so many houses with work for its people (`ready_town`, as the
`bench` scenario's), no menu, the debug line on, and prints every five seconds how many frames
a second it showed and what a frame's work took (its ticks, its drawing). In a browser
(`?town=100`) the lines go to the page's console. Nothing is stored.

The game opens on a title menu, over a town of its own at dusk (since 2026-11-24, the
owner's; `src/scene.rs`), built out the same day ("a lot more built out", "more dynamic angles
for buildings and roads"): a road swinging across it, six lanes and more off the road at their
own angles, some sixty houses in rows turned along them, a tavern by a lake with its fishing
dock, the hall with its market, a mill, a smithy, bakeries, a brewery, a weaver, stores, sheep
and pigs in their pens, fire pits, watchtowers, a graveyard, a wood all round, and 180 villagers
about (the scene is run 110 s before it is shown: they are out from the first frame),
horse carts passing on the road - and half the time a thunderstorm, rain and far thunder,
never a strike. Since 2026-11-27 (the owner's "support 4k screens, so a slightly bigger
town") it fills a 3840 x 2160 screen: the lanes run on into a ring the 1920 x 1080 window never
shows - more houses, set back and turned each a little its own way, four farms with fields of
wheat, potatoes and hemp nearly ripe, a charcoal burner and a hunter in the wood - and on its
east side a stone wall from edge to edge, a gatehouse where the road goes through and a fire
inside it, the garrison by the gate and its company of twelve swordsmen up on the wall, walking
the walkway south of the gate from one post to the other every 40 s (`WATCH_*` in
`src/scene.rs`; their post is moved along the walkway: a `Move` would take them down the stair
and round by the town). The title shows
at most `TITLE_FRAME` (960 x 540) of it: a pixel size finer than fits that is made coarser there
(size 2 on a 4K screen shows as 4), so no setting shows the wood past the town's edge. It is heard as a town is, its fire crackling, with the tavern's tunes. Not a game:
nothing grows, no one comes, the dead never do. NEW GAME opens the new game page (since 2026-11-23): three rows (the dead's difficulty the third
till 2026-11-25, the first wave's day since 2026-11-28) of three, the one picked rimmed in gold, with a few lines on what is picked -

| Row | Picks | Opens on |
|---|---|---|
| MAP | VALLEY, PASSES, OPEN LAND (*Map layouts* in [gameplay.md](gameplay.md)) | VALLEY |
| SIZE | SMALL 4096, NORMAL 8192, LARGE 16384 px a side | NORMAL |
| FIRST WAVE | DEFAULT (mid-autumn of Y1), +6 DAYS (Y1 winter 3), +12 DAYS (Y2 spring 1): all the dead do comes that many days later (*The dead* in [military.md](military.md)) | DEFAULT |

- and START and BACK (`Esc` is BACK). START makes the world behind a loading screen (under 1 s,
about 4 s and about 13 s by size; the bar moves with the work and names the stage in hand), on
a new map every time, the town hall in hand to mark out (since 2026-11-26, the owner's: before,
`1` took it up), the start message over it until it stands or OK is clicked. The page keeps its picks while the window is open; the game over page's
NEW GAME opens it too. CONTINUE loads the
newer of the save and the autosave - its day and people under the button (since 2026-11-27) -
LOAD lists both with their day and people - and under them the **peaceful town**, while its file lies in the save folder (below) - QUIT closes it. Under QUIT the title menu shows the
longest a town has held on this machine (LONGEST HELD, from `scores.txt`), once one has fallen.
Loading a save takes about as long as a new game: the map is made again from its seed. SETTINGS
and KEY BINDINGS open the same pages as in the game menu (below, under Controls).

The game saves itself (`autosave.fd`) as each new day begins, at midnight, unless the settings
turn it off: about 0.2 s and 12 MB for a small village. `SAVE` in the game menu writes
`save.fd` and says so in a box, "GAME SAVED" with the day and the people, or "COULD NOT SAVE",
till `OK` (or `Enter` or `Esc`) goes back to the game menu (since 2026-11-21, the owner: unsure it
had saved). Saves are kept in `%APPDATA%\Ashenfort` on Windows, elsewhere in
`$XDG_DATA_HOME/ashenfort` or `~/.local/share/ashenfort`. A save made by another build
of the game loads (since 2026-11-24): what that build had and this one has not is left out -
buildings of kinds gone, and when the map maker has changed, buildings that no longer fit the map
made anew - and a notice says how many. Saves from before 2026-11-24 are listed as TOO OLD TO
LOAD. `tests/old_saves.rs` loads every save in `tests/saves/`, each written by an older build;
after a large change to what a save holds, add one of the game as it is now:
`AF_NAME=YYYY-MM-DD cargo test --release --test old_saves -- --ignored`.

**Carrying an old save over.** A save from just before the change of format - one written by
the last build that kept saves as bincode (commit `7c259a5`, layout `a623d9423c67bb30-map3`:
the owner's town of 660, 2026-11-24) - is carried over by that build itself, with
`tools/carry-old-saves.patch` laid on it: `git worktree add ../carry 7c259a5`, `git apply
tools/carry-old-saves.patch` there, build it (for Windows: `cargo xwin build --release --target
x86_64-pc-windows-msvc`), and run `final-defense --headless --scenario carry` (that build still has the game's old name, and keeps its saves in `FinalDefense`: copy what it has carried into `Ashenfort` by hand). It reads each of
the two slots' saves in the old format with the types that wrote it, and writes it again as the
format kept since (CBOR, the goods' arrays by the goods' names, as `save.rs` writes them),
which this build reads leniently; the old file is kept beside it as `save.old-format.fd`.
`FD_SAVE=in FD_OUT=out` carries one file to another. Checked on the owner's save: read back by
this build, every kind of building (how many, how many built, their goods, horses and people),
the villagers, the soldiers and their kit, the companies, walls, coin, graves, camps and sites
counted the same as in the build that wrote it. A save from an older layout than that cannot be
carried.

WSL on the development machine has only a software GPU. The game still runs there at 60 fps
because the picture is drawn on the CPU, but Windows is where it should be played.

Options: `--seed N` picks the map (without it, a new map every game; its number, layout and kind
show on the start message; the headless scenarios use map 1), `--size PIXELS` the map edge (default 16384;
the map takes several seconds to generate and up to about 1.1 GB of memory at that size),
`--map fjord|highlands|lakes|plains` a kind of map: the first seed from `--seed` (or the new
one) that makes that kind (with either, every new game in the window is on that seed), `--layout valley|passes|open` how its mountains stand (open land
unless asked for; *Map layouts* in [gameplay.md](gameplay.md)). (`--difficulty` is gone since
2026-11-25: one scaling for every game, *The dead* in [military.md](military.md).) `--size` and `--layout` are for the headless
scenarios and `--selftest`: in the window the new game page picks them. The kind and the seed are printed on start (`map: Lake land (seed 1)`).

### Build output location

The repository sits on a Windows drive, which is slow from WSL - and a build folder there has
crashed the compiler (rustc 1.100.1, 2026-11-27: `invalid enum variant tag while decoding`, on
reading back what it had just written). Put cargo's output on the Linux side with a local,
git-ignored `.cargo/config.toml`:

```toml
[build]
target-dir = "/home/<you>/.cache/cargo-target/ashenfort"
```

## Controls

| Input | Action |
|---|---|
| `W` `A` `S` `D`, arrows, right-drag | Move the view |
| Mouse wheel | Zoom - nothing else, but over a pinned card too tall for the screen, which it scrolls (since 2026-11-23). In to 2:1; out, each step shows twice the world across, drawn with as many pixels as the screen has: first 2, then 1 screen pixel to a world pixel, then 1:2, 1:4, 1:8 at one screen pixel each (the menus keep their size) |
| `Tab`, or click the town hall | The town screen: who does what, and the outlook (a click also opens the hall's goods). Its "WAR" line opens the war panel |
| Click a garrison | Its panel beside its store's card at the right, to the card's left (since 2026-11-28; at the top left before): each of the two windows has an X of its own and closes alone (since 2026-11-29; the garrison is let go with the second, and a click on it brings both back); `-` `+` set a new company's size five at a time (Shift ten, Ctrl twenty-five, both all the way), `HIRE` raises it; its companies (a click picks one out; the eye at the end of a company's row picks it out and takes the view to it, all the way in - since 2026-11-25); its rally point |
| Click a company's soldiers, or its flag | Picks it out: its soldiers marked, its order menu at the right, under the wave timer or left of the minimap and of any card open (since 2026-11-28; at the bottom left before) - `HOLD`, `GUARD`, `ATTACK`, `MOVE` (then click the map), `HOME`, `JOIN` (then click another company); `Esc` lets it go |
| Left drag on the map, Shift + drag or click, Ctrl + click | A box: picks every company with a soldier in it (Shift adds to those picked, Ctrl + click drops one; since 2026-11-26). With several picked the order menu's orders go to all |
| Click a warehouse or storage yard | Its goods, and what it gathers and sends away; click a good's line to change that. `Esc` closes it |
| Click a villager with a cart | Where it came from and where it is going, both marked; `Esc` lets it go |
| Click a house or a workplace | A thin white line to each grown-up who lives or works there; a second click or `Esc` clears it |
| Click a villager | Thin white lines to their home and their workplace; `Esc` clears them |
| A building picked from the build menu's list | In hand, and the list closes at once (since 2026-11-20); a build key still opens its tab |
| Build menu colours | Grey stone: locked, something must be built first (the tooltip says what). Wood with an orange name: the stores lack its wood or stone for now (since 2026-11-21) |
| Point at a building in the build menu, or place one | Every one of its kind on the map marked in green, sites too (since 2026-11-20; while placing since 2026-11-21) |
| The food in the top bar | The food in store, and in brackets the days it lasts at winter's rate (`739 (14D)`; `OK` if more is made than eaten; since 2026-11-21) |
| Point at the food in the top bar | Each food in store and yesterday's change; then how many days it lasts against the days till spring - red if it runs out before - and what is held, eaten a day and made a day in winter (`Game::food_outlook`, since 2026-11-21) |
| The left-hand buttons (since 2026-11-20) | Top to bottom: the town hall (since 2026-11-21: as a click on the hall - its card pinned with the town plan, and the town screen; again, both closed), the town screen (as `Tab`), statistics - every good in store, made yesterday and over the past year -, the war panel, help; lit gold while open. The town screen and the town plan open beside them, not over them |
| The minimap, in the bottom-right corner | The whole map (94 UI pixels square since 2026-11-20, 30% larger; the build tabs centre left of it; on a screen too narrow for one row, as a 1280x720 window, they wrap between the left-hand buttons and the minimap, each column as wide as its widest name, since 2026-11-23), drawn again every 40 ticks: water, forest, fields, worn roads, rock, grass; over them the buildings in a roof red, never full (since 2026-11-21: each pixel of the minimap under a building tinted by how much of it is built over, looked at every 4 world pixels - a lone house a faint dot, the town's streets a pattern; `MINIMAP_ROOF`, `MINIMAP_BUILT`); the town hall as a small gold ring (a house over the town's middle before 2026-11-21), the screen's view as a pale box; click it to look there |
| The gear, top right | The game menu (as `Esc`) |
| A notice under the top bar | When the dead set out ("THE DEAD HAVE COME - FROM THE NORTH-EAST") and when a trader camps: in the middle of the screen, as wide as a top-bar plaque and three times as tall. The trader's is kept till dismissed; the dead's closes by itself after 10 s, a bar 2 px high along its foot running down meanwhile (since 2026-11-26, the owner's; real time, paused or not; `DEAD_NOTE_SECS`). Its `X` - a small wood button halfway down its right side, clear of the frame's corners (since 2026-11-21; a bare cross over the top right corner before) - dismisses it; a click elsewhere on it takes the camera there. At most four show |
| The arrows at the end of the goods in the top bar | Every arrow the town has - in the stores, towers, arrow supplies, garrisons and camps, and the bowmen's quivers - and in brackets how many full quivers (60) that is for each bowman (`800 (1Q)`); red under one quiver a bowman, amber under two (since 2026-11-23, the owner's: how close to death the town is). Never cut from a narrow bar |
| Point at the arrows in the top bar | The goods table, as for any other good (since 2026-11-23, the owner's: a glance, no lines to read): iron arrows, wooden arrows and bolts, each with what is in store, yesterday's change, and made and used a day. Click: where they are made |
| Click the available workers in the top bar | The work order's panel, or closes it (since 2026-11-21; its own panel since 2026-11-23) |
| Click the gold in the top bar, the trader's camp or tents, or the trading post | The trade panel. While the trader is camped: **Sell** at the left (the goods it takes that the town has) and **Buy** at the right (what it has left), each row icon, name, how many, price, `-` figure `+` (arrows by the arrow, priced for 20; with no trading post a line says the trader asks 30% more) (any seed first in Buy, in gold, ruled off); under them what the deal comes to and ACCEPT / CLEAR / SEND THE TRADER OFF (it leaves now by day, at first light by night; grey while a deal is under way). `-` and `+` step a figure by one - with Shift held ten, Ctrl a hundred, both all the way (to none, or all there is); click the figure to type it, `Enter` sets it (no more than there is), `Esc` leaves it (digits typed do not change the speed). While a deal is under way it shows how much is brought and handed over. `Esc` closes the panel |
| Click a good or a group in the top bar | Where it is made: the buildings that made it this year; a row clicked shows that building; `Esc` closes |
| Click a product on a workshop's pinned card | Switches it off there, or on again |
| Click PRIORITY on a workplace's pinned card | Puts it first: filled before every trade, always full; again: back in the work order (since 2026-11-21) |
| A pinned card taller than the room under it | Shows as much as fits, in its frame, with a scrollbar in its right margin (since 2026-11-23; in the window as it opens, 1280 x 720, a store's card does not fit): the wheel over it scrolls it, the thumb is dragged, a click above or below the thumb moves a page |
| The pin beside a window's X | Pins it (since 2026-11-24): gold, pressed in. A pinned window closes only by its X - Esc, its button, a click elsewhere leave it open (one showing a company, a villager or a good may still be turned to another); its X unpins it too. A building's card pinned is held: it stays where it is, and the next building clicked opens its card just left of it, both worked by the mouse; its pin pressed again makes it the ordinary card. The town plan shows beside the hall's card while that is the only card open; it has a pin of its own (since 2026-11-24, the owner's: none before, the hall card's counted for it): pinned, it stays open whatever else opens or closes - the hall's card too - till its X. Pins are not saved |
| With the wall or moat tool | A square round the cursor: press where it starts, drag (or click) to where its first length ends; each click after that ends the next length (drawn on to the cursor); drag the squares on its points, or a length's middle marker to bend it; its window above the build bar shows its length, its stone, in red why it cannot be built, and that a square drags a point and a diamond bends a length; its BUILD or `Enter` builds all of it, DROP or `Esc` drops it (a right click keeps it); `C` turns its outside. The cursor's square is red where no wall can start. While a wall, gatehouse, tower or ballista is in hand, each wall's inside is lined white, with a white bar at each stair foot and gatehouse's inner door; a tower or ballista in hand shows its range. The ends of every wall laid are remembered and shown as small blue squares: the cursor snaps to one within 12 px (filled while it does), to start or end a new length there - even on a wall still going up |
| `<` `Z` `X` `C` `V` `B` `N` `M`, then `1` to `9`, `0` | The build menu by the keyboard's bottom row (since 2026-11-24, the owner's; digits 2026-11-23): each key opens its tab, as the tabs stand left to right (`<` - the key left of `Z` on a Swedish or other European keyboard - homes, `Z` food, `X` resources, `C` industry, `V` storage, `B` town, `N` arms, `M` military; its key in the tab's corner), the same key again shuts it; with a list open a digit picks from it, 1 the top and 0 the tenth (its digit at the right of each entry), and the list shuts. House `< 1`, farm `Z 1`, garrison `M 1`. Before the town hall the hall alone is listed: `1`. No building has a key of its own. (A keyboard without the `<` key: rebind the homes in KEY BINDINGS) |
| Build menu (bottom row) | Click a category, then a building |
| Click WORK ORDER on the town screen | Opens the work order's panel; an up or down arrow on a trade's line moves it a place |
| `Delete` or `G` | Remove a building or site (since 2026-11-24; `X` before, now a tab) |
| A wall, gate or tower in hand | Shows the way the dead will walk to the town hall, a dotted red line |
| Click | Mark the site (the tool stays active) |
| Press and drag | Aim the door, release to mark - once the mouse is 40 screen px from where it went down (`DRAG_AIM`); a shorter slip, or the view moving while the button is down, aims nothing (since 2026-11-20). An aimed angle is kept for the next building |
| Placing a house | Near a free plot beside a house or a house site (along its row, or across the street) it snaps into it while turned the row's way (within about 11 degrees); turned away with `Q` or `E` it goes free, turned back it snaps again; anywhere else it goes where the cursor is. Hold `Shift` to place it freely; `J` turns snapping off or on |
| `Q` `E` | Turn the building being placed a step - one of 24 set angles, every 15 degrees - at each press; held past a quarter second, on by itself about twelve steps a second (since 2026-11-20; before: smoothly, then 12 angles); a drag aims to the nearest angle |
| `R` (hold) | The status overlay: the world dimmed, and a sign over every building in trouble - on fire, knocked down, nobody working, full and waiting for carriers, unhappy or packing up to leave, cold, or short of a good (that good's own icon: no food, short of what it works, out of a supply, a site with nothing to build with, horses not fed). Pointing at a sign gives its line; a click on it opens the building's card. Across the top, a strip counts each trouble there is (worst first): pointing at one says what it is, a click takes the view to the next building with it, one after another (since 2026-11-20). Tab, with R held, goes through its layers (since 2026-11-20): TROUBLE (the signs); HAULING (a line for every load waiting from the store to where it is wanted, thicker the more is wanted, red if urgent; fainter lines from loads on their way, carts and horse carts marked; a fill bar over every store); CONTENTMENT (a mark over every lived-in house, green happy, gold content, red unhappy, pointing gives what it wants); WORK (how many without work in each house; every workplace short of hands green if one of them can walk to it, red if none can). The layers stand at the top right as a row of four signs, the one shown rimmed in gold with its name beside it (since 2026-11-28; `TROUBLE - TAB: HAULING` before, which ran past its plaque). Let go, it is gone |
| `F` (`C` from 2026-11-23 to 2026-11-24, `F` before) | Flip the building being placed front to back, across the line along its front: its door is on the other side, and what was behind it is in front (its parts and yard things mirrored) |
| `T` | The war map on or off (`M` until 2026-11-23; on from the start of a game since 2026-11-26, its button - crossed swords, darkened when off - under the settings' gear): over the world as it is (greyed until 2026-11-23), our soldiers and garrisons blue, the dead red; signs over wall breaches, garrisons short of kit or food, towers low on arrows |
| `'` | The debug view on or off: a blue ring for the reach of the building pointed at or pinned (a farm's land, a dock's fishing water, a market's, a store's, a tower's or ballista's shot, a garrison's turn-out), and a red ring of guard reach round every company on guard - its post when out, its garrison at home; and under the top bar how long the world took to draw (last frame, and on average), the world frame's size, screen pixels to a frame pixel, the zoom, and the fewest screen pixels a world pixel may be (`FINEST`: 1, or 2 when the screen is very wide or the machine too slow, `DRAW_SLOW_MS`) |
| Right click, `Esc` | Close one thing at a time: the tool, the help, a building's card and its marks together (one press since 2026-11-26), the panels, the build list. With nothing left, `Esc` asks for the game menu; a right click never does (with nothing in hand a right click closes as `Esc` since 2026-11-26, except where it sets a garrison's rally point or moves picked companies; with a building in hand it puts it away, a wall drawn out is kept) |
| Right click or right drag, companies picked | Move them there, each kept where it was from the others; dragged, the line is their new front, shared out by their sizes, each soldier's spot shown as a dot while dragging, facing to the line's left |
| `Esc` with nothing open | The game menu, the game paused behind it: `RESUME`, `SAVE`, `LOAD`, `SETTINGS`, `KEY BINDINGS`, `QUIT TO THE TITLE`, `QUIT` (both ask first: YES or NO, `Esc` is no). `Esc` closes it (or goes back from a page in it) |
| `Space`, or the `II` button | Pause |
| `1` `2` `3` `4`, or the buttons | The speed: ×1, ×2, ×4, ×8, while no build menu list is open - with one open a digit picks from it (since 2026-11-24; `F` the next speed from 2026-11-23, `1`-`4` before). GAME SPEED: NEXT is in the key list without a key, to bind |
| `F1` | Help |
| `F2` | Pixel size of the world zoomed all the way in (the menus keep theirs); zoomed out it is drawn finer |
| `F11` | Fullscreen |
| `F8` | The debug tools on or off (since 2026-11-29, the owner's; the sound list alone from 2026-11-23): one window with three tabs, AUDIO, COMMANDS and ENEMIES - the last two under *The debug tools* below. **AUDIO** is the sound list: what is heard, to find the sounds that are wrong. **HEARD**: the sounds locked at the top; then what goes on sounding (the beds heard, the tune); then the sounds started, the newest first - the file's name (`hammer_3`), what it is played as (an effect, the town's life, a bed, music), how loud in decibels, `X3` when the same file played three times on end, and how long ago (`NOW` and in full ink while it still sounds). **ALL**: every sound file, a page at a time (`<`, `>`). Each row has a lock (the sound stays at the top of HEARD however many are heard after) and a play button (the file as it is: full, in the middle, unvaried, at the effects volume; pressed again while it sounds, it stops; a tune has none). The rows hold still while the mouse is over the window; it is dragged by its frame, and what it holds lasts from game to game until the window is closed. |

### The debug tools (F8; since 2026-11-29, the owner's)

For trying defences and waves without playing two years for them. The window is dragged by its
frame, closed by its X or `F8`, and keeps its tab and what was typed from game to game. A press
on it never reaches the game. (`dokumentation/debug-tools/`)

**COMMANDS** - three switches, each kept with the game (and its save):

| Switch | On |
|---|---|
| INSTANT BUILD | What *you* place stands at once and costs nothing: buildings, walls, moats, a gatehouse cut into a wall, a mine's or a logistics center's upgrade. What the villagers mark themselves they still build. An **arrow supply** placed so is full of iron-headed arrows (30 sheaves, 600 arrows), with 240 bolts set down in it too: it keeps no bolts of its own, so the haulers carry them on to the ballistas and the armory. |
| INSTANT GARRISON | A company you raise in a garrison - or fill again, or a tower's crew you set - stands at once: new people on top of the town's (none is taken from it), in iron (the militia in leather behind a wooden shield), the bowmen with a sword and a full quiver of iron-headed arrows, all with their 16 days of drill. They come out of the garrison's door to where the company meets, as any company does. Those it loses later are replaced the usual way, from the villagers. Let go, they are villagers. |
| THE DEAD COME ON THEIR OWN | The waves on their days, as in any game. Off: none comes but those spawned under ENEMIES. (A game behind its waves' days, switched on, catches up a wave a day.) |

**ENEMIES** - a wave spawned at once, at the map's edge, the horn blown; it comes on arrayed
as a raid does. The raids' own days, count and sizes are left as they were.

- **DEFAULT WAVES**: the first 48 waves, a page at a time (`<`, `>`, or the mouse wheel): each
  with the day it is due (dimmed once that day has gone by) and what it would bring *to the
  town as it stands now* - all of them, then skeletons, armoured, giants, hounds, crows, the
  bloated and necromancers. The button at a row's left spawns it.
- **YOUR OWN**: the row under the list, a field under each kind's column. Click a field and type
  its figure (digits, `Backspace`; `Enter`, `Esc` or a click elsewhere leaves it - while one is
  typed the keys are the field's, not the game's). Its button spawns it: up to 20,000 in all.
- **FROM**: where the wave rises - AS NEXT (where the next raid would: the skull on the war
  map), or the EAST, SOUTH, WEST or NORTH edge; on a walled map the open spot nearest that way
  the town can be walked to from.
- At the top right, how many of the dead are on the map; at the bottom, what the last spawn did.

A town any of this was used in is marked (COMMANDS says so, in amber): when it falls, the game
over page shows where it would have come, but it is **not written into the table** of the
longest-held towns.

Every key above but `Esc` can be rebound: `KEY BINDINGS` in the title menu or the game menu
lists them all. Each action has two keys, a main and a second (since 2026-11-20): `W` `A` `S` `D`
move the view, and the arrows too as their second keys; `Delete` and `G` remove a building; the
rest have a main key only. A `settings.txt` written before 2026-11-24 (no `key layout = 3`) has
its keys left and the game's own come back - its old ones would clash with the tabs' letters, the
speeds' digits and `F`. Click a key and press another; whatever had that key - another
action, or the same action's other slot - takes the old one (or none, for an empty slot), so no
key does two things. A right click clears a key; an empty slot shows a dash. `RESET ALL` puts the
game's own keys back. When not all the rows fit (in the window as it opens, 1280 x 720, 9 of 28
show), a scrollbar stands at their right (since 2026-11-23): the wheel scrolls, the thumb is
dragged, a click on the groove above or below it moves a page. The build menu
shows the keys as bound; the help (`F1`) and the first hint still name the game's own.
`SETTINGS` holds the pixel size (a dropdown: click it, pick a size), fullscreen (a checkbox), the
autosave (a toggle), and sliders for the master volume (everything, over the three under it; since
2026-11-25, starting at 10), the sound effects' volume, the ambience's (the town, forest and river
beds, work and animals) and the music's - press and drag (the buttons of every menu act when
the mouse button is let go, since 2026-11-29; a button held from the page before does nothing), 0 (off) to 10 (the three start at 8;
each slider linear in the sound's level - 5 half as loud as 10, 1 a tenth - and the master's
multiplied in; since 2026-11-26, the owner's: until then 3 dB off a step, logarithmic). Both are kept in `settings.txt` beside the
saves, read at start and written on every change. `DEFAULTS` beside `BACK` (since 2026-11-27, the
owner's) puts everything on the page back as the game comes - the key bindings are kept (they have
`RESET ALL` on their own page).

Sound: blows, bows, arrows and bolts striking, the dead falling, walls clubbed down, buildings
smashed or catching fire, a building finished - heard where they happen on screen, quieter
zoomed out, panned to their side; a raid's horn everywhere.

Start by marking the town hall; a well is marked with it, against its wall. Fifty settlers and eight children arrive, with 1,000 food, and build them. From then on they found
what they need themselves; anything you mark is built first. Point at a building to see who
lives or works there.

The top bar shows people, children, houses, free beds, the homeless and newcomers on the road;
then the gold, the food, the arms and the other goods as groups (pointing at one lists its
goods), wood, stone, coal and iron, and last the arrows; at the right the date, the pause and
the four speed arrows - close together, about a pixel apart (since 2026-11-23, the owner's: a reading of
the speed more than buttons, `F` changes it), the pause a little apart from them. On a narrow screen the goods give way from the end - but the arrows never: the items
before them go instead.

## Headless scenarios

`ashenfort --headless --scenario NAME [--ticks N] [--out DIR] [--seed N] [--size N] [--map KIND] [--layout LAYOUT]`
runs without a window and writes PNG screenshots (default directory `shots/`).

| Scenario | What it does |
|---|---|
| `map` | The whole map as an atlas (`map_atlas.png`, a pixel for each 16 px square), the map at every zoom and in every season, the old roads' two longest bridges close up, a range by the north edge at zoom 1, 2, 4 and 16 in summer and winter (`map_range_*`; it prints how high the mountains stand, how long their height map took and what a frame of mountain costs), the highest peak, the wadeable stream and the mountain trickle nearest the start, and the first two fjords' heads at midsummer |
| `winter` | The settle start (the stand-in raising garrisons) through the first winter (`--ticks`, default 40 days; `PLAN=0`, `1` or `2` picks the PEACE, GROWTH or AT WAR plan): each day at noon the people, homeless, born and arrived, deaths by old age, hunger, cold and the dead, food, wood and coal, homes and how many are cold, the soldiers and the dead walking, slain and buildings burnt; then the soldiers' supply (how many hungry and for how long, bowmen with empty quivers, arrows held, at the garrisons and in town, meals at the garrisons) and ms per tick. Run it to 80 days (`--ticks 576000`) for the long check (2026-11-21, see `military.md`); `RAIDS=0` turns the raids off, for the soldiers' supply alone. (2026-11-19: undefended, a town of 210 fell to 29 - the raids burning its homes, the cold taking those left homeless; with the stand-in's 25 soldiers it held at 180-197 through winter.) |
| `village` | Marks out a small town and follows it for a year (or `--ticks`) |
| `settle` | Marks only the town hall: everything else is built by the villagers. Since garrisons are the player's, a stand-in plays that part (`Game::stand_in`, also on in `village` and `look`; tests turn it on the same way): it raises two garrisons from 60 people (a swordsmen's and a bowmen's before 2026-11-26) and hires companies of a third of the villagers in all, half swordsmen and half bowmen, split over its garrisons and raised as the village grows (a sixth in each until 2026-11-21: with three garrisons filled, half the town were soldiers and the farms went untended). At the end, the densest houses up close: `settle_houses` and `settle_houses_close` (since 2026-11-23) |
| `audit` | The workplaces audited (2026-11-24, `dokumentation/workplace-audit.md`): a town of the villagers' own from the town hall alone, with no raids, run `--ticks` (a year by default); each working hour every workplace is asked why it is not working (`sim::why`). Printed: the seams and water near the hall, the town each season (villagers, food, deaths by cause, moved away), and per kind how many were built, what they made against their card's figure for the hours at work, a hand's day's work, the share of the looks in each answer (a full yard split into stores full or a load to fetch), the homes by tier and what they lack, and the workplaces never built. `--size 4096` takes about 1.5 min a year |
| `look` | The village at chosen moments: noon, dusk, night, each season |
| `ui` | The player's view: HUD, the help, a loss on the map with the people's tip listing it (`losses`), its skull pointed at and clicked away (`loss_pointed`, `loss_clicked`; 2026-11-29), the build menu's tip for a bakery, a weaponsmith, a stone quarry and a house (`menu_bakery`, `menu_weaponsmith`, `menu_mine`, `menu_house`: the costs by icon and a clock, what it makes as a band), a building site pointed at and pinned with its star (`pinned_site`), a pinned house (`pinned_house`), a mine's card with its upgrade, a miner part way through a unit on its ring, and the mine upgraded and put first (`pinned_mine`, `pinned_mine_upgraded`, `pinned_mine_first`), a charcoal kiln's card half way through its burn (`pinned_kiln`), a carpenter's card with its order rows, carts ordered and a figure being typed (`pinned_carpenter`), a workshop's card, one page under headings, and with its most set, and its recipe pointed at with the hover tip (`card_workshop`, `card_tip`, `card_workshop_staff`), an arrowsmith's first trouble sign pointed at (`card_sign_tip`), an arrowsmith's with its order (`pinned_arrowsmith`), a store's on one page under its headings, its goods in their groups (`card_store`), and beside the town hall's card held by its pin (`card_held`), and in the window as it opens (320 x 180 UI pixels) too tall for the room, two notches of the wheel down, its scrollbar's thumb pointed at (`card_store_window`), a logistics center's with its haulers, upgrade and the town's hauling (`card_hauler`), a town planner by day, its card and panel with its build area ringed, and the town plan turned to the hall's build area (`planner`, `card_planner`, `plan_area`), the dead on the map counted beside the war button (`war_count`), the white lines from a clicked house, workplace and villager (`linked_house`, `linked_work`, `linked_villager`), a site pointed at with its hammer badge (`hover_site`), the trader's badge camped and half its stay spent (`badge_trader`, `badge_trader_half`), the companies out boxed in together with their order menu, a line being drawn out with each soldier's spot shown and the line sent (`picked_group`, `line_preview`, `line_sent`), the trade panel with no trader (`trade`), with the trader camped and a deal in the making - a figure being typed (`trade_draft`), a good to sell pointed at with its tip (`trade_tip`) - and struck and under way (`trade_deal`), a house marked in the forest, outlined over the trees (`site_in_forest`), the build menu's homes, resources, industry, storage, arms and military tabs (`menu_homes` - the alehouse after the tavern, since 2026-11-21 - `menu_resources` - the forester, clay pit and mines, since 2026-11-21 - `menu_industry` - the carpenter there since 2026-11-20, after the smithy - `menu_storage` - the logistics center first since 2026-11-21 - `menu_arms`, `menu_military`), farm aura, hover notes, a store's goods panel, a garrison's panel before and after hiring, a company picked out with its order menu, the war panel, the dead's route with a wall in hand, and the top bar's arrows pointed at with ten bowmen hired, arrows in store and in their quivers and a ballista's bolts (`top_arrows`), and the wave timer on the raid's last day, amber in hours, pointed at (`wave_timer`), and the statistics panel, then pinned by the pin beside its X (`stats`, `stats_pinned`), and a farm marked out with its card open: barn, silo and shed marked, and its land ringed (`farm_site_picked`, 2026-11-26), and the build menu's tips for a forager, a hunter's lodge and a farm (`menu_forager`, `menu_hunter`, `menu_farm`: what they bring in as a band, as a mine's; the message line is cleared first, since it takes the tip's place; 2026-11-26); the war map on, the next wave's skull on the minimap alone with its spot out of view (`wave_skull_edge`; none at the view's edge since 2026-11-27) and over its spot (`wave_skull_spot`); a wall going up by the town, its whole line's card pinned and starred (`wall_card`) |
| `gallery` | One of every building at several angles; the homes, and every pose of a grown villager, close up; the town hall, a farm, a warehouse, the tavern, the workshops and the small buildings (with a dock on a pond) by day and night; the three mines on their ore |
| `farms` | Three farms side by side sharing the land, at the end of sowing and in summer |
| `farmyards` | Eight farms at different angles by a wood and two houses, each with its silo at its side and its shed behind (set where there was room until 2026-11-25), and the water barrel, crates and barrels by the shed: `farmyards_north.png`, `farmyards_south.png` (`dokumentation/farmyards/`) |
| `pasture` | A farm on poor ground a week on: its fence and herd |
| `camp` | Ten settlers with their wagon on the road by day, and a group in camp at night |
| `carry` | A warehouse site in a wood with its felled logs by the door, and a fire pit lit from logs carried to it |
| `tiles` | A clay pit at a river, its pit toward the water, a brick kiln and a potter (`tiles.png`) |
| `paved` | Stone roads every way they run - along, across, both slants, a bend, a square: close (`paved.png`), from one and two steps out (`paved_z2.png`, `paved_z4.png`) and under snow (`paved_snow.png`); kept in `dokumentation/roads/` |
| `alehouse` | The alehouse's three shapes - a corner tower, a wing, a lean-to and kitchen - and one turned and mirrored, by day and at night with its lanterns lit (`alehouse_day`, `alehouse_night`; copies in `dokumentation/alehouse/`) |
| `tiers` | A cottage and a town house at each tier, side by side: thatch, wood shingles, clay tiles (`house_tiers.png`) |
| `sheep` | A sheep farm with a full flock in its pen, at midday in summer (`sheep_farm.png`) |
| `flip` | A horse farm and a brewery placed plain and flipped, side by side |
| `warcamp` | A company of 24 swordsmen, the swordsmen posted at the edge of a wood: pitching its camp at dusk (`warcamp_pitching`), asleep round the fire at night with the watch in a ring (`warcamp_night`); the raiders' camp the same night, its fire lit and their horses in its pen (`warcamp_riders`); the swordsmen back in their line in the morning with the camp behind it (`warcamp_morning`); on its fifth day, fenced, with watchtowers and clutter (`warcamp_day5`); left behind, half rotted away (`warcamp_left`) |
| `archers` | Twelve villagers given bows, six skeletons coming in on their houses by day (`--size 512`): the villagers standing to shoot (`archers_shooting`); prints how many of the dead are left and slain, the villagers killed and the arrows left in hand |
| `horde` | Thirty skeletons and a giant coming in on a town through a band of forest (`--size 512`), arrayed as a raid comes (`dead::Muster`): spread out on the way (`horde_coming`), coming out of the wood in ranks and halting before the town (`horde_forest`), up against the town hall (`horde_through`), and the trodden way and the giant's cut left behind (`horde_trail`); prints how wide the crowd is and how far apart |
| `giants` | A giant and four skeletons at a wall sealed against rock: on the way in, the club brought down on the wall, the gap with the giant through, and the builders raising it again; then a ballista behind the wall shooting a second giant down (see `dokumentation/giants/`; `--size 512`) |
| `walls` | Walls as lines: a straight one with a gatehouse cut in and villagers passing, a moat along it, and a tower set on it with its own crew; a slanting one across a road with its gatehouse put in by itself; a bent one sealed against a rock face; a length going up; a swordsmen's and a bowmen's company sent up on the straight one, on the stair (`walls_stairs`) and stood along the walkway (`walls_walkway`); ramparts on the slanting one between its own stairs, one built and one marked out (`walls_ramparts`, since 2026-11-29); the straight one by night |
| `war` | Two garrisons' companies hired and met at a rally flag: the soldiers in formation by day, their camp by night; zoomed out, the default map and the war map (autumn, winter, night) with a raid party coming |
| `tower` | A tower with its crew of ten and fourteen of the dead in its reach, three pictures 25 ticks apart (`tower_stream_0..2.png`): the arrows in the air one behind another, from the bowmen's places to different ones of the dead; it prints how many are in the air. |
| `training` | The training ground (2026-11-27): built and empty by a garrison (`training_empty`), then a company each of swordsmen and bowmen sent home, drilling on it in rows before its pells the next morning (`training_drill`); prints how many are there and how far trained |
| `market` | A pair of market stalls side by side between two rows of houses, with their stock behind them (`market_pair.png`) |
| `docks` | A fishery with its smokehouse on a pond, its deck along the bank: in summer nets drying before the hut, the smokehouse smoking, the catch on its racks, the boats moored or out (`dock_summer.png`); in winter the boats upturned on the shore and two fishers on the pier fishing through the ice, a hole cut beside it (`dock_winter.png`; the settlers are added after each turn of the clock, since 2026-11-28 - turned forward under them, they died at once) (`dokumentation/workshops/`) |
| `workfloors` | The later work floors and layouts at work, kept in stock: the brewery's floor round its vats (two, and three: `brewery3`), the arrowsmith's lean-to with racks and bench, the mill's sack bay (the miller in and out of the door), the well's windlass, the smithy's yard beyond its forge (`smithy_beyond`), the bakery's oven at its side with its floor, the horse farm's pen with its gate (`stable`): `floors_<kind>_0.png` to `_2.png` (`dokumentation/workshops/`) |
| `workshops` | The workshops with work yards at midday - two smithies (one turned and mirrored), a weaponsmith, a smelter, a carpenter, a leatherworker (a garrison wants its armour), a weaver and a spinner (`spinner_0.png` to `spinner_3.png`), a tannery - two workers at each going round: `smiths_0.png` to `smiths_3.png`, `workshops_0.png` to `workshops_3.png` and `tannery_0.png` to `tannery_3.png`, a few seconds apart (`dokumentation/workshops/`, `dokumentation/hunting/`) |
| `logistics` | The logistics center at work. First in a town the villagers have founded on the generated map (`--size 4096` is quick), as in `settle`: on its tenth day the player puts up a center by the hall, with four carts and two horse carts; each hour of four days, whether it is built, its workers (temps of how many temp places) and what they are doing (carrying, going for a load, idle), the loads waiting, those without work (carrying, building) and the carts out. Then in a small town four times over - its haulers on foot, with six hand carts, with six horse carts, with three of each - bringing wood in from a yard far out all day: each hour its workers and the wood brought in, and the loads on foot, by hand cart and by horse cart; a shot of its haulers on the way (`logistics_people`, `_carts`, `_horses`, `_all`) |
| `yard_goods` | A storage yard close up (`yard_goods.png`): coal in heaps of each size, grey iron ore in a heap, stone and wood in crates, iron in crates (since 2026-11-21) |
| `carts` | A loaded horse cart on its way, and horses at a logistics center's rail |
| `moment` | A house going up with people watching, and the moment it is finished: the crowd, the hearts, the flag |
| `felled` | Trees standing and felled side by side, lying each way: a felled tree's crown is as wide as it stood |
| `life` | Carts at nine headings; a graveyard scene and a fire scene (a bucket line, a forest fire; then a fire brigade, its water cart on the way and pumping: `life_fire_brigade`, `life_fire_cart_out`, `life_fire_cart`); a village with carts, ruts, its stone roads after a few days at 50 stone a day (`life_paved`), children at their games and chores (autumn's watched for until winter comes; the snowball fight from the second day of winter, while the snow lies deep, and two children - one a side - are enough; kites are rare, so one up is enough), clutter and animals; rain, puddles, lightning and cloud shadows; the rain's heavy bands blowing over a pond dug for the shot, half a second apart (`life_rain_gust_0`..`3`), and the same zoomed out to one screen pixel a frame pixel at 1080p (`life_rain_fine`, 1920 x 1080); a raid's graves, bones and ashes (`--size 1024` is enough) |
| `trader` | A village three days old with a trading post, then the trader: `trader_road` (its train on the road in), `trader_camp` and `trader_camp_town` (its ring, at 1:1 and 1:2, with where it camped printed), `trader_leaving` |
| `bench` | A ready-made town of about 10,000, round a town hall on the nearest ground to the map's middle where it can stand (the middle may be a lake); prints tick and frame times, and times the map-wide flow field from the hall's door. `AF_HOUSES=n` sets its size; `AF_WORK=1` puts stores and workplaces among the houses, so its people have work (`headless::ready_town`, since 2026-11-22: the idle town hid most of the cost) |
| `peaceful` | The peaceful town (above, *The peaceful town*): two years of a town of the villagers' own with no raids, written as `peaceful.fd` with three pictures of it. |
| `tools` | The debug tools' window (`F8`) in pictures, over the save in `AF_SAVE` or, with none, a village two days old: COMMANDS with two switches on (`tools_commands`); a garrison and a wall placed with instant build and a company raised with instant garrison, at once, coming out, and met (`tools_instant`, `_out`, `_met`); ENEMIES with a figure being typed (`tools_enemies_typing`), after the player's own wave was spawned in the east (`tools_enemies`) and on its second page (`tools_enemies_page`); and that wave where it rose and 600 ticks on (`tools_wave`, `tools_wave_on`). |
| `assault` | How a wave meets a wall, measured ([horde-plan.md](horde-plan.md), 2026-11-29): on flat open ground a town hall inside a closed square of stone wall 640 px a side - a gatehouse in the middle of its east side unless `AF_GATE=0`, `AF_BOWS=n` bowmen sent up on that side - and `AF_DEAD` skeletons (300) with `AF_GIANTS` giants risen at dawn at the east edge. Every 100 ticks it prints how many of the dead are at the wall, how much of the east face and of the whole ring they cover (by 16 px stretches), how many are within 48 px of the gate, on the wall and inside; at the end when the first came to the wall, when half and nine in ten had, and what a tick cost. Pictures of the east face as the first arrive and 300, 900 and 2,400 ticks on (`assault_N.png`). With `AF_SIDE=1` the wall is the middle half of the east side alone (320 px) before two rows of houses 960 px from end to end, and it prints how many went over the wall and how many passed it by; with `AF_BREACH=1` a section 160 px north of the east side's middle is knocked down as the first come to the wall, and it prints how many went through the gap. `AF_SWORDS=n` sends swordsmen up on the east side as `AF_BOWS` does bowmen (100 px north of its middle); with either it prints the most of the dead at the wall within 96 px of their post and of the spot as far south of the middle. |
| `wave` | A wave on a saved town (`AF_SAVE=path`, else the save slot - the peaceful town is `peaceful.fd` in the save folder), to see the tide on a real map: `AF_DEAD` skeletons (300) and `AF_GIANTS` giants spawned from the side `AF_FROM` (1 east, 2 south, 3 west, 4 north; 0 where the next raid would come from), followed for `--ticks` (12,000). Prints the tide's window and how long it took to make; every 500 ticks how many of the dead are far off, on their way, within the gathering's 300 px and in the town, how many buildings burn, whether the raid has halted and stormed; any that stood still 1,500 ticks short of the town; the tick's cost. Pictures at the horn and 600 ticks on (`wave_horn.png`, `wave_storm.png`). |
| `raidmap` | A raid on a saved town drawn as a map, to see how it marches, opens and halts on a real map ([horde-plan.md](horde-plan.md), section 11): the save's own raid (`AF_SAVE=path`, else the save slot) - or, with `AF_DEAD=n` (and `AF_GIANTS`, `AF_FROM` as `wave`), a wave risen for it - followed for `--ticks` (2,000), a map every `AF_EVERY` ticks (200): `raid_NN.png`, a pixel of it a walking cell (4 px) times `AF_SCALE`, covering the dead and the town - open ground, forest, water, rock grey, walls black, buildings brown, the line the raid halts on yellow, soldiers cyan, the dead red (in the town orange), giants magenta. Prints for each map how many are left, how broad and deep the raid's front is, when it halted and when the horn blew. |
| `raidtrials` | Raid trials: many raids followed, a line for each and what is wrong with it ([horde-plan.md](horde-plan.md), section 12; the owner, 2026-11-29: "check that enemies hold togher so no enemy runs ahead and dies alone, make sure they dont ahve strange lines, crows the mountains, dont get stuck. run may simulatiosn"). With no save: on maps made for it - each kind in `AF_KINDS` (`fjord,highlands,lakes,plains`) for each seed in `AF_SEEDS` (`1,2,3`), `--size` across - a ready-made town of `AF_HOUSES` houses (300) in a ring of stone wall with four gatehouses and `AF_BOWS` bowmen (20) up on it at each of the four winds (`AF_WALL=0`: none of that), a wave of each size in `AF_DEAD` (`300,1000`) from the side the seed picks. On a save (`AF_SAVE=path`): a wave of each size from each side in `AF_FROM` (`1,2,3,4`: east, south, west, north; 0 where the next raid would come from), the save loaded anew for each. A wave is skeletons and what a late raid brings with them (a fifth as many armoured, a giant for every 250, one of the bloated for every 100, a necromancer for every 200). For each raid: when the first halted and the horn blew; when a tenth, half and nine in ten of it were at the town's works; how many were inside the halt's line before the horn; how many were slain - in all, before the horn, alone (fewer than three others within 100 px), and alone ahead of the raid; how broad it stood on the march against its column; how many are left and in the town; the longest any of it stood still where it rose (forming up) and how many stood still 1,500 ticks on the way and came on all the same (held up: a raid keeps to its slowest); the tick's cost. A FAULT line names what is wrong: more than one in fifty inside the line or slain alone ahead, a line on the march (2.5 times its column and 300 px broad for 100 ticks), anyone on rock or in water the dead do not wade, any that stood pressed against rock or still 1,500 ticks short of the town and had not come to its works by the end (stuck), a horn only after the whole wait, an arrival strung out over more than 600 ticks, fewer than four in five come to the works. `AF_MAPS=1` writes maps of each raid (as `raidmap`) as it halts, at the horn, 600 ticks on and at the end, and of a line on the march. `--ticks`: how long each is followed at the most (16,000). |
| `style` | Every interface piece in every state on one sheet (`style.png`): a panel and a note, buttons default, hover, pressed, disabled and chosen, the recess, the palette's signal colours |
| `menus` | The title menu, the load list, the loading screen, and over a game the new game page (`new_game`, and with +12 DAYS picked, `new_game_later`), the game over page, the game menu, the settings (`settings`, and its pixel-size dropdown open, `settings_open`), the confirmation before quitting (`confirm`), the box after saving (`saved`) and the key list (`keys`; and in the window as it opens, 320 x 180 UI pixels, a page down with its scrollbar, `keys_window`) (see `dokumentation/menus/`) |
| `promo` | The promotion pictures for the website (2026-11-28, `src/promo.rs`, [website-plan.md](website-plan.md)), written into the website's repository with `--out ../ashenfort-site/img` (about two minutes; four of them are also kept in `dokumentation/readme/` for the README): the title's town dry and in its storm (`title`, `title-storm`); a map of each kind, whole (`map-fjord`, `map-highlands`, `map-lakes`, `map-plains`, 8,192 px maps a pixel to 16); a town of the villagers' own on map 1 at 4,096 px (its own, whatever `--size` and `--seed` say) from the town hall alone - the same view on days 2, 5, 10 and 18 (`grow-1` to `grow-4`), `first-days`, `farm`, `market`, `night`, `autumn`, the whole valley (`valley`) - then, a copy of it on its 19th day, a stone wall bowed across its east with gatehouses where the roads cross, two crewed towers and three companies up on it (`wall`, `wall-close`), 150 of the dead and three giants before it by day (`horde`, the fight at the gate: `gate`) and as many again at dusk (`night-attack`, `fires`); the town left alone in snow (`winter`, `winter-night`); the game with its interface as the player sees it (`play`, 1920 x 1080); and the picture shown where the site is linked (`card`, 1200 x 628, the name in the game's letters). All but `play`, `card` and the maps are 480 x 270, the frame of a 1920 x 1080 screen at the pixel size 4, for the page to enlarge with hard edges; `AF_FULL=1` writes each at 1920 x 1080 as well (`full/`). Prints each picture's day, villagers and houses, and for the fights the dead, the soldiers, the slain and the fallen. When the game changes the town grows otherwise: look the pictures over again before committing them |
| `trailer` | The trailer (2026-11-28, `src/trailer.rs`, [website-plan.md](website-plan.md)): the game filming itself, each frame handed straight to `ffmpeg` (which must be installed) - `OUT/trailer-silent.mp4`, 1920 x 1080 at 60 frames a second, 41.5 s, about three minutes to make, and `OUT/shots.txt` (each shot's name, start and length). The shots: the title's town in its storm, the name over it; the `promo` town on days 2, 5, 10, 14 and 18, the view drawing back (*Let the villagers loose* - *The town builds itself* till 2026-11-29); a copy of it walled on its eve, its companies marching to the stairs and then up on the wall (*You hold the wall*); the dead in ranks before it, the fight at the gate, a second wave at dusk and the fires after (*The dead are coming*); the town in snow (*Free. Open source.*, the site's address). Words are in the game's letters. Not run by hand as a rule: `tools/trailer.sh [OUT]` runs it and then lays the game's music under it (`title`, `battle`, `winter_day`, each faded into the next) - `trailer.mp4` (H.264, AAC), `trailer.webm` (VP9, Opus), `poster.jpg`, and `loop-attack.mp4`/`.webm` (the dusk attack and the fires, 960 x 540, silent, for the top of the website). Watch it through before it goes on the site |
| `title` | The title screen's scene (`scene::Scene`, 2026-11-24), dry and rainy, at 960 x 540 (a 4K screen), 480 x 270 and 320 x 180, 5 s and a minute in, the title menu over it (`title_{dry,rain}_{start,minute}_{960,480,320}.png`), and the whole town with no menu, wider than a window shows it (`title_{dry,rain}_town.png`, 1200 x 700; prints its buildings by kind); prints the hour, the weather and how many are by the tavern |

`ashenfort --selftest FILE.png` opens the window, makes a world behind the loading screen
(skipping the title menu), builds a village, runs for 240 frames, saves what is on screen and
quits. It proves the window path works on a given machine. On the Linux VM, which has no
display, run it under `xvfb-run -a -s "-screen 0 1280x720x24"`.

### The peaceful town (since 2026-11-29, the owner's)

A town left to itself for two years with no raids, to try defences and waves on with the debug
tools (`F8`): the town hall where a new game starts, a town planner by it, and nobody playing -
all that stands the villagers marked and built. It is a save in a slot of its own,
`peaceful.fd` in the save folder (`save::Slot::Peaceful`): while the file lies there the LOAD
list (on the title and in the game menu) has a third row, PEACEFUL TOWN, with its day and
people. The game never writes that file: saved while played, the town goes to the player's
own save, and the autosave to its own, so the peaceful town loads fresh every time. CONTINUE
never loads it. The dead stay away from it till THE DEAD COME ON THEIR OWN is switched on or
a wave is spawned.

To make it (about six minutes; any build's file loads in any other, as every save does):

`./target/release/ashenfort --headless --scenario peaceful --layout valley --size 8192 --seed 1 --out DIR`

writes `DIR/peaceful.fd` and three pictures of the town (`peaceful.png`, `peaceful_z4.png`,
`peaceful_z16.png`), printing the town every four days. Valley, 8192 and seed 1 are the ones
the owner's file was made with (2026-11-29: Y3 spring 1, 767 people, 424 buildings; 20 MB);
`--ticks N` runs another length than two years. Then copy the file into the save folder
(`cp DIR/peaceful.fd /mnt/c/Users/[user]/AppData/Roaming/Ashenfort/` from WSL).

### The save inspector

`AF_SAVE=path ./target/release/ashenfort --headless --scenario inspect --out DIR [--ticks N]`
loads a save (the file in `AF_SAVE`, or the save slot) and steps it on for a day (or N ticks),
printing every three hours: the grown-ups by what they are doing, those without work, the
stores, the sites by state, and every workplace not at work with the reason why (`sim::why`).
The owner's saves are in `C:\Users\[user]\AppData\Roaming\Ashenfort` (`/mnt/c/...` from
WSL); a save is refused by a build whose saved types differ, so load it with the build that
wrote it. `AF_SAVE_OUT=path` makes the `settle` scenario write its town as a save at the end.

### Frames on a save

`AF_SAVE=path ./target/release/ashenfort --headless --scenario frames [--ticks N]` runs the
window's own loop on a save (the file in `AF_SAVE`, or the save slot) for N frames (1,200 by
default), a 60th of a second apart, as on a 1920 x 1080 screen at the pixel size 4 with the
mouse over the world. `AF_VIEW=k` sets how far out the view is (0, the nearest, by default: the
steps of the mouse wheel) and `AF_SPEED=k` the speed (3, x8, by default). It prints how long the
frames took (mean, median, the slowest in a hundred, the slowest), how much of that was the
ticks, the drawing of the world and the rest (the interface), how many frames ran over a 60th
of a second, and the ten slowest with the tick they began at; then how long a save takes and
how much of that the autosave leaves on the frame's thread (saved twice: the second is taken
into the buffer the first left, as every autosave after a game's first is). Neither this nor the inspector
makes a world first.

With `AF_TOWN=houses` it needs no save: it makes a world (`--size`, `--seed`) and a town ready
on it (`ready_town`, with work; 100 houses are 560 people), which any build can do whatever
saves it reads. `AF_SKIP=ticks` steps the game that far first: 3,600 from a new town's dawn is
dusk, to measure the night. The numbers that count are the owner's Windows: from WSL the
Windows build runs as it is, natively - `WSLENV=AF_TOWN:AF_VIEW:AF_SKIP AF_TOWN=100 AF_VIEW=2
./ashenfort.exe --headless --scenario frames --size 4096`, from a folder on a Windows drive.
(Under WSL itself a pass over a small frame on all 24 threads takes four times as long as on
4: waking the threads costs more there than on Windows or a plain Linux.)

## Tests

`cargo test` runs 344 integration tests (`tests/sim.rs`), 7 on the sound in the window (`src/audio.rs`: the battle's music ends with the battle; every sound reads and every noise has one; the town's murmur beds and four takes each of a cart, a horse cart and a door; a crowd counted only by the hall, a market or a tavern, in sight; the day's four tunes, the night's and the threat's and battle's two each open; each building heard at work has its sound; a sound is heard where the camera is), 2 on saves (`tests/save.rs`, on a
1024 map: a village a day old saved and loaded comes back the same - saved again it gives the
same bytes, the map's pixels and the navigation grid match - and runs on; a save from another
version is refused), 2 on the menus (`tests/menus.rs`: `Esc` puts the help, the tool and the
build list away one at a time before it asks for the game menu; two keys an action, X and Delete
removing a building, W and the up arrow moving the view; a rebound key swaps with what had it, a
right click clears one, and all of it is written to and read back from `settings.txt`'s text, an
old one-key line keeping the game's second; the new game page opens on a valley of the normal
size with the first wave on its default day, each plank and both buttons are found where they are drawn on a window of
1280 x 720, and what is picked is the game it sets up), 1 unit test of the walking costs (`src/sim/nav.rs`: a block's costs added up in two passes are each cell's own, on every kind of ground out to the map's edges), 1 of the land's height (`src/world.rs`: a row of heights is `height` at each of its points, on the map and off its edges, at every step), 1 of the villagers' searches (`src/sim/settle.rs`: a kind that found nowhere is left alone `SEEK_REST` ticks, twice as long each time in a row, a second search in the same pass is made, a place found ends the wait), 2 of the soldiers' step (`src/sim/war.rs`: before an open pixel in a shut cell a soldier slides up beside it and stands, never past it and back; soldiers and the dead wade a stream, slowly, and not a river - a villager goes round it, a giant and a skeleton come on through it, not round, and are not taken for shut out), 7 unit tests of the wall geometry (`src/sim/wall.rs`: the curve, the band whole at every angle, sections, sealing against rock and water, road crossings) `tests/field_speed.rs` (a flow field the same, cell for cell, as the plain Dijkstra kept in the test; by hand, `-- --ignored --nocapture` times a map-wide field on a 4,096-cell grid: 0.65 s plain, 0.45 s since 2026-11-21), `tests/town.rs` (about 16 s: a town of its own on a generated 2048 map, nobody playing, run for a season; it fails when, for a whole working day, a workplace's workers have nothing to do, a site with its material has no builder, or a site waits for wood while 50 or more lie in store - `sim::why` asked every working hour), and two on map generation: `tests/old_roads.rs` (about 25 s: on the fjord coast of seeds 1 and 2, three old roads, none from the sea, few and short bridges - 24 bridges over 340 px of water on the current generator) and `tests/land.rs` (about 34 s; a steppe round the start - no tree within 160 px of it, forest further out - on open land and in a valley; the walled maps, valley and passes on 4096 and 8192 maps: no sea, every old road's gate and every way of the dead can be walked to from the start, under 5% of the land cut off, the valley's ranges along the north and the south with its road from the west and the dead from the east, mountains over 45-70% of the map, a range along 40-95% of its east side, its start 35% of the side in from the west and under 15% of its land shut in (its bays), the passes with three or four ways in and ranges along 50-70% of the map's edge; and on 8192 maps of open land: on one of each kind of map every old road's gate can be walked to from the start, the mountains wall off under 5% of the land and cover under 20% of the map; on two maps of each kind with a sea, at least one fjord, the sea under 15% of the map and never within 1,000 px of the start; and on the two inland kinds, streams: a wadeable stretch is walkable, none spans more than 340 px, and there are some):

1. Foot traffic wears an unbroken, narrow path.
2. Crops spread only within reach, grow through their stages, give way to a building, and are reaped.
3. The land is read correctly for the farm aura: soil, a neighbouring farm, rock.
4. Routes go around buildings; a newcomer reaches the town hall.
5. Villagers build what is marked, and found a house and a farm on their own.
6. Foresters, hunters and miners bring in their goods - the hunters meat and hides, by way of their lodge; a mine needs rock in reach; a warehouse adds storage.
7. Households have children; houses hold at most two adults; children do not work.
8. On poor land a farm fences a pasture by itself, pays for it in wood, and stocks it.
9. A patch of forest cut bare grows back by itself.
10. The same seed and actions give the same world.
11. Grain goes to the mill and comes back as bread; fishers land a catch; a dock needs water; the hall keeps a watch.
12. Travellers come by, most walk on, and they buy at the market.
13. The work order fills the top trade first and draws people from the ones below.
14. A river blocks the way until a bridge is built; a bridge must cross water.
15. Nobody needs water: with none in the stores a house far from any stays lived in and nobody dies but of old age; nobody keeps a well.
16. The spinner spins wool in summer, down to what the coats keep, then hemp; with no spinner the farmers leave the hemp alone in winter (`a_spinner_spins_wool_then_hemp_and_the_farmers_no_more`; until 2026-11-29 the farmers spun it).
17. A dock fishes water far out from its pier.
18. At the start, settlers mark out houses, a fire pit and a forester's besides the hall, and at most a quarter fell trees.
19. Farms side by side split the land and each still sows a full field.
20. A farm clears forest on its land in autumn and winter.
21. Loose stones are mined, each whole in one trip, and do not come back.
22. A forester far from the stores gets a storage yard.
23. Every store keeps its own goods; the village totals are their sum; the hall among houses pulls wood and bread from a store standing alone.
24. Horses eat only hay: with grain but no hay they go unfed and do not work the mine; in spring they graze their pen.
25. Farms make hay while there are horses to feed.
26. A brewery fills a barrel with every batch and brews nothing without; barrels add room for food.
27. A carpenter's makes barrels and carts from wood; and its targets stop at what is used: 300 people with one main store want no more than 20 barrels and 4 carts, and a logistics center wants its horse carts most.
28. A yard with only a forester near empties its wood toward the houses, until told to keep it.
29. A warehouse beside a mill pulls grain, and haulers supply the mill.
30. Settlers come in groups of a morning, with children and (for ten) a wagon; travellers two or three together; nobody sets out after dark.
31. A group far from the village at bedtime camps, and walks in next morning.
32. Some villagers are up before the common hour and some abed after it; people who meet by day stop to talk briefly, never at night.
33. People sit on the benches round a fire; millers and bakers take breaks on the bench outside, but not while food is short.
34. People go and watch a building go up; when it is finished a crowd stops to look and its flag is raised; after dark children at play keep to their porch.
35. Haulers stock a market while a stall is minded, and bring nothing to one that is not.
36. A hauler takes a cart where it loads and carries three loads; no cart is lost or made.
37. Logistics haulers take horse carts while fed spare horses are free, hand carts without.
38. A farm founded mid-spring sows a full field at once with no wood for its pen, and harvests; a farm in the forest sows its first spring, the trees it fells logged as its wood (its card).
39. A new mine in the forest clears its horse gin and pen first, for wood, and then digs.
40. A horse farm clears its pen, breeds, and delivers horses to a mine short of its pair, keeping its own breeding pair.
41. Travellers tie their horses at the rail behind the tavern, with hay from the stores if there is any, and all the same with none.
42. Villagers set up market stalls in pairs: single stalls minded by one, side by side, close among the houses.
43. A cart's wheels wear ruts; feet alone wear none.
44. Children take up several games, and do chores that bring something in.
45. The dead lie where they died; the gravedigger fetches them and buries each in the graveyard under a mound with a cross; two years on the graves sink and are gone, their plots free again.
46. Haulers with carts cart several of the dead at once to the graveyard's gate; the villagers found a graveyard well out of the town.
47. Lightning strikes the ground about once a year.
48. A bucket line puts out a house struck by lightning when there is a well near; with no water in reach it burns down.
49. A forest fire burns a small patch round the tree struck, and nothing beyond its reach.
50. Marking the town hall marks a well tight against its wall.
51. A graveyard holds about twenty graves.
52. Nobody teleports: in a village with a dock, a farm and a mine, through two summer days, nobody moves more than a quick step in a tick (soldiers and horses on their way are checked in their own tests).
53. Raids come from the east first, then the south or north, then any side.
54. A company keeps its order: holding it stays; on guard it goes out against the dead within 500 px of its post and comes back; attacking it stays on attack with none of the dead about, goes out after the dead anywhere, then stands where it is, still on attack; sent home its soldiers go in, and ordered out again they meet at the rally point; moved, it marches there.
55. A company standing at its post pitches a camp at night, is fed from its kitchen tent by the haulers, and when sent home it strikes the camp; the kitchen tent is emptied and taken down.
56. A wall across a road gets a gatehouse by itself, on the road, the way running on through it; a road along under a wall gets none.
57. With the stand-in for the player on, a village nobody plays raises a garrison, hires a company and puts down its first raid.
58. With no horse farm, horses brought in go to a farm until it keeps two, the rest to the hall, walking there.
59. (Dropped 2026-11-26 with the war stable and its riders.)
60. A wall sealed against a ragged rock face: its end carried into the rock, none of it painted on rock, no gap between end and rock. A section pulled down takes only its own pixels and opens the way only there. Walls are refused over a house, across water, too short, too sharp; a second wall started near the first's end joins it exactly.
61. A building placed flipped stands mirrored (a horse farm's barn on the other side); symmetric footprints are told apart.
62. A moat dug along a bent wall with a gatehouse lies outside it, with a gap before the gatehouse and the way out open.
63. The next raid is foretold: its day, and the east for the first ones, then the south or the north.
64. Goods are carried to where they are used: with nobody to carry, a fire pit stays dark and a site bare though the hall is full of wood; with people, the logs are carried out and the site goes up.
65. A path round a farm does not stop its field: it is sown on past the path, the path left bare, by two sowers at most.
66. A smelter makes iron ingots from ore with coal carried to it, none without coal.
67. A charcoal kiln is filled with wood by its burner, lit once full, burns four days (its burner let go meanwhile) and leaves its coal.
68. A far mine gets a storage yard close by and a house beside it (a small yard until 2026-11-22).
69. A wall laid straight or bent shuts the way with no gap, each pixel in one section; a bent one passes its bend point; a gatehouse cut in by hand opens the way.
70. The wall tool, driven as a player would (press, drag, let go; drag the middle marker; Enter), lays the wall drawn, bent through the marker; drawn out in three lengths (a drag, then a click each), nothing is laid until its window's BUILD builds all three (a right click builds nothing; picking the wall closes the build list), a joint dragged taking both its lengths along, and Esc drops it all (`a_wall_is_drawn_out_in_lengths_and_built_at_once`).
71. (Taken out 2026-11-23 with the wooden wall, which the dead climbed at a crawl: see the stone wall's test, which now also checks the living cannot get past.)
72. A workshop's product switched off is not made there (a carpenter with barrels off makes something else, or nothing), and on again it is.
73. Smoke rises from a cottage's own chimney, whatever its shape and mirrored or not.
74. A miner drives the mine's own horse cart to the store once a load waits, and brings it back; haulers leave that mine alone.
75. In every layout (the smithy's yard beyond the forge, the brewery's three vats), every spot of a workshop's work yard (smithy, weaponsmith, smelter, carpenter, leatherworker, tannery, brewery, arrowsmith, mill, bakery; the well's round it, the horse farm's and the mines') is on the yard floor (but the miller's indoor spot and the well's), every leg of the round is open, and every spot can be reached from the door as the workers go (straight, or by the round's earlier spots or the route points), mirrored or not, at every turn, the middle on a pixel's middle or corner.
76. Two smiths walk their round of the work yard - at least three spots each, never jumping, never making for the same spot - and tools are still made.
77. A company is hired: nobody enlists before it, nor with no coin; it fills from the villagers, the jobless first, each taking a sword from the garrison, puts on iron at the garrison, and meets at the rally point formed up, on guard; a garrison raises no more than it houses; disbanded, the soldiers walk home and are villagers again, their swords back in the store.
78. Two companies joined become one, the swordsmen in front and the bowmen behind at the first one's post; a company that has lost soldiers fills back to its size by itself (until 2026-11-24: not till rehired).
79. When the dead come near, companies on guard go out, put them down and go back to their posts; no soldier jumps.
80. The army's interface driven as a player would: a click on a garrison opens its panel; `-` and `+` move the size five at a time, never under five nor over sixty; `HIRE` raises the company and picks it out; a click on a soldier picks out its company; `HOLD`, `MOVE` and a click on the map, `JOIN` and a click on another company's soldier do what they say.
81. The war panel's list (the chamber of war's until 2026-11-26): a click on a company's name takes the view to it and picks it out; a company that lost two fills back to its size by itself, no `REHIRE`; `DISBAND` asks, and on a second click the company is gone and its soldiers are villagers again.
82. Soldiers are not lost among houses: a company two ranks deep with bowmen, marched through a crowded village of houses with kitchen gardens to a point beyond it, into its midst and back out, has every soldier in their place each time and none on a building or a garden, and nobody jumps.
83. A farm's silo and shed go where there is room: with a warehouse close on one side neither is put there; on open ground farms come in more than one layout.
84. Soldiers take the stairs onto the wall: a company of swordsmen and bowmen moved onto a wall goes up by a stair and stands on the walkway round the point, swordsmen on the outer half and bowmen on the inner; no step longer than their pace, the faces crossed only at a stair, nobody on the wall but by it. No stair is left under a gatehouse cut in by hand.
85. Up on the wall, out of reach: one of the dead held at the foot of the outer face within a blow of a swordsman strikes nobody in 600 ticks; a bowman up there shoots at the dead 1.15 times `BOW_RANGE` off.
86. Soldiers on foot go by the gatehouse: a company sent to a point beyond a wall never stands on it, goes through the gatehouse and gets there.
87. A company makes camp at nightfall: behind its line a tent for every two, the ring tents facing their fires, a kitchen tent and a wood pile, every piece up (every fire among them); all but the watch of two asleep in the night, everyone back in their place in the line in the morning; nobody jumps.
88. A camp goes to a clearing near by if there is one; with none, in the wood, no tree is left standing on its pieces and the fires are lit with the wood felled.
89. A camp is struck before the company moves: the tents are down before its anchor leaves the post, and it gets where it was sent; with the dead 300 px off no camp is made.
90. Bowmen on guard with no camp, their quivers emptied, go for arrows to their garrison or an arrow supply near by and come back with some (until 2026-11-21 they refilled only at a camp's kitchen tent, and never without one).
91. A company posted on a wall camps on the wall's inside, every piece of it.
92. A camp that stays grows a fence on its third day, watchtowers on its fifth and crates and barrels two a day up to twelve; left behind, it is half rotted halfway through six days and then gone.
93. A tower has its own crew: staffed, `TOWER_ARCHERS` (10) bowmen raised for it stand up on it and shoot past `BOW_RANGE`; they take no orders and, disbanded, are let go. A tower with no crew is manned by 10 bowmen of a company posted by it, and no guard goes up.
94. A tower set down by a wall goes onto it, facing in with its door inside; no wall section keeps a pixel under it, the way through stays shut, and the walkway runs on through it.
95. Piles show the stock: a mill's bay its grain and flour sacks, no more than it has room for; a half-full warehouse half its crates; and every pile (mill, bakery, brewery, smiths, smelter, tannery, well, stores, dock, logistics center, market) lies on its building, in every layout, mirrored or not, at every turn.
96. The breeders go round the horse farm by the gate in the pen's fence: into the pen and back out to the front, never over the fence, never jumping.
97. A dock's smokehouse stands on the bank: placed on dry ground it smokes from there; where it would stand in the water that layout is refused and the plain dock is chosen.
98. A tannery tans hides into leather, three at a batch, with a unit of wood carried to it for each; with no wood it makes none; leather in store does not stop it, only having no room for more.
99. Hunters from a lodge in the town walk out to a wood and hunt only under its trees; no two spots on the lodge's list are within `HUNT_SPACING` of each other.
100. A giant at a wall sealed against rock clubs a section down and walks through the gap, never standing on the wall; nobody works on the broken section while the giant is within `REPAIR_SAFE` of it, and once the dead are gone the builders raise it again.
101. Giants come by chance from the fourth raid: none before it; over forty maps, raids with none, with one and with several; from `GIANT_ALWAYS` on, always at least one.
102. Swordsmen and bowmen called out against a giant bring it down.
103. On a windy autumn day kites go up only over a meadow, with no tree, building, porch or fence within 12 px of a child holding one, and on average under one child in ten at play holds one.
104. A ballista staffed with its own crew of two: the first harm to a giant walking in is a bolt's (10), struck beyond a tower bow's reach, and the giant is brought down; with no bolts it never shoots; no town guard ever takes it up.
105. An arrowsmith with a ballista to keep makes bolts, and the haulers carry them to the ballista.
106. A swordsmen's company posted by a ballista with no crew sends two of its men to work it, and they strike the giant that comes with its bolts (since 2026-11-23 no longer "brought down": the crew leave the ballista for the melee, whose outcome turns on where the giant comes in).
107. A tower's and a ballista's own crews eat from their stores, which the haulers keep in meals: a week on, both crews are whole and none has starved.
108. The sim notes what there is to hear: in a fight with the dead, bows loosed, arrows striking and the dead falling; unheard, only the latest are kept.
109. A baker leaving the bakery of an evening, with bread there and room in the home pantry, carries a load home, and it goes into the pantry.
110. Villagers put town buildings where they belong: a carpenter and an armory by the smithy, the first smithy just past the houses toward the forester, a bakery and a barn by the houses and farm - never by a far-off lumber yard.
111. A house marked in a patch of forest keeps its trees: its builders fell them first, nothing goes up till the site is clear, then it is built with no crown over it.
112. A starred site is built before the rest: with two free hands, a far site starred stands sooner than unstarred, though the near site has its wood on hand; its star goes once it stands, and a building that stands cannot be starred.
113. Two groups within 140 px of each other at dusk camp as one: the group nearer the map's edge walks to the other's camp; a group far off camps alone; in the morning all go on.
114. The homeless pitch tents, two to a tent, round fires beyond the town's edge and sleep in them, still counted homeless; with nobody left, the tents and fires are taken down by the second noon.
115. A hauler's four places are filled before any other trade (after the town hall's watch), no temps; its haulers stay on with nothing to carry.
116. The logistics center's haulers bring wood in all day on foot with no carts, by hand cart with six, by horse cart with six, by both with three of each - nearly every load by what there is - and carts bring more in; horse carts with no horses keep nobody walking back for them, the haulers carry on foot.
117. A fishery set down by a lake facing away from it turns its pier to the water, lays its deck over the water along the edge both ways from the pier, and lifts it when pulled down.
118. Zooming out keeps the pixels: the wheel steps 4, 2, 1 screen pixels to a world pixel, then 1:2 to 1:8, each step twice the world across, the spot under the mouse kept; a change of the pixel size or the finest allowed keeps the step.
119. Every good has one place in the top bar: on its own (wood, stone, coal, iron), in the food, in the arms, or among the other goods.
120. Weapons before armour: for a garrison alone a weaponsmith's makes swords first, then shields, and no mail till the stores hold 10 weapons.
121. A forester's hut fells two days, setting no saplings, then plants a day round the spots felled, felling nothing; with the stores full of wood it plants on a felling day too.
122. A store's site finished with wood left over counts that wood, and pulled down takes no more than that with it.
123. With the wood all in, a forester's hut keeps its foresters planting the ground it felled, then lets them go.
124. The tree map: a felled tree takes its whole crown, its neighbours' crowns stay whole, and a gap is left where it stood.
125. A forester's felled tree lies with its crown gone and no wood made, until the same forester has chopped it up there; then it is gone from the map and the wood is made.
126. The trader: on the day due, of a morning, three horse carts each pulling a wagon drive in and camp in a ring of their wagons outside the town, a fire and two tents inside, their people off to the village and staying there, none on the road out two days in; four days on they drive out the way they came, the camp struck, the next due 6 days later; no cart ever moves more than a horse cart's step in a tick.
127. A weaver weaves yarn into clothes in autumn, and everyone fetches a set; in winter one with nothing warm walks slower than one dressed and gains a cold more a night in an unheated house.
128. A deal with the trader: 20 tools for 40 coal - refused before it camps and for more than the town has; the difference paid at once, the coal set aside, one deal at a time; the tools carried to its yard, the coal handed over and carried home, the gold exactly the deal (and beds); the yard taken down once it is gone; a trader that traded well comes back with a pair more. And: what is bought is handed over the dearest first (a coal waits behind a sword); a deal undone keeps the trader past its time but no longer than TRADER_WAIT, and the gold on account comes back.
129. A sheep farm's flock grows with lambs in spring to 16, is shorn a unit a head over any 7 days, a few a day (16 wool in the first 7 of summer, never all on one day; once a year in summer before 2026-11-25), and thinned on the first day of autumn to 12 for meat and hides; in winter, with no hemp, the spinner spins wool into yarn (the farmers until 2026-11-29).
130. With no garrison wanting armour, a leatherworker makes coats from leather and wool; villagers take coats before clothes; in a house with no fuel a coat keeps a cold off a night.
131. The dead wreck the trader's carts: three by its camp wreck one, lying where it stood with its share of the goods lost, and the next caravan is a pair smaller.
132. The trading post: the caravan camps beside it, with no yard of its own; the tools sold in a deal are carried to the post and paid for.
133. Hounds come from the second raid, more as raids go on; one runs down a villager out in the woods, and at a wall across the way it runs along the wall and never gets past.
134. The trader's rarer things, in a deal (no hemp seed: the town has it): two horses led off toward a stable; mercenaries, which every caravan brings - five swordsmen in leather as a company of their own (MERCENARIES, no garrison though the barracks has room), paid at once, at their post before the town hall, putting down four of the dead, unfed and costing nothing a day, and after MERCENARY_DAYS walking off the map (no jumps; gone only at a gate) - and hops seed, which the town lacks to begin with.
135. The war map flags a broken wall section, a garrison raising soldiers without their kit, one with soldiers and no food, a tower low on arrows - and each flag goes once put right.
136. Raids grow with the town and with every raid, about twice a year on, without end - on normal half as many again and on hard twice as many from the first raid, and growing faster; a day's newcomers are 15.6 and 13% of the town (12 and a tenth before 2026-11-21).
137. Households with a cottage's needs met grow happy day by day; without water and warmth in winter, unhappy; a tavern a short walk away lifts one.
138. A town of happy households grinds more at its mill than one of unhappy ones, draws more newcomers, and tiled houses pay more taxes.
139. With no one left alive in a real game the town has fallen: the day kept, no more newcomers, its score its record; the table keeps the ten longest-held towns, longest first.
140. A caravan that must camp in the forest: its people and settlers fell the trees on its ground, by day too, and the fire goes up once it is clear.
141. Every house starts under thatch; a household happy a season with its cottage's needs met earns its house shingles - the wood carried there, a roofer's work - and no house reaches tiles without a kiln.
142. A household unhappy two seasons stays while one of the dead is on the map, then packs up and walks out once it is gone; the house is left empty, taking in nobody meanwhile; one packing up, kept by the dead and happy again meanwhile, stays.
143. Carrion crows come from the fifth raid; one flies straight in over a wall's ditch to the soldiers on it; among a company swords cannot touch it, and the bowmen's arrows bring it down.
144. The top bar's day: yesterday's change in gold, and the town's average contentment and how many houses go without each need, as its houses have them.
145. A necromancer comes from the eighth raid; it walks to the fallen lying near and raises them as skeletons one at a time, and steps away from soldiers come near.
146. From the tenth raid a share of the skeletons wear iron, growing to half; wooden arrows glance off them, iron ones bite about one time in three.
147. A clay pit is refused away from water and the villagers mark theirs at the bank nearest the town; it digs clay, the tile kiln fires it into roof tiles, and a shingled house earning its tiles gets all ten and goes up to tier 3 under tiles.
148. The status overlay (R held): a building on fire shows fire, a workshop nobody works at shows it, a house nobody lives in yet nothing.
149. The bloated dead come from the twelfth raid; one makes its way to a wall and bursts there, knocking the section about; one cut down near a house bursts and sets it alight.
150. A potter makes pottery of clay in store, and a shingled house's household fetches a piece and carries it home - its need met for three years - while a cottage takes none.
151. A garrison (a war stable until 2026-11-26) is brought food from the town hall holding only a little bread and fish and many potatoes.
152. A hauler weighs a load by the most wanted for the walk: ten wood 30 px further before one wood near, five near before ten far off, more for a cart.
153. The status overlay (R held) counts two houses on fire in its strip; a click on the count takes the view to one and then the other; a click on a sign opens its card (`tests/menus.rs`).
154. Tab with R held goes through the status overlay's layers and round again; without R it opens the town screen (`tests/menus.rs`).
155. A horse farm cannot be marked before a hay cutter is built - its site is not enough (since 2026-11-26); a smelter names the first of its two needs; houses, farms, foragers, foresters, hay cutters, pig farms and stone quarries are open from the start.
156. A pig farm's herd does not grow with only meat in the stores, and grows on potatoes: pigs eat any food but meat.
157. People keep to the road there is: an L of road from the hall round to the houses - no more than one walker in 25 off it across the corner (8% before 2026-11-20), and the road stays worn. (With it: a forester never chops in the other hut's area; a hunter's list holds only spots under trees as they stood when claimed.)
158. A click does not turn a house: a clean click, the mouse slipping just short of `DRAG_AIM`, or W held (the view moving) while the button is down all place it facing as held; a drag of `DRAG_AIM` and more aims it, and the next house keeps that (`tests/menus.rs`).
159. A villager says what they do and why: a builder that it builds the fire pit, a site needing hands; an idle one that there is no site, and no felling needed.
160. Hunters and foragers do not stack: no hut works beyond 250 px (`WOODS_REACH`); three side by side make at most 2.2 times one (about 1.25 hunting, 1.7 gathering; 2.7 before 2026-11-20); one with no woods round it makes under a tenth of one by the woods (nothing).
161. Stores full of wood, logs waiting at the forester's hut: a new barn or yard is marked by the hut.
162. Free hands at the hall with no tree in its reach walk to a forester's hut with trees in reach and fell there, three or more at once.
163. A trading post is the trader's ground: fenced round its ring but at the gate (and beside the shed), its fire and two tents standing from the day it is finished; a caravan drives in by the gate and camps there, the fire lit; when it has gone the fire and tents still stand, the fire out.
164. Soldiers' loads go before civil ones: a free hand takes a tower's arrows before the wood for a nearer fire pit that has run out.
165. Soldiers eat before households: with the stores empty of food, a garrison's soldiers are fed from a house's pantry two midnights running.
166. In war the war workshops are staffed first: with too few hands for every workplace, an arrowsmith gets all its places once the dead are about, and fewer in peace.
167. The town hall's button at the top of the left-hand buttons opens the hall's card and the town plan beside the buttons; a second click closes them (`tests/menus.rs`).
168. A villager who has not eaten for days starves wherever they are, the stores full: one cut off from food since five days back dies, the others live.
169. A workplace put first: its PRIORITY on, a mine the plan wants nobody at (stone in store) takes all its places from the farm above it in the work order; switched off, the farm takes them back. The coal and iron mines come before the foresters in the default work order (`a_workplace_put_first_is_filled_first_and_full`).
170. The available workers in the top bar, clicked, open the work order's panel; clicked again, close it (`tests/menus.rs`).
171. A mine's card ring tells the truth: with one miner it comes round to full just as a batch of five comes up (nothing between batches; two batches in two days), and starts again; a charcoal kiln's stands at a quarter a day into its four-day burn.
172. The food outlook: the stores and pantries against a meal a day for everyone, nothing made before the first winter; a year on, the hunters' winter catch eaten first; as much made as eaten, it lasts (`the_food_outlook_reckons_against_winter`).
173. Thunder follows a storm's flashes, and a ground strike is heard once, as the strike's crack (`thunder_follows_lightning`).
174. A building the player places is built as its blueprint showed it: a brewery and a smithy placed where the ground would suit their other layout are built in the first, as the blueprint (`a_placed_building_keeps_its_blueprints_layout`).
175. A yard and a barn hold one total, one to an item, shared by their goods: a yard 600 (all wood, or half and half of two), a barn 1,000; carts in slots of their own besides (`yards_and_barns_hold_one_total_shared_by_their_goods`).
176. Shepherds walk their round: at a sheep farm and a pig farm turned four ways, a shepherd reaches the hay rack at the pen's gate, a sheep out in the pen and the trough before the shed within a day.
177. A woodcutter's wood a day on its card is the last seven whole days' felling over seven (`Building::per_day`).
178. A carpenter's order is made one of each ordered good in turn, each order counting down, and then it goes back to what the town wants (`a_carpenter_makes_its_order_then_goes_back_to_the_town`).
179. The goods table's production and consumption are what came in and was used a day over the last four days, the arrows the latest two against the two before (`Game::flow_per_day`).
180. A camp is never in an animal farm's pen: with a sheep farm's pen just where a company's camp would go, it goes elsewhere, its ring clear of the farm's ground and no piece in its pen or lane (`a_camp_is_never_in_an_animal_pen`).
181. An inn serves the houses within a 20 second walk of it, not those beyond; their drinkers go to it of an evening - an alehouse, with 4 beds and half a tavern's seats ; the latest of its drinkers is still out a little before their evening ends, `INN_LATE` past their own bedtime, past midnight (`an_inn_serves_the_houses_a_walk_away`).
182. A weaponsmith's and an arrowsmith's make their orders, though the garrisons want nothing: swords, a shield and bows ordered are made; a barrel cannot be ordered there.
183. A trading post off the trader's road, no straight drive to its gate, is still its ground: it drives into town and on to the gate, camps in the ring and leaves again (`a_trader_drives_through_town_to_a_post_off_its_road`).
184. The trader can be sent off: not before it has come; camped, it packs up within the day, well before its time (`the_trader_can_be_sent_off`).
185. Horse carts waiting in a yard, as the carpenter's do, are fetched to the logistics center, and its haulers drive them.
186. A hauler upgraded (its wood, stone and bricks brought and built in; every upgrade takes at least 40 bricks) takes twice its haulers, and the most allowed there (- and + on its card) holds: those over it are let go.
187. Mercenaries make camp, a kitchen tent pitched, but it asks for no food and nothing is carried to it.
188. The dead rise at the map's edge on a 4096 map (over 1,900 px out), walk at their pace while the view is on them, and out of sight hurry into the town's reach (RAID_DISTANCE) within 300 ticks; then on to the town, setting it alight.
189. A garrison raises no more than it houses: twelve companies of five fill a barracks, a thirteenth is refused, before and after they come.
190. A disbanded company hands in all its gear: shields and mail into its garrison, swords it has no room for to an armory; with no armory, into the garrison over its room.
191. The villagers' speed (`tests/npc_speed.rs`): the same town run with each thing made faster switched back to the plain way (`Game::plain`) comes out the same game to the pixel; asking after a kind of building reads its list (5x at least), the stores' room is added up over the stores and from a table (5x, 2x), the farms' neighbours are looked for among the farms (3x), a store's room for every good is added up once (2x); the lists follow what is built and taken down. An off-screen step's footsteps laid as one wear the ground the same to the pixel (1.2x), a way is traced into lists kept between ways (the same ways), a spot is checked against the few buildings that keep ground clear (the same answers, 10x), a good waiting where it was made is looked for among its makers (the same places, 5x). The walkers are moved ahead of the turns on all cores, their footsteps put down in bands: the same game on 1, 2, 3 and 4 threads, the marks in bands the same ground as one by one, and on 4 cores or more the walking a quarter faster at least. The figures on a town of 10,000 by hand: `cargo test --release --test npc_speed -- --ignored --nocapture` (`AF_VIEW=1` as in play, `AF_ONLY=16,32` a few switches alone, `AF_SIZE=8192 AF_HOUSES=6000` a town of 30,000).
192. Free hands pave the busiest path with the day's road stone: with no paving yard nothing is paved; with one (10 a day to begin with, a town hall refused as NOT A PAVING YARD) a worn path by the hall is paved, no more stone taken than the day's budget, a stone to 10 pixels (a load's last up to 8 more), walked at twice the pace; at 0 a day no more is paved, and the budget goes no higher than 100.
193. A barn keeps food and its makings and nothing else, a yard whatever a barn does not, the hall a little of all a barn does: every good has a place and none fits in both a barn and a yard (`a_barn_keeps_food_and_a_yard_the_rest`).
194. Horse carts are the haulers': the jobless carrying hay on from a hauler's center with fed horses and horse carts take a hand cart, never a horse cart (`only_haulers_take_horse_carts`).
195. Far from any store, a forager gets a barn beside it and a tannery a storage yard (`far_food_gets_a_barn_and_a_far_workshop_a_yard`; the small barn and small yard until 2026-11-22).
196. An animal farm's pen and the lane to its gate are kept from the day the site is marked out (a well refused in either), no pen goes on another's (a sheep farm back to back refused till the pens are apart), and two sheep farms as close side by side as they may stand both have their shepherds walk the whole round within a day (`a_pen_is_kept_from_the_start_and_neighbours_walk_their_round`).
197. An alehouse goes where the lived-in houses with no inn stand thickest: among eight houses, not by three far off; and with another inn's site among the first houses (theirs not yet counted as served), by the other eight, at least ALEHOUSE_SPACING from it (`an_alehouse_goes_where_the_houses_are_thickest_away_from_other_inns`).
198. A tower and a ballista (on a tower's structure: the same footprint) go onto a wall still to be built as onto one that stands - the trench under them cut away, the wall knowing them - and never onto a moat being dug (`a_tower_and_a_ballista_go_onto_a_wall_not_yet_built`).
199. A hauler goes by the most industry, away from other haulers: by four workshops rather than two, the second by the other two and 250 px from the first at least, and a third not founded where every spot is nearer.
200. Recruits fetch their own kit: swords from an armory and a shield straight off the weaponsmith's shelf, only as many enlisted as there is kit for; one whose shield is gone everywhere gives up, hands in the sword at the garrison and is a villager again, the company's place open (`recruits_fetch_their_kit_from_stores_and_smiths`).
201. Soldiers find their way round and keep to their side: a company halted on a riverbank, half its line over the water, every soldier in their place on this side; across by the bridge, every one with it; one put back on the near bank, round by the bridge 270 px off to their place (`soldiers_find_their_way_round_and_keep_to_their_side`).
202. A fire brigade's water cart puts out a fire with no water near: one volunteer and no bucket line, the cart drawn up at the house and pumping, the house saved within hours and the cart home again; two houses alight, the one cart puts out one after the other.
203. The villagers found a fire brigade among houses out of every brigade's reach, every one of them within its reach, and no second one after.
204. Nobody works in a burning building: a mine's crew leaves it when it catches fire, and nothing is dug while it burns.
205. The start message closes on its green OK, and a valley's, with what the town is for, fits a 320 x 180 screen; the town plan's X closes only the plan, the town hall card's X closes the card; the card dragged by its frame moves with its X (`tests/menus.rs`).
206. The villagers build only inside a town planner's build area (the hall plans none since 2026-11-27): with that of the planner beside the hall drawn in to 10% nothing of theirs stands more than 100 px from it, with it at 0%, or with the hall alone and no planner, they mark out nothing; the player still builds anywhere (`villagers_build_only_inside_the_build_area`).
207. A town planner takes the zones it is given: each spot the nearest planner's, the ground between areas nobody's; turns alike at weights alike, a fifth at a quarter of the other's weight, every turn at the other's 0%; with homes at 0% round the planner by the hall the houses go up round the other (a farm's own house apart); its one clerk; the villagers found no planner.
208. A town planner's build area on its panel (the town plan's, under its work, till 2026-11-27): a click on the build area's slider sets it, and held and dragged it follows the mouse; the zones stay as they were (`tests/menus.rs`).
209. A smelter goes midway between an iron mine and a coal mine 240 px from it, and beside the iron mine when the coal mine is 400 px off; (`a_smelter_goes_between_its_mines`).
210. Soldiers better their kit from a store close by while none of the dead are near: a posted company walks over to an armory for mail (one in leather hands that in), a tower's crew for leather and iron-headed arrows for its wooden ones; nobody goes with the dead in sight, nor from a store 600 px off; the company's garrison keeps its leather and arrows, not drawing the armory's (`soldiers_better_their_kit_from_a_store_close_by`).
211. A mass grave's two diggers dig the pit, fetch 23 of the fallen dead and throw them in: 20 fill it, it is covered and dug again, and the last 3 go into the new pit (`a_mass_grave_takes_the_fallen_twenty_at_a_time`). The `life` scenario shows its pit being dug, half full and being covered (`life_pit_digging`, `life_pit_filling`, `life_pit_covering`), its cart horse home, and a digger out with a cartload (`life_pit_cart`).
212. Tools are carried from the stores to a forester's, two a place and no more; with one a place it works half as fast again; a little work on a nearly worn tool wears it out there (`tools_are_carried_to_the_forester_and_worn_out_there`).
213. A bakery keeps a day's flour (108); a baker fetches more than a load at once with the bakery's own hand cart, never above the day's worth, and the cart stays the bakery's (`a_bakery_fetches_a_days_flour_with_its_own_cart`).
214. With every store full of swords, a weaponsmith's 15 wait on its shelf for a day: none carried off, none lost (`made_goods_wait_on_the_shelf_while_no_store_has_room`).
215. Three towns of the villagers' own on a 2048 map (seeds 1-3, since 2026-11-24: one town's growth is chance), ten days each: at least 20 cottages in each, four in five of them all in a block (half at least wall to wall in a row a pixel apart, a quarter at least back to back with the block's other row), no more than one garden in ten beside its house, and no building on another's door lane (war camps aside) (`tests/blocks.rs`).
216. A company called home and sent back to its post moves into the camp it left: the same kitchen tent with its arrows still in it, no second camp, its tents up again; sent 480 px off, it pitches a new camp and the old kitchen tent's arrows are carried to it (`a_company_moves_back_into_its_old_camp`).
217. On a walled map the dead come by its ways in: in the valley every raid rises at the east edge; through the passes the first two by the eastmost way, the next two by the second, and every one within 500 px of a way in.
218. The work order's panel: an arrow pair a trade, all on the screen above the build menu; the top trade has no up arrow; a down arrow moves a trade down a place, an up arrow up again; its X closes it (`tests/menus.rs`).
219. The smiths go where their work is wanted: a smithy by the storage yard four foresters stand about, not by the hall with one; no second one for the one forester left without, but one by the hall once three stand there, 400 px from the first at least; a weaponsmith and an arrowsmith within 120 px of the garrison (a swordsmen's and an archery range before 2026-11-26), and the next arrowsmith of a tower (`smiths_go_where_their_work_is`).
220. No next length is offered on a wall being drawn out: on open ground the next length follows the cursor; on a length already drawn (between its markers, and at its edge) none is offered and a click ends none; just off it, offered again; built, still the lengths drawn.
221. Scarce iron goes to tools first and the smiths do not multiply on it: of 5 ingots 4 are kept for a forester's eight tools, so no sword; a smith counts the metal on its own shelf, not another's; swords before mail though the mail is further short; no iron is brought for wooden arrows or to a smith with nothing to make; with no iron to spare and no ore neither another weaponsmith nor another smelter is wanted, with them both are - but no fourth weaponsmith for some 250 people; and the swords kept are the floor of 10 in an empty town, one for every tenth villager in a town of some 250 (`scarce_iron_goes_to_tools_first_and_smiths_do_not_multiply`).
222. The dead spread out: sixteen risen on one spot come in a band over 15 px wide, none within 3 px of another, and stand apart at the town hall; they wear the ground in a band 10 px wide and more.
223. A giant tramples the trees in its way: through a band of forest every tree whose crown came within GIANT_TRAMPLE of its feet is down with its trunk lying, no leaves under its feet, the trees off its way standing.
224. The sound list keeps what was heard in the order played, the newest first, a file played over and over on one row; a sound locked stays at the top past everything heard after; the play button asks for its file, a tune has none; ALL lists every file; the rows hold still under the mouse, a press on the list goes no further, and its buttons are on a 320 x 180 screen (`tests/menus.rs`).
225. The top bar's arrows: none and no bowmen with nothing in store; five sheaves put in a garrison and two bowmen hired there, every arrow counted where it lies - in store, at the garrison, or in a quiver - the quivers each to a tenth, and a ballista's bolts (`the_top_bar_counts_every_arrow`).
226. Villagers fetch spare bows and arrows: with no garrison, four bows in an armory go to four villagers, each with ten iron-headed arrows, two sheaves opened, none to the guard; with a garrison's reserve wanting them, none.
227. A villager shoots the dead then goes on: one of the dead within range brought down with some arrows left, and back to what they were doing; with two arrows and a tough one, both shot, the dead struck, then off to shelter. With arrows left and one of the dead come straight on, they shoot at it and run before it is within 24 px, never shooting with it closer.
228. An arrowsmith arms the villagers: with no garrison, three in four grown villagers have a bow and ten arrows after six days, made at the arrowsmith's.
229. The build menu by the bottom row: before the town hall 1 is the hall, not a speed; with no list open 3 is the third speed; `<` opens the homes and 2 picks the town house and shuts the list, the speed as it was; Z opens the food, Z again shuts it; Esc puts the building away and then shuts the list; a locked tavern is refused with its list left open. A `settings.txt` without `key layout = 3` has its keys left (`tests/menus.rs`).
230. The build tabs stay clear of the minimap and the left-hand buttons at 320 to 640 UI pixels wide (`src/ui.rs`, unit test).
231. A wall crosses a river 40 px wide, standing in it; drawn across 100 px of water or the sea it is laid on both banks and nowhere in the water (`a_wall_crosses_a_river_but_not_wider_water`).
232. One who has strayed onto a pixel of mountain, or of the sea, walks off it: slowly, as through water, where at no pace they stood there for good.
233. A forester's hut the villagers found about a town planner, in the middle of a town of houses 90 px out every way, stands at least 48 px from every home (`a_foresters_hut_by_a_planner_stands_out_of_its_town`).
234. A skeleton come to a sealed stone wall climbs over it where it stands, a giant held short of the wall or not, and the stone is never set alight (`at_a_stone_wall_a_skeleton_climbs_it_where_it_stands`; till 2026-11-29 it crowded by the giant, never onto the wall, and climbed only with no giant).
235. A road runs on through a gatehouse's site; a skeleton tears a section going up down to its trench; a gatehouse burnt out is a gap, open, and raised again (`a_wall_going_up_is_torn_down_and_a_burnt_gatehouse_raised_again`).
236. A wall pulled down section by section: its remembered end moves to the end of what is left, a shared end stays, an empty wall is forgotten and nothing new joins it (`a_wall_pulled_down_moves_its_ends`).
237. The key list in the window as it opens (320 x 180 UI pixels) has a scrollbar: its thumb at the top, a press on it moves nothing wherever the list stands, dragged to the bottom it shows the last rows, a press under it goes a page down; with room for every row there is none (`tests/menus.rs`).
238. A pinned card taller than the room under it (the town hall's, at 320 x 180 UI pixels) scrolls: the wheel over it to the end and no further, the zoom left alone; a good scrolled into view is clicked where it is drawn; the thumb dragged up scrolls it back (`src/ui.rs`, unit test `a_card_taller_than_the_screen_scrolls`).
239. A town of the villagers' own on a 2048 map (seed 2, of six the slowest to stone) has a stone quarry and 250 px of stone road by midsummer, day 12 (`tests/roads.rs`; 300 until 2026-11-25, when a fifth less stone was mined).
240. A click on the town hall with its settlers crowded round it pins the hall's card, not a settler; no build area is ringed, the hall planning none (`src/ui.rs`, unit test `a_click_on_the_crowded_hall_pins_it`).
241. A mine's yard holds four slots (2026-11-24, with its fourth miner): with three slots' worth waiting its miners still have work, with four it is full (`a_mines_yard_holds_four_slots`).
242. Swordsmen break the line to fight: three of the dead close before a posted company, at least two swordsmen leave their places for them, the line does not wheel about, the dead are cut down, and every swordsman is back in his place after (`swordsmen_break_the_line_to_fight`).
243. Two swords at a weaponsmith, under a slot's worth, with a house site waiting: both reach the armory, not the nearer town hall, before the house is built (`arms_at_a_smith_go_to_the_armory_first`).
244. Arrows by the arrow: 45 typed into an arrowsmith's arrow order is three sheaves, and its tip shows 60 more ordered (`src/ui.rs`, unit test `arrows_are_counted_by_the_arrow`).
245. A fishery is no way across: by a 20 px river narrowing to 4 or 2 px beside it the far bank stays out of reach; on a 12 px river none is placed (THE WATER IS TOO NARROW FOR A PIER) (`a_fishery_is_no_way_across_the_river`).
246. One of the dead in the town finds its way round a pond of 30 x 70 px to the house beyond and sets it alight (`tests/audit_proofs.rs`, `the_dead_find_their_way_round_a_pond`).
247. With one of the dead standing 50 px from the hall's door for a week, out of reach on an islet, villagers hide, those a day without food slip out to eat, and nobody starves (`the_hungry_slip_out_of_hiding_to_eat`; before, 68 did).
248. Two cottages joined into a town house: nobody keeps the gone cottage as home, and the town house's residents are the villagers living in it (`tests/audit_proofs.rs`, `the_joined_cottages_household_lives_in_the_town_house`).
249. No building shuts its own door: 28 kinds, each layout, at 19 headings and four places against the grid of cells - the cell its door opens onto is open to walking, with a way out (`tests/audit_proofs.rs`, `no_building_shuts_its_own_door`; 39 were shut).
250. A bakery pulled down while a baker is out with its hand cart: the baker does not stand with it, and the cart is in a store within the day (`a_gone_workshops_cart_goes_to_a_store`).
251. Eight wood left in a barn, which keeps none, is carried to the hall's yards within a day, none lost (`wood_left_in_a_barn_is_carried_to_a_store_that_keeps_wood`).
252. A villager with a crow 54 px off runs past a store yard 30 px away to one 76 px away under a manned tower's bows; from a skeleton, to the nearer (`from_crows_villagers_run_to_shelter_under_a_tower`).
253. A tower pointed at: its reach ringed in gold, another tower's paler (`src/ui.rs`, unit test `a_tower_pointed_at_shows_every_towers_reach`).
254. One kept 600 px from home through every evening of five days, the pantry full: they eat when they come home, and are never more than a day without (`one_home_late_still_has_supper`; before, they starved).
255. With every store empty and a market 500 px from the houses kept stocked, nobody starves in a week (`with_the_stores_empty_people_eat_at_a_market_however_far`; before, they went 3 days without and starved).
256. Of 70 guests five days in the town some stay, and none of those starves of the visit (`a_guest_who_stays_does_not_starve_of_the_visit`; before, 16 of 22 did, beside 5,000 food).
257. A horse farm's count toward its next foal is not goods waiting: with no horses wanted it is not wanted, its pair unfed short of hay, never full; a mine with no miners wanted and a slot's worth left is not wanted, with four slots full (`a_horse_farm_breeding_is_never_full`, `a_mines_yard_holds_four_slots`).
258. A full mine with its own horse cart out, and no miners, is fetched from by the carriers within a day (`a_full_mine_is_fetched_from_by_the_haulers`).
259. Every workplace on its own (`tests/workplaces.rs`, about 5 s): the three mines, mill, bakery, smelter, smithy (with a forester's hut whose hands want tools), tannery, leatherworker, weaver, clay pit (by a pond), tile kiln and potter, each put first in a town of its own with what it uses in store, for three days: at work some of the hours, and in those making no less than half its card's figure for the hands it had (`every_workplace_makes_its_goods`).
260. A pig farm with a flock is heard as pigs, a horse farm with horses as horses, neither with none; an inn's crowd is those by the alehouse, not those by the hall (`src/audio.rs`, unit test `pigs_horses_and_an_inns_crowd`; the new beds, takes and tunes are in `the_town_has_its_sounds`, `buildings_have_their_sounds` and `the_town_has_its_tunes`).
261. No neighbour shuts a door: a house or a town house every 12 px round a stone quarry, a fire brigade and a farm, at five headings - 120 ticks on both doors' cells are open to walking (`tests/audit_proofs.rs`, `no_neighbour_shuts_a_door`; before, 16 of 2,975 pairs were shut, a house's door on the mine's horse pen). And test 8's neighbour, `a_pasture_is_never_fenced_round_a_house`, now asks that the house's door is walked to from the hall: the fence used to stand on its cell.
262. Eight guests at an alehouse over two nights: they sit more than 5 px from its door, and each takes a bed within 3 px of it (`a_guest_walks_to_the_inns_door_to_bed`; before, from 16.9 px off: gone from the table, at the door in the morning).
263. A second bridge marked out half over a first, a tree at its far end: its builders cannot walk to the tree, leave it, and the bridge is built within eight days (`a_site_whose_tree_cannot_be_walked_to_is_built`; before, 0 of 9,600 for as long as the game ran).
264. One of the dead in the town with a mass grave nearest and a barn beyond: it does not make for the grave, sets the barn alight within the day, and of six villagers beside the grave none hides in it (`a_mass_grave_is_neither_tinder_nor_shelter`; before, it stood at the grave and 8 hid there).
265. A hound in a town of a hall and three barns with nobody about: over a day it is never more than 1,200 ticks in one place (`a_hound_in_the_town_roams_from_building_to_building`; before, 5,600 and counting).
266. A group that spends a night in camp on its way in is not a day without food on the road (`newcomers_on_the_road_do_not_go_hungry`; before, a day hungry as they broke camp).
267. A panel pinned by the pin beside its X closes only by its X: the statistics stay open on Esc, which goes on to the game menu; the town screen unpinned closes on Esc, pinned neither on Esc nor on Tab (`a_pinned_panel_closes_only_by_its_x`).
268. The town hall's card pinned is held; a storage yard's then opens beside it, apart from it; a good clicked on the held card sets its flow at the hall; Esc closes the yard's card, never the held one; the held one's X closes it (`src/ui.rs`, unit test `a_held_card_stays_and_the_next_opens_beside_it`).
269. The title's scene, dry and in a thunderstorm as asked: its tavern, fire pit, dock and houses stand - fifty houses and more, the hall, market, mill, smithy, bakery, stores, a well, an alehouse and towers, turned at a dozen headings and more with few square to the frame, the road swinging 40 px and more across the town, a hundred and fifty people and more; and since 2026-11-27 a ring round it for a 3840 x 2160 screen - sixty buildings and more beyond what 1920 x 1080 shows, three farms and more, 30,000 px of fields, the town reaching all four edges of `TITLE_FRAME`; a stone wall on the east with a gatehouse and a garrison, its company of swordsmen up on the wall from the first frame, never coming down and walking 100 px and more along it; for three minutes it stays at dusk, nothing burns, nobody comes or goes, and horse carts pass (`tests/title_scene.rs`).
270. Forty newcomers waiting and a day of food a head: they come all the same, a group at least in two days (`those_waiting_to_come_come_whatever_the_stores_hold`; from 2026-11-24 to 11-26 none set out under the food bar).
271. A forager's card charts its food with today's 3 as the last bar, and the statistics panel's food counts it (`src/ui.rs`, unit test `a_foragers_days_end_with_today`).
272. A mine's card: its horses as a hay block, +0% with none, +50% with a fed pair (`src/ui.rs`, unit test `a_mines_horses_are_shown_as_its_tools`).
273. A chart of the days pointed at names that day alone - today so far, yesterday, n days ago - and the year off its bars (`src/ui/card.rs`, unit test `a_days_tip_is_the_day_pointed_at`).
274. Every garrison - the garrison, the tower - is open with nothing else built (`every_garrison_is_open_from_the_start`; locked till a war stable stood, 2026-11-24 to 26).
275. The villagers' first tavern goes by the hall, inside a ring of houses 100 px out (`the_first_tavern_goes_by_the_hall`).
276. A wall in hand shows its killing slits toward the dead: along a straight 60 px wall a white 2 x 2 dot before each slit, one every `BATTLEMENT` px, all on the dead's side (`src/ui.rs`, unit test `a_wall_shows_its_slits_toward_the_dead`).
277. Two of the dead lying 3,000 px from the only graveyard, twice as far as its field reaches, are carted in by way of the hall and buried within four days, by two carts at the most (`the_dead_far_from_any_graveyard_are_carted_in_and_buried`).
278. With a town planner or a tower in hand and the cursor off the map, a planner's site and a tower are ringed (`src/ui.rs`, unit test `rings_show_while_their_kind_is_in_hand`).
279. A mine with four miners over four days and nights, tools coming and wearing: its ring is always there, never goes back, moves at most a sliver a tick, holds still while nobody digs, and goes from full to empty at the tick a whole batch comes up into the yard; the stone reaches the stores (`a_mines_ring_fills_steadily_with_many_miners_over_days`; on the old ring it failed, jumping back and forth).
280. A war stable called to arms at ten in the morning has horses led over and its first raiders enlisted within four hours, the same day (`a_war_stable_called_to_arms_has_its_horses_the_same_day`).
281. The count: in a town with a fletcher and a weaponsmith and no garrison or armory, five days, tick by tick - each kind of arms in the count is the stores', the shelves' and the carriers' added up, the count and what is in use never fall, and what was made was seen on a shelf and in someone's hands (`what_is_made_is_counted_until_its_user_has_it`).
282. Twelve villagers each bring ten hides to a town with room for five more: all 120 are in the count after, the stores over their room (`a_load_no_store_has_room_for_is_not_lost`; before, 115 were gone).
283. Six of meat in hand and forage taken up: one of forage in hand, the six of meat in the stores (`a_load_in_hand_is_not_turned_into_another`).
284. A carrier who dies with nine of wood and a store's cart: the cart is in a store, the wood in the count (`a_carriers_load_and_cart_outlive_them`).
285. Nine of meat brought to a store with no barrels: six kept, three spoiled, counted as used and summed in `Game::spoiled` (`what_spoils_is_counted`).
286. A camp whose pieces' standing spots are shut off - a post driven in at each - is struck all the same, from beside them, and its company moves off (`a_tent_is_struck_from_beside_a_spot_that_cannot_be_stood_on`).
287. A company of six bowmen: on guard it shoots 90 px from where its bowmen stand and goes out over 500 px round its post; on hold over nothing; on attack anywhere; home in its garrison, 500 px round its door with nobody out to shoot (`a_bow_companys_reach_is_told`).
288. A pass through the mountains 8 or 16 px wide is walled off from face to face, sealed into the rock at both ends, and no way is left through (`a_narrow_pass_is_walled_off`; refused as too short until 2026-11-25). Any layout is taken: over a house (laid either side, the house untouched), across wide water, short, bent sharply (`wall_placement_rules_and_joins`).
289. With the whole east side, the way the first raids come from, a mountain range, the raid still rises on the map's edge - 32 px in from it, elsewhere - every one of the dead within 50 px of the border (`the_dead_rise_on_the_edge_even_with_their_side_shut`; before, it rose at (763, 512), inside).
290. The top bar's skull clicked four times with the dead in groups of five, three and one: the view goes to the five, the three, the one, the five again (`src/ui.rs`, unit test `the_skull_goes_to_each_group_of_the_dead`).
291. A necromancer by three of the fallen raises them one at a time, and each rises on the map's edge, not where the body lay (`a_necromancer_raises_the_fallen`; before, 112 px into the map).
292. The eye at the end of a company's row in its garrison's panel, clicked where it is drawn, picks the company out and takes the view as close as it goes: over its front line just hired, at its rally point; over its garrison when it is at home (`src/ui/army.rs`, unit test `a_companys_eye_shows_it`).
293. A raid of sixty and a giant, arrayed, comes on a front over 100 px across, halts out of a tower's bowshot from the town till it is gathered, and storms together: nobody at the town before the horn, the giant at its first building within 400 ticks of the rest (by the tide's measure since 2026-11-29; within 170 px of the hall till then) (`a_raid_gathers_out_of_bowshot_and_storms_together`).
294. A town planner's site, pinned, has its panel: its build area set to 40% holds, and the villagers build nothing in its ring until it is built, then do (`ui::tests::a_planners_site_can_be_set_before_it_is_built`).
295. With nothing wanted and 12 pots in store, a potter in a town of ten works on to MIN_STOCK (40) pottery and no further (`a_potter_keeps_the_stores_stocked_with_nothing_wanted`; the old rule stopped at 12).
296. A cottage and a town house, both lived in, with their fuel and none in the stores, each burn 10 logs' worth in four winter days - a quarter more than the 8 before 2026-11-25 (`houses_burn_a_quarter_more_in_winter`).
297. A bakery's ring with three bakers is one batch for them all: it never goes back, and comes round from full to empty as bread is made (`a_workshops_ring_is_one_batch_for_all_its_workers`).
298. One of the dead out of sight 340 px from a house that stands 1,500 px from the hall walks toward it, and is still over 150 px off after 300 ticks - not hurried as if far from the town (`the_dead_walk_the_last_of_the_way_to_a_town_grown_far_from_its_hall`).
299. A smithy is built of bricks: none can be placed before a brick kiln stands; its site, with wood to spare and no bricks in store, waits for them; the kiln fires them, the haulers carry them over and it is built with its 10 (`a_smithy_is_built_of_bricks_fired_for_it`).
300. An alehouse within a 20 s walk of a garrison's door marks it - its soldiers hit 10% harder - and a garrison 900 px off is not marked; the house beside it has its inn (`an_alehouse_rallies_the_garrisons_within_a_walk`).
301. With no garrison wanting armour and no wool, a leatherworker makes plain leather clothes while clothes are short, and no coats (`a_leatherworker_makes_leather_clothes`).
302. A company keeps together: on the march a swordsman pulled 40 px back hurries 20% faster while the company eases to 90% - back in place within 80 ticks (86 at the plain paces) - and with all in it marches at full pace again (`a_company_waits_for_its_stragglers`).
303. The war map's button under the gear, clicked where it is drawn, turns the war map off, and again on (`src/ui.rs`, unit test `the_war_map_button_turns_it_off_and_on`).
304. Bricks come early: in spring with no iron mine nobody marks a brick kiln (a clay pit comes regardless since 2026-11-26); an iron mine placed, the villagers mark a clay pit at water 600 px off (beyond the old 320) and a brick kiln with no stone in store; from the first day of summer a second kiln (`bricks_are_started_by_an_iron_mine_and_by_summer`).
305. A skeleton at a stone wall's gatehouse batters it and never sets it alight; knocked down, it is mended with the skeleton 40 px out on the road (`a_gatehouse_is_battered_not_burnt_and_a_breach_is_mended`; before, nobody went near it).
306. An iron arrow coming down 4 px from a hound strikes it every time; 4 px from a skeleton it misses (`arrows_strike_a_hound_a_little_farther_off`).
307. Late in the evening - past anyone's own working day - a wall's builders still build and it rises, while a house's site stands still (`walls_are_built_into_the_evening`).
308. A company on guard sent somewhere goes there first: with one of the dead within its reach off to the side, it marches straight to the point; there, on guard again, it goes out after it (`a_company_sent_somewhere_goes_there_first`; before 2026-11-26 it turned after the dead at once).
309. A tower's crew set to 4, 2 and 0 by `Command::Crew`: raised, cut, let go; twelve grown villagers hiding in it with the dead near: ten of them up at its places, shooting (`a_towers_crew_is_set_and_its_refugees_take_the_open_places`).
310. A tower's panel has a crew slider; pressed two fifths along, the tower gets a crew of four (`a_towers_crew_slider_sets_its_crew`).
311. Attacked at night, the guards off shift leave their beds and man the towers (`attacked_every_guard_mans_the_towers`).
312. A crow near a tower: villagers near by, no guards, go up it, and come down once it is gone (`villagers_near_a_tower_go_up_it_against_flyers`).
313. With 25 houses the villagers found a tower among them in the first winter, not at mid-year (`from_the_first_winter_villagers_found_a_tower_among_the_houses`).
314. The top bar's tips lie over a pinned card: a good pointed at shows its table pixel for pixel the same with the town hall's card pinned beneath it as with none (`src/ui.rs`, unit test `the_top_bars_tips_lie_over_a_pinned_card`; before 2026-11-26 the card covered it).
315. Coal and iron mines are locked, naming the stone quarry, until a stone quarry is marked, then open (`coal_and_iron_mines_wait_for_a_stone_mine`).
316. A town started from its hall alone, by water 300 px off, has its first clay pit built by the sixth day of spring (`the_first_clay_pit_stands_by_the_sixth_day_of_spring`; on day 3 here; none by then before 2026-11-26).
317. A hauler has no ring; a warehouse and a garrison still do (`a_hauler_has_no_ring`).
318. No raid in Y2 brings crows, the first raids of Y3 do (`no_crows_before_the_third_year`).
319. Six houses out of every market's reach in a town of eight people get a market among them; five do not (`a_neighbourhood_of_six_houses_without_a_market_gets_one`).
320. Arms by summer: left to the villagers with no garrison, the first arrowsmith is marked before summer's 5th day and by its 7th a weaponsmith, its stone quarry, coal mine, iron mine and smelter marked first (`an_arrowsmith_and_a_weaponsmith_by_summer`; none at all before 2026-11-26).
321. A carpenter's (locked, no forester) burnt down with one of the dead near the town is not marked out again; the dead gone, it is - the same kind, place and way round - and its ruin cleared (`a_building_burnt_down_is_marked_out_again`).
322. A volume slider is linear in the sound's level: every step from 1 to 10 is that many tenths of full (`a_slider_is_linear_in_level`).
323. A new game starts with the town hall in hand and the start message up, saying to mark where it shall stand; a game loaded with nothing in hand (`src/ui.rs`, unit test `a_new_game_starts_with_the_town_hall_in_hand`).
324. A smithy clicked: one Esc closes its card and its people's marks together, and so does a right click, which never asks for the game menu (`one_esc_or_a_right_click_closes_a_building_clicked`, `tests/menus.rs`).
325. The notice that the dead have come is up after 6 s and gone after 11; the trader's, with no timer, stays (`the_dead_notice_closes_after_ten_seconds`).
326. One of the dead coming in from the north, the town hall and two houses to the south, a garrison off to the east: it goes to the garrison (`the_dead_make_for_a_garrison_first`; before, to the houses).
327. With a garrison's card open, a right click on the map puts its rally point there; with a house in hand the same click only puts the house away (`a_right_click_sets_the_open_garrisons_rally_point`).
328. Forty newcomers waiting and a day of food a head: no group sets out in two days; with the stores filled they come (`those_waiting_to_come_wait_for_the_stores`; before, 28 walked in).
329. With a forester alone the weaponsmith and the militia hall are open; with no iron the weaponsmith makes wooden spears, then wooden shields; four militia hired each get a spear and a shield (a blow more to fell), and they put down one of the dead (`militia_are_raised_with_wooden_arms_and_fight`).
330. One garrison raises both (since 2026-11-26, the bowmen's and the swordsmen's merged): a company of five swordsmen and one of five bowmen hired in it are raised within two days, each recruit in a company of his own arm, the bowmen with arrows, a shield gone to each swordsman and a bow to each bowman (`one_garrison_raises_swordsmen_and_bowmen`).
331. A raid of twenty arrayed, its last two on an island in a pond where the dead's way leads nowhere, comes on without them: fifteen or more within 400 px of the town hall in a day (`a_raid_does_not_wait_for_its_stuck`; none on the code before).
332. (Dropped 2026-11-26 with the war stable and its riders.)
333. A wall sealed against a ragged rock face: its end carried into the rock, none of it painted on rock, no gap between end and rock. A section pulled down takes only its own pixels and opens the way only there. Walls are refused over a house, across water, too short, too sharp; a second wall started near the first's end joins it exactly.
334. A building placed flipped stands mirrored (a horse farm's barn on the other side); symmetric footprints are told apart.
335. A moat dug along a bent wall with a gatehouse lies outside it, with a gap before the gatehouse and the way out open.
336. The next raid is foretold: its day, and the east for the first ones, then the south or the north.
337. Goods are carried to where they are used: with nobody to carry, a fire pit stays dark and a site bare though the hall is full of wood; with people, the logs are carried out and the site goes up.
338. A path round a farm does not stop its field: it is sown on past the path, the path left bare, by two sowers at most.
339. A smelter makes iron ingots from ore with coal carried to it, none without coal.
340. A charcoal kiln is filled with wood by its burner, lit once full, burns four days (its burner let go meanwhile) and leaves its coal.
341. A far mine gets a storage yard close by and a house beside it (a small yard until 2026-11-22).
342. A wall laid straight or bent shuts the way with no gap, each pixel in one section; a bent one passes its bend point; a gatehouse cut in by hand opens the way.
343. The wall tool, driven as a player would (press, drag, let go; drag the middle marker; Enter), lays the wall drawn, bent through the marker; drawn out in three lengths (a drag, then a click each), nothing is laid until its window's BUILD builds all three (a right click builds nothing; picking the wall closes the build list), a joint dragged taking both its lengths along, and Esc drops it all (`a_wall_is_drawn_out_in_lengths_and_built_at_once`).
344. (Taken out 2026-11-23 with the wooden wall, which the dead climbed at a crawl: see the stone wall's test, which now also checks the living cannot get past.)
345. A workshop's product switched off is not made there (a carpenter with barrels off makes something else, or nothing), and on again it is.
346. Smoke rises from a cottage's own chimney, whatever its shape and mirrored or not.
347. A miner drives the mine's own horse cart to the store once a load waits, and brings it back; haulers leave that mine alone.
348. In every layout (the smithy's yard beyond the forge, the brewery's three vats), every spot of a workshop's work yard (smithy, weaponsmith, smelter, carpenter, leatherworker, tannery, brewery, arrowsmith, mill, bakery; the well's round it, the horse farm's and the mines') is on the yard floor (but the miller's indoor spot and the well's), every leg of the round is open, and every spot can be reached from the door as the workers go (straight, or by the round's earlier spots or the route points), mirrored or not, at every turn, the middle on a pixel's middle or corner.
349. Two smiths walk their round of the work yard - at least three spots each, never jumping, never making for the same spot - and tools are still made.
350. A company is hired: nobody enlists before it, nor with no coin; it fills from the villagers, the jobless first, each taking a sword from the garrison, puts on iron at the garrison, and meets at the rally point formed up, on guard; a garrison raises no more than it houses; disbanded, the soldiers walk home and are villagers again, their swords back in the store.
351. Two companies joined become one, the swordsmen in front and the bowmen behind at the first one's post; a company that has lost soldiers fills back to its size by itself (until 2026-11-24: not till rehired).
352. When the dead come near, companies on guard go out, put them down and go back to their posts; no soldier jumps.
353. The army's interface driven as a player would: a click on a garrison opens its panel; `-` and `+` move the size five at a time, never under five nor over sixty; `HIRE` raises the company and picks it out; a click on a soldier picks out its company; `HOLD`, `MOVE` and a click on the map, `JOIN` and a click on another company's soldier do what they say.
354. The war panel's list (the chamber of war's until 2026-11-26): a click on a company's name takes the view to it and picks it out; a company that lost two fills back to its size by itself, no `REHIRE`; `DISBAND` asks, and on a second click the company is gone and its soldiers are villagers again.
355. Soldiers are not lost among houses: a company two ranks deep with bowmen, marched through a crowded village of houses with kitchen gardens to a point beyond it, into its midst and back out, has every soldier in their place each time and none on a building or a garden, and nobody jumps.
356. A farm's silo and shed go where there is room: with a warehouse close on one side neither is put there; on open ground farms come in more than one layout.
357. Soldiers take the stairs onto the wall: a company of swordsmen and bowmen moved onto a wall goes up by a stair and stands on the walkway round the point, swordsmen on the outer half and bowmen on the inner; no step longer than their pace, the faces crossed only at a stair, nobody on the wall but by it. No stair is left under a gatehouse cut in by hand.
358. Up on the wall, out of reach: one of the dead held at the foot of the outer face within a blow of a swordsman strikes nobody in 600 ticks; a bowman up there shoots at the dead 1.15 times `BOW_RANGE` off.
359. Soldiers on foot go by the gatehouse: a company sent to a point beyond a wall never stands on it, goes through the gatehouse and gets there.
360. A company makes camp at nightfall: behind its line a tent for every two, the ring tents facing their fires, a kitchen tent and a wood pile, every piece up (every fire among them); all but the watch of two asleep in the night, everyone back in their place in the line in the morning; nobody jumps.
361. A camp goes to a clearing near by if there is one; with none, in the wood, no tree is left standing on its pieces and the fires are lit with the wood felled.
362. A camp is struck before the company moves: the tents are down before its anchor leaves the post, and it gets where it was sent; with the dead 300 px off no camp is made.
363. Bowmen on guard with no camp, their quivers emptied, go for arrows to their garrison or an arrow supply near by and come back with some (until 2026-11-21 they refilled only at a camp's kitchen tent, and never without one).
364. A company posted on a wall camps on the wall's inside, every piece of it.
365. A camp that stays grows a fence on its third day, watchtowers on its fifth and crates and barrels two a day up to twelve; left behind, it is half rotted halfway through six days and then gone.
366. (Dropped 2026-11-26 with the war stable and its riders.)
367. A tower has its own crew: staffed, `TOWER_ARCHERS` (10) bowmen raised for it stand up on it and shoot past `BOW_RANGE`; they take no orders and, disbanded, are let go. A tower with no crew is manned by 10 bowmen of a company posted by it, and no guard goes up.
368. A tower set down by a wall goes onto it, facing in with its door inside; no wall section keeps a pixel under it, the way through stays shut, and the walkway runs on through it.
369. Piles show the stock: a mill's bay its grain and flour sacks, no more than it has room for; a half-full warehouse half its crates; and every pile (mill, bakery, brewery, smiths, smelter, tannery, well, stores, dock, logistics center, market) lies on its building, in every layout, mirrored or not, at every turn.
370. The breeders go round the horse farm by the gate in the pen's fence: into the pen and back out to the front, never over the fence, never jumping.
371. A dock's smokehouse stands on the bank: placed on dry ground it smokes from there; where it would stand in the water that layout is refused and the plain dock is chosen.
372. A tannery tans hides into leather, three at a batch, with a unit of wood carried to it for each; with no wood it makes none; leather in store does not stop it, only having no room for more.
373. Hunters from a lodge in the town walk out to a wood and hunt only under its trees; no two spots on the lodge's list are within `HUNT_SPACING` of each other.
374. A giant at a wall sealed against rock clubs a section down and walks through the gap, never standing on the wall; nobody works on the broken section while the giant is within `REPAIR_SAFE` of it, and once the dead are gone the builders raise it again.
375. Giants come by chance from the fourth raid: none before it; over forty maps, raids with none, with one and with several; from `GIANT_ALWAYS` on, always at least one.
376. Swordsmen and bowmen called out against a giant bring it down.
377. On a windy autumn day kites go up only over a meadow, with no tree, building, porch or fence within 12 px of a child holding one, and on average under one child in ten at play holds one.
378. A ballista staffed with its own crew of two: the first harm to a giant walking in is a bolt's (10), struck beyond a tower bow's reach, and the giant is brought down; with no bolts it never shoots; no town guard ever takes it up.
379. An arrowsmith with a ballista to keep makes bolts, and the haulers carry them to the ballista.
380. A swordsmen's company posted by a ballista with no crew sends two of its men to work it, and they strike the giant that comes with its bolts (since 2026-11-23 no longer "brought down": the crew leave the ballista for the melee, whose outcome turns on where the giant comes in).
381. A tower's and a ballista's own crews eat from their stores, which the haulers keep in meals: a week on, both crews are whole and none has starved.
382. The sim notes what there is to hear: in a fight with the dead, bows loosed, arrows striking and the dead falling; unheard, only the latest are kept.
383. A baker leaving the bakery of an evening, with bread there and room in the home pantry, carries a load home, and it goes into the pantry.
384. Villagers put town buildings where they belong: a carpenter and an armory by the smithy, the first smithy just past the houses toward the forester, a bakery and a barn by the houses and farm - never by a far-off lumber yard.
385. A house marked in a patch of forest keeps its trees: its builders fell them first, nothing goes up till the site is clear, then it is built with no crown over it.
386. A starred site is built before the rest: with two free hands, a far site starred stands sooner than unstarred, though the near site has its wood on hand; its star goes once it stands, and a building that stands cannot be starred.
387. Two groups within 140 px of each other at dusk camp as one: the group nearer the map's edge walks to the other's camp; a group far off camps alone; in the morning all go on.
388. The homeless pitch tents, two to a tent, round fires beyond the town's edge and sleep in them, still counted homeless; with nobody left, the tents and fires are taken down by the second noon.
389. A hauler's four places are filled before any other trade (after the town hall's watch), no temps; its haulers stay on with nothing to carry.
390. The logistics center's haulers bring wood in all day on foot with no carts, by hand cart with six, by horse cart with six, by both with three of each - nearly every load by what there is - and carts bring more in; horse carts with no horses keep nobody walking back for them, the haulers carry on foot.
391. A fishery set down by a lake facing away from it turns its pier to the water, lays its deck over the water along the edge both ways from the pier, and lifts it when pulled down.
392. Zooming out keeps the pixels: the wheel steps 4, 2, 1 screen pixels to a world pixel, then 1:2 to 1:8, each step twice the world across, the spot under the mouse kept; a change of the pixel size or the finest allowed keeps the step.
393. Every good has one place in the top bar: on its own (wood, stone, coal, iron), in the food, in the arms, or among the other goods.
394. Weapons before armour: for a swordsmen's garrison alone a weaponsmith's makes swords first, then shields, and no mail till the stores hold 10 weapons.
395. A forester's hut fells two days, setting no saplings, then plants a day round the spots felled, felling nothing; with the stores full of wood it plants on a felling day too.
396. (Dropped 2026-11-26 with the war stable and its riders.)
397. A store's site finished with wood left over counts that wood, and pulled down takes no more than that with it.
398. (Dropped 2026-11-26 with the war stable and its riders.)
399. With the wood all in, a forester's hut keeps its foresters planting the ground it felled, then lets them go.
400. The tree map: a felled tree takes its whole crown, its neighbours' crowns stay whole, and a gap is left where it stood.
401. A forester's felled tree lies with its crown gone and no wood made, until the same forester has chopped it up there; then it is gone from the map and the wood is made.
402. The trader: on the day due, of a morning, three horse carts each pulling a wagon drive in and camp in a ring of their wagons outside the town, a fire and two tents inside, their people off to the village and staying there, none on the road out two days in; four days on they drive out the way they came, the camp struck, the next due 6 days later; no cart ever moves more than a horse cart's step in a tick.
403. A weaver weaves yarn into clothes in autumn, and everyone fetches a set; in winter one with nothing warm walks slower than one dressed and gains a cold more a night in an unheated house.
404. A deal with the trader: 20 tools for 40 coal - refused before it camps and for more than the town has; the difference paid at once, the coal set aside, one deal at a time; the tools carried to its yard, the coal handed over and carried home, the gold exactly the deal (and beds); the yard taken down once it is gone; a trader that traded well comes back with a pair more. And: what is bought is handed over the dearest first (a coal waits behind a sword); a deal undone keeps the trader past its time but no longer than TRADER_WAIT, and the gold on account comes back.
405. (Dropped 2026-11-26 with the war stable and its riders.)
406. A sheep farm's flock grows with lambs in spring to 16, is shorn a unit a head over any 7 days, a few a day (16 wool in the first 7 of summer, never all on one day; once a year in summer before 2026-11-25), and thinned on the first day of autumn to 12 for meat and hides; in winter, with no hemp, the spinner spins wool into yarn (the farmers until 2026-11-29).
407. With no garrison wanting armour, a leatherworker makes coats from leather and wool; villagers take coats before clothes; in a house with no fuel a coat keeps a cold off a night.
408. The dead wreck the trader's carts: three by its camp wreck one, lying where it stood with its share of the goods lost, and the next caravan is a pair smaller.
409. The trading post: the caravan camps beside it, with no yard of its own; the tools sold in a deal are carried to the post and paid for.
410. Hounds come from the second raid, more as raids go on; one runs down a villager out in the woods, and at a wall across the way it runs along the wall and never gets past.
411. The trader's rarer things, in a deal (no hemp seed: the town has it): two horses led off toward a stable; mercenaries, which every caravan brings - five swordsmen in leather as a company of their own (MERCENARIES, no garrison though the barracks has room), paid at once, at their post before the town hall, putting down four of the dead, unfed and costing nothing a day, and after MERCENARY_DAYS walking off the map (no jumps; gone only at a gate) - and hops seed, which the town lacks to begin with.
412. The war map flags a broken wall section, a garrison raising soldiers without their kit, one with soldiers and no food, a tower low on arrows - and each flag goes once put right.
413. Raids grow with the town and with every raid, about twice a year on, without end - on normal half as many again and on hard twice as many from the first raid, and growing faster; a day's newcomers are 15.6 and 13% of the town (12 and a tenth before 2026-11-21).
414. Households with a cottage's needs met grow happy day by day; without water and warmth in winter, unhappy; a tavern a short walk away lifts one.
415. A town of happy households grinds more at its mill than one of unhappy ones, draws more newcomers, and tiled houses pay more taxes.
416. With no one left alive in a real game the town has fallen: the day kept, no more newcomers, its score its record; the table keeps the ten longest-held towns, longest first.
417. A caravan that must camp in the forest: its people and settlers fell the trees on its ground, by day too, and the fire goes up once it is clear.
418. Every house starts under thatch; a household happy a season with its cottage's needs met earns its house shingles - the wood carried there, a roofer's work - and no house reaches tiles without a kiln.
419. A household unhappy two seasons stays while one of the dead is on the map, then packs up and walks out once it is gone; the house is left empty, taking in nobody meanwhile; one packing up, kept by the dead and happy again meanwhile, stays.
420. Carrion crows come from the fifth raid; one flies straight in over a wall's ditch to the soldiers on it; among a company swords cannot touch it, and the bowmen's arrows bring it down.
421. The top bar's day: yesterday's change in gold, and the town's average contentment and how many houses go without each need, as its houses have them.
422. A necromancer comes from the eighth raid; it walks to the fallen lying near and raises them as skeletons one at a time, and steps away from soldiers come near.
423. From the tenth raid a share of the skeletons wear iron, growing to half; wooden arrows glance off them, iron ones bite about one time in three.
424. A clay pit is refused away from water and the villagers mark theirs at the bank nearest the town; it digs clay, the tile kiln fires it into roof tiles, and a shingled house earning its tiles gets all ten and goes up to tier 3 under tiles.
425. The status overlay (R held): a building on fire shows fire, a workshop nobody works at shows it, a house nobody lives in yet nothing.
426. The bloated dead come from the twelfth raid; one makes its way to a wall and bursts there, knocking the section about; one cut down near a house bursts and sets it alight.
427. A potter makes pottery of clay in store, and a shingled house's household fetches a piece and carries it home - its need met for three years - while a cottage takes none.
428. A garrison (a war stable until 2026-11-26) is brought food from the town hall holding only a little bread and fish and many potatoes.
429. A hauler weighs a load by the most wanted for the walk: ten wood 30 px further before one wood near, five near before ten far off, more for a cart.
430. The status overlay (R held) counts two houses on fire in its strip; a click on the count takes the view to one and then the other; a click on a sign opens its card (`tests/menus.rs`).
431. Tab with R held goes through the status overlay's layers and round again; without R it opens the town screen (`tests/menus.rs`).
432. A horse farm cannot be marked before a hay cutter is built - its site is not enough (since 2026-11-26); a smelter names the first of its two needs; houses, farms, foragers, foresters, hay cutters, pig farms and stone quarries are open from the start.
433. A pig farm's herd does not grow with only meat in the stores, and grows on potatoes: pigs eat any food but meat.
434. People keep to the road there is: an L of road from the hall round to the houses - no more than one walker in 25 off it across the corner (8% before 2026-11-20), and the road stays worn. (With it: a forester never chops in the other hut's area; a hunter's list holds only spots under trees as they stood when claimed.)
435. A click does not turn a house: a clean click, the mouse slipping just short of `DRAG_AIM`, or W held (the view moving) while the button is down all place it facing as held; a drag of `DRAG_AIM` and more aims it, and the next house keeps that (`tests/menus.rs`).
436. A villager says what they do and why: a builder that it builds the fire pit, a site needing hands; an idle one that there is no site, and no felling needed.
437. Hunters and foragers do not stack: no hut works beyond 250 px (`WOODS_REACH`); three side by side make at most 2.2 times one (about 1.25 hunting, 1.7 gathering; 2.7 before 2026-11-20); one with no woods round it makes under a tenth of one by the woods (nothing).
438. Stores full of wood, logs waiting at the forester's hut: a new barn or yard is marked by the hut.
439. Free hands at the hall with no tree in its reach walk to a forester's hut with trees in reach and fell there, three or more at once.
440. A trading post is the trader's ground: fenced round its ring but at the gate (and beside the shed), its fire and two tents standing from the day it is finished; a caravan drives in by the gate and camps there, the fire lit; when it has gone the fire and tents still stand, the fire out.
441. Soldiers' loads go before civil ones: a free hand takes a tower's arrows before the wood for a nearer fire pit that has run out.
442. Soldiers eat before households: with the stores empty of food, a garrison's soldiers are fed from a house's pantry two midnights running.
443. In war the war workshops are staffed first: with too few hands for every workplace, an arrowsmith gets all its places once the dead are about, and fewer in peace.
444. The town hall's button at the top of the left-hand buttons opens the hall's card and the town plan beside the buttons; a second click closes them (`tests/menus.rs`).
445. A villager who has not eaten for days starves wherever they are, the stores full: one cut off from food since five days back dies, the others live.
446. A workplace put first: its PRIORITY on, a mine the plan wants nobody at (stone in store) takes all its places from the farm above it in the work order; switched off, the farm takes them back. The coal and iron mines come before the foresters in the default work order (`a_workplace_put_first_is_filled_first_and_full`).
447. The available workers in the top bar, clicked, open the work order's panel; clicked again, close it (`tests/menus.rs`).
448. A mine's card ring tells the truth: with one miner it comes round to full just as a batch of five comes up (nothing between batches; two batches in two days), and starts again; a charcoal kiln's stands at a quarter a day into its four-day burn.
449. The food outlook: the stores and pantries against a meal a day for everyone, nothing made before the first winter; a year on, the hunters' winter catch eaten first; as much made as eaten, it lasts (`the_food_outlook_reckons_against_winter`).
450. Thunder follows a storm's flashes, and a ground strike is heard once, as the strike's crack (`thunder_follows_lightning`).
451. A building the player places is built as its blueprint showed it: a brewery and a smithy placed where the ground would suit their other layout are built in the first, as the blueprint (`a_placed_building_keeps_its_blueprints_layout`).
452. A yard and a barn hold one total, one to an item, shared by their goods: a yard 600 (all wood, or half and half of two), a barn 1,000; carts in slots of their own besides (`yards_and_barns_hold_one_total_shared_by_their_goods`).
453. Shepherds walk their round: at a sheep farm and a pig farm turned four ways, a shepherd reaches the hay rack at the pen's gate, a sheep out in the pen and the trough before the shed within a day.
454. A woodcutter's wood a day on its card is the last seven whole days' felling over seven (`Building::per_day`).
455. A carpenter's order is made one of each ordered good in turn, each order counting down, and then it goes back to what the town wants (`a_carpenter_makes_its_order_then_goes_back_to_the_town`).
456. The goods table's production and consumption are what came in and was used a day over the last four days, the arrows the latest two against the two before (`Game::flow_per_day`).
457. A camp is never in an animal farm's pen: with a sheep farm's pen just where a company's camp would go, it goes elsewhere, its ring clear of the farm's ground and no piece in its pen or lane (`a_camp_is_never_in_an_animal_pen`).
458. An inn serves the houses within a 20 second walk of it, not those beyond; their drinkers go to it of an evening - an alehouse, with 4 beds and half a tavern's seats ; the latest of its drinkers is still out a little before their evening ends, `INN_LATE` past their own bedtime, past midnight (`an_inn_serves_the_houses_a_walk_away`).
459. A weaponsmith's and an arrowsmith's make their orders, though the garrisons want nothing: swords, a shield and bows ordered are made; a barrel cannot be ordered there.
460. A trading post off the trader's road, no straight drive to its gate, is still its ground: it drives into town and on to the gate, camps in the ring and leaves again (`a_trader_drives_through_town_to_a_post_off_its_road`).
461. The trader can be sent off: not before it has come; camped, it packs up within the day, well before its time (`the_trader_can_be_sent_off`).
462. Horse carts waiting in a yard, as the carpenter's do, are fetched to the logistics center, and its haulers drive them.
463. A hauler upgraded (its wood, stone and bricks brought and built in; every upgrade takes at least 40 bricks) takes twice its haulers, and the most allowed there (- and + on its card) holds: those over it are let go.
464. Mercenaries make camp, a kitchen tent pitched, but it asks for no food and nothing is carried to it.
465. The dead rise at the map's edge on a 4096 map (over 1,900 px out), walk at their pace while the view is on them, and out of sight hurry into the town's reach (RAID_DISTANCE) within 300 ticks; then on to the town, setting it alight.
466. A garrison raises no more than it houses: twelve companies of five fill a barracks, a thirteenth is refused, before and after they come.
467. A disbanded company hands in all its gear: shields and mail into its garrison, swords it has no room for to an armory; with no armory, into the garrison over its room.
468. The villagers' speed (`tests/npc_speed.rs`): the same town run with each thing made faster switched back to the plain way (`Game::plain`) comes out the same game to the pixel; asking after a kind of building reads its list (5x at least), the stores' room is added up over the stores and from a table (5x, 2x), the farms' neighbours are looked for among the farms (3x), a store's room for every good is added up once (2x); the lists follow what is built and taken down. An off-screen step's footsteps laid as one wear the ground the same to the pixel (1.2x), a way is traced into lists kept between ways (the same ways), a spot is checked against the few buildings that keep ground clear (the same answers, 10x), a good waiting where it was made is looked for among its makers (the same places, 5x). The walkers are moved ahead of the turns on all cores, their footsteps put down in bands: the same game on 1, 2, 3 and 4 threads, the marks in bands the same ground as one by one, and on 4 cores or more the walking a quarter faster at least. The figures on a town of 10,000 by hand: `cargo test --release --test npc_speed -- --ignored --nocapture` (`AF_VIEW=1` as in play, `AF_ONLY=16,32` a few switches alone, `AF_SIZE=8192 AF_HOUSES=6000` a town of 30,000).
469. Free hands pave the busiest path with the day's road stone: with no paving yard nothing is paved; with one (10 a day to begin with, a town hall refused as NOT A PAVING YARD) a worn path by the hall is paved, no more stone taken than the day's budget, a stone to 10 pixels (a load's last up to 8 more), walked at twice the pace; at 0 a day no more is paved, and the budget goes no higher than 100.
470. A barn keeps food and its makings and nothing else, a yard whatever a barn does not, the hall a little of all a barn does: every good has a place and none fits in both a barn and a yard (`a_barn_keeps_food_and_a_yard_the_rest`).
471. Horse carts are the haulers': the jobless carrying hay on from a hauler's center with fed horses and horse carts take a hand cart, never a horse cart (`only_haulers_take_horse_carts`).
472. Far from any store, a forager gets a barn beside it and a tannery a storage yard (`far_food_gets_a_barn_and_a_far_workshop_a_yard`; the small barn and small yard until 2026-11-22).
473. An animal farm's pen and the lane to its gate are kept from the day the site is marked out (a well refused in either), no pen goes on another's (a sheep farm back to back refused till the pens are apart), and two sheep farms as close side by side as they may stand both have their shepherds walk the whole round within a day (`a_pen_is_kept_from_the_start_and_neighbours_walk_their_round`).
474. An alehouse goes where the lived-in houses with no inn stand thickest: among eight houses, not by three far off; and with another inn's site among the first houses (theirs not yet counted as served), by the other eight, at least ALEHOUSE_SPACING from it (`an_alehouse_goes_where_the_houses_are_thickest_away_from_other_inns`).
475. A tower and a ballista (on a tower's structure: the same footprint) go onto a wall still to be built as onto one that stands - the trench under them cut away, the wall knowing them - and never onto a moat being dug (`a_tower_and_a_ballista_go_onto_a_wall_not_yet_built`).
476. A hauler goes by the most industry, away from other haulers: by four workshops rather than two, the second by the other two and 250 px from the first at least, and a third not founded where every spot is nearer.
477. Recruits fetch their own kit: swords from an armory and a shield straight off the weaponsmith's shelf, only as many enlisted as there is kit for; one whose shield is gone everywhere gives up, hands in the sword at the garrison and is a villager again, the company's place open (`recruits_fetch_their_kit_from_stores_and_smiths`).
478. Soldiers find their way round and keep to their side: a company halted on a riverbank, half its line over the water, every soldier in their place on this side; across by the bridge, every one with it; one put back on the near bank, round by the bridge 270 px off to their place (`soldiers_find_their_way_round_and_keep_to_their_side`).
479. A fire brigade's water cart puts out a fire with no water near: one volunteer and no bucket line, the cart drawn up at the house and pumping, the house saved within hours and the cart home again; two houses alight, the one cart puts out one after the other.
480. The villagers found a fire brigade among houses out of every brigade's reach, every one of them within its reach, and no second one after.
481. Nobody works in a burning building: a mine's crew leaves it when it catches fire, and nothing is dug while it burns.
482. The start message closes on its green OK, and a valley's, with what the town is for, fits a 320 x 180 screen; the town plan's X closes only the plan, the town hall card's X closes the card; the card dragged by its frame moves with its X (`tests/menus.rs`).
483. The villagers build only inside a town planner's build area (the hall plans none since 2026-11-27): with that of the planner beside the hall drawn in to 10% nothing of theirs stands more than 100 px from it, with it at 0%, or with the hall alone and no planner, they mark out nothing; the player still builds anywhere (`villagers_build_only_inside_the_build_area`).
484. A town planner takes the zones it is given: each spot the nearest planner's, the ground between areas nobody's; turns alike at weights alike, a fifth at a quarter of the other's weight, every turn at the other's 0%; with homes at 0% round the planner by the hall the houses go up round the other (a farm's own house apart); its one clerk; the villagers found no planner.
485. A town planner's build area on its panel (the town plan's, under its work, till 2026-11-27): a click on the build area's slider sets it, and held and dragged it follows the mouse; the zones stay as they were (`tests/menus.rs`).
486. A smelter goes midway between an iron mine and a coal mine 240 px from it, and beside the iron mine when the coal mine is 400 px off; (`a_smelter_goes_between_its_mines`).
487. Soldiers better their kit from a store close by while none of the dead are near: a posted company walks over to an armory for mail (one in leather hands that in), a tower's crew for leather and iron-headed arrows for its wooden ones; nobody goes with the dead in sight, nor from a store 600 px off (`soldiers_better_their_kit_from_a_store_close_by`).
488. A mass grave's two diggers dig the pit, fetch 23 of the fallen dead and throw them in: 20 fill it, it is covered and dug again, and the last 3 go into the new pit (`a_mass_grave_takes_the_fallen_twenty_at_a_time`). The `life` scenario shows its pit being dug, half full and being covered (`life_pit_digging`, `life_pit_filling`, `life_pit_covering`), its cart horse home, and a digger out with a cartload (`life_pit_cart`).
489. Tools are carried from the stores to a forester's, two a place and no more; with one a place it works half as fast again; a little work on a nearly worn tool wears it out there (`tools_are_carried_to_the_forester_and_worn_out_there`).
490. A bakery keeps a day's flour (108); a baker fetches more than a load at once with the bakery's own hand cart, never above the day's worth, and the cart stays the bakery's (`a_bakery_fetches_a_days_flour_with_its_own_cart`).
491. With every store full of swords, a weaponsmith's 15 wait on its shelf for a day: none carried off, none lost (`made_goods_wait_on_the_shelf_while_no_store_has_room`).
492. Three towns of the villagers' own on a 2048 map (seeds 1-3, since 2026-11-24: one town's growth is chance), ten days each: at least 20 cottages in each, four in five of them all in a block (half at least wall to wall in a row a pixel apart, a quarter at least back to back with the block's other row), no more than one garden in ten beside its house, and no building on another's door lane (war camps aside) (`tests/blocks.rs`).
493. A company called home and sent back to its post moves into the camp it left: the same kitchen tent with its arrows still in it, no second camp, its tents up again; sent 480 px off, it pitches a new camp and the old kitchen tent's arrows are carried to it (`a_company_moves_back_into_its_old_camp`).
494. On a walled map the dead come by its ways in: in the valley every raid rises at the east edge; through the passes the first two by the eastmost way, the next two by the second, and every one within 500 px of a way in.
495. The work order's panel: an arrow pair a trade, all on the screen above the build menu; the top trade has no up arrow; a down arrow moves a trade down a place, an up arrow up again; its X closes it (`tests/menus.rs`).
496. The smiths go where their work is wanted: a smithy by the storage yard four foresters stand about, not by the hall with one; no second one for the one forester left without, but one by the hall once three stand there, 400 px from the first at least; a weaponsmith within 120 px of the swordsmen's garrison, an arrowsmith of the archery range, and the next arrowsmith of a tower (`smiths_go_where_their_work_is`).
497. No next length is offered on a wall being drawn out: on open ground the next length follows the cursor; on a length already drawn (between its markers, and at its edge) none is offered and a click ends none; just off it, offered again; built, still the lengths drawn.
498. Scarce iron goes to tools first and the smiths do not multiply on it: of 5 ingots 4 are kept for a forester's eight tools, so no sword; a smith counts the metal on its own shelf, not another's; swords before mail though the mail is further short; no iron is brought for wooden arrows or to a smith with nothing to make; with no iron to spare and no ore neither another weaponsmith nor another smelter is wanted, with them both are - but no fourth weaponsmith for some 250 people; and the swords kept are the floor of 10 in an empty town, one for every tenth villager in a town of some 250 (`scarce_iron_goes_to_tools_first_and_smiths_do_not_multiply`).
499. The dead spread out: sixteen risen on one spot come in a band over 15 px wide, none within 3 px of another, and stand apart at the town hall; they wear the ground in a band 10 px wide and more.
500. A giant tramples the trees in its way: through a band of forest every tree whose crown came within GIANT_TRAMPLE of its feet is down with its trunk lying, no leaves under its feet, the trees off its way standing.
501. The sound list keeps what was heard in the order played, the newest first, a file played over and over on one row; a sound locked stays at the top past everything heard after; the play button asks for its file, a tune has none; ALL lists every file; the rows hold still under the mouse, a press on the list goes no further, and its buttons are on a 320 x 180 screen (`tests/menus.rs`).
502. The top bar's arrows: none and no bowmen with nothing in store; five sheaves put in a garrison and two bowmen hired there, every arrow counted where it lies - in store, at the garrison, or in a quiver - the quivers each to a tenth, and a ballista's bolts (`the_top_bar_counts_every_arrow`).
503. Villagers fetch spare bows and arrows: with no garrison, four bows in an armory go to four villagers, each with ten iron-headed arrows, two sheaves opened, none to the guard; with a bowmen's garrison's reserve wanting them, none.
504. A villager shoots the dead then goes on: one of the dead within range brought down with some arrows left, and back to what they were doing; with two arrows and a tough one, both shot, the dead struck, then off to shelter. With arrows left and one of the dead come straight on, they shoot at it and run before it is within 24 px, never shooting with it closer.
505. An arrowsmith arms the villagers: with no garrison, three in four grown villagers have a bow and ten arrows after six days, made at the arrowsmith's.
506. The build menu by the bottom row: before the town hall 1 is the hall, not a speed; with no list open 3 is the third speed; `<` opens the homes and 2 picks the town house and shuts the list, the speed as it was; Z opens the food, Z again shuts it; Esc puts the building away and then shuts the list; a locked tavern is refused with its list left open. A `settings.txt` without `key layout = 3` has its keys left (`tests/menus.rs`).
507. The build tabs stay clear of the minimap and the left-hand buttons at 320 to 640 UI pixels wide (`src/ui.rs`, unit test).
508. A wall crosses a river 40 px wide, standing in it; drawn across 100 px of water or the sea it is laid on both banks and nowhere in the water (`a_wall_crosses_a_river_but_not_wider_water`).
509. One who has strayed onto a pixel of mountain, or of the sea, walks off it: slowly, as through water, where at no pace they stood there for good.
510. A forester's hut the villagers found about a town planner, in the middle of a town of houses 90 px out every way, stands at least 48 px from every home (`a_foresters_hut_by_a_planner_stands_out_of_its_town`).
511. A skeleton come to a sealed stone wall climbs over it where it stands, a giant held short of the wall or not, and the stone is never set alight (`at_a_stone_wall_a_skeleton_climbs_it_where_it_stands`; till 2026-11-29 it crowded by the giant, never onto the wall, and climbed only with no giant).
512. A road runs on through a gatehouse's site; a skeleton tears a section going up down to its trench; a gatehouse burnt out is a gap, open, and raised again (`a_wall_going_up_is_torn_down_and_a_burnt_gatehouse_raised_again`).
513. A wall pulled down section by section: its remembered end moves to the end of what is left, a shared end stays, an empty wall is forgotten and nothing new joins it (`a_wall_pulled_down_moves_its_ends`).
514. The key list in the window as it opens (320 x 180 UI pixels) has a scrollbar: its thumb at the top, a press on it moves nothing wherever the list stands, dragged to the bottom it shows the last rows, a press under it goes a page down; with room for every row there is none (`tests/menus.rs`).
515. A pinned card taller than the room under it (the town hall's, at 320 x 180 UI pixels) scrolls: the wheel over it to the end and no further, the zoom left alone; a good scrolled into view is clicked where it is drawn; the thumb dragged up scrolls it back (`src/ui.rs`, unit test `a_card_taller_than_the_screen_scrolls`).
516. A town of the villagers' own on a 2048 map (seed 2, of six the slowest to stone) has a stone quarry and 250 px of stone road by midsummer, day 12 (`tests/roads.rs`; 300 until 2026-11-25, when a fifth less stone was mined).
517. A click on the town hall with its settlers crowded round it pins the hall's card, not a settler; no build area is ringed, the hall planning none (`src/ui.rs`, unit test `a_click_on_the_crowded_hall_pins_it`).
518. A mine's yard holds four slots (2026-11-24, with its fourth miner): with three slots' worth waiting its miners still have work, with four it is full (`a_mines_yard_holds_four_slots`).
519. Swordsmen break the line to fight: three of the dead close before a posted company, at least two swordsmen leave their places for them, the line does not wheel about, the dead are cut down, and every swordsman is back in his place after (`swordsmen_break_the_line_to_fight`).
520. Two swords at a weaponsmith, under a slot's worth, with a house site waiting: both reach the armory, not the nearer town hall, before the house is built (`arms_at_a_smith_go_to_the_armory_first`).
521. Arrows by the arrow: 45 typed into an arrowsmith's arrow order is three sheaves, and its tip shows 60 more ordered (`src/ui.rs`, unit test `arrows_are_counted_by_the_arrow`).
522. A fishery is no way across: by a 20 px river narrowing to 4 or 2 px beside it the far bank stays out of reach; on a 12 px river none is placed (THE WATER IS TOO NARROW FOR A PIER) (`a_fishery_is_no_way_across_the_river`).
523. One of the dead in the town finds its way round a pond of 30 x 70 px to the house beyond and sets it alight (`tests/audit_proofs.rs`, `the_dead_find_their_way_round_a_pond`).
524. With one of the dead standing 50 px from the hall's door for a week, out of reach on an islet, villagers hide, those a day without food slip out to eat, and nobody starves (`the_hungry_slip_out_of_hiding_to_eat`; before, 68 did).
525. Two cottages joined into a town house: nobody keeps the gone cottage as home, and the town house's residents are the villagers living in it (`tests/audit_proofs.rs`, `the_joined_cottages_household_lives_in_the_town_house`).
526. No building shuts its own door: 28 kinds, each layout, at 19 headings and four places against the grid of cells - the cell its door opens onto is open to walking, with a way out (`tests/audit_proofs.rs`, `no_building_shuts_its_own_door`; 39 were shut).
527. A bakery pulled down while a baker is out with its hand cart: the baker does not stand with it, and the cart is in a store within the day (`a_gone_workshops_cart_goes_to_a_store`).
528. Eight wood left in a barn, which keeps none, is carried to the hall's yards within a day, none lost (`wood_left_in_a_barn_is_carried_to_a_store_that_keeps_wood`).
529. A villager with a crow 54 px off runs past a store yard 30 px away to one 76 px away under a manned tower's bows; from a skeleton, to the nearer (`from_crows_villagers_run_to_shelter_under_a_tower`).
530. A tower pointed at: its reach ringed in gold, another tower's paler (`src/ui.rs`, unit test `a_tower_pointed_at_shows_every_towers_reach`).
531. One kept 600 px from home through every evening of five days, the pantry full: they eat when they come home, and are never more than a day without (`one_home_late_still_has_supper`; before, they starved).
532. With every store empty and a market 500 px from the houses kept stocked, nobody starves in a week (`with_the_stores_empty_people_eat_at_a_market_however_far`; before, they went 3 days without and starved).
533. Of 70 guests five days in the town some stay, and none of those starves of the visit (`a_guest_who_stays_does_not_starve_of_the_visit`; before, 16 of 22 did, beside 5,000 food).
534. A horse farm's count toward its next foal is not goods waiting: with no horses wanted it is not wanted, its pair unfed short of hay, never full; a mine with no miners wanted and a slot's worth left is not wanted, with four slots full (`a_horse_farm_breeding_is_never_full`, `a_mines_yard_holds_four_slots`).
535. A full mine with its own horse cart out, and no miners, is fetched from by the carriers within a day (`a_full_mine_is_fetched_from_by_the_haulers`).
536. Every workplace on its own (`tests/workplaces.rs`, about 5 s): the three mines, mill, bakery, smelter, smithy (with a forester's hut whose hands want tools), tannery, leatherworker, weaver, clay pit (by a pond), tile kiln and potter, each put first in a town of its own with what it uses in store, for three days: at work some of the hours, and in those making no less than half its card's figure for the hands it had (`every_workplace_makes_its_goods`).
537. A pig farm with a flock is heard as pigs, a horse farm with horses as horses, neither with none; an inn's crowd is those by the alehouse, not those by the hall (`src/audio.rs`, unit test `pigs_horses_and_an_inns_crowd`; the new beds, takes and tunes are in `the_town_has_its_sounds`, `buildings_have_their_sounds` and `the_town_has_its_tunes`).
538. No neighbour shuts a door: a house or a town house every 12 px round a stone quarry, a fire brigade and a farm, at five headings - 120 ticks on both doors' cells are open to walking (`tests/audit_proofs.rs`, `no_neighbour_shuts_a_door`; before, 16 of 2,975 pairs were shut, a house's door on the mine's horse pen). And test 8's neighbour, `a_pasture_is_never_fenced_round_a_house`, now asks that the house's door is walked to from the hall: the fence used to stand on its cell.
539. Eight guests at an alehouse over two nights: they sit more than 5 px from its door, and each takes a bed within 3 px of it (`a_guest_walks_to_the_inns_door_to_bed`; before, from 16.9 px off: gone from the table, at the door in the morning).
540. A second bridge marked out half over a first, a tree at its far end: its builders cannot walk to the tree, leave it, and the bridge is built within eight days (`a_site_whose_tree_cannot_be_walked_to_is_built`; before, 0 of 9,600 for as long as the game ran).
541. One of the dead in the town with a mass grave nearest and a barn beyond: it does not make for the grave, sets the barn alight within the day, and of six villagers beside the grave none hides in it (`a_mass_grave_is_neither_tinder_nor_shelter`; before, it stood at the grave and 8 hid there).
542. A hound in a town of a hall and three barns with nobody about: over a day it is never more than 1,200 ticks in one place (`a_hound_in_the_town_roams_from_building_to_building`; before, 5,600 and counting).
543. A group that spends a night in camp on its way in is not a day without food on the road (`newcomers_on_the_road_do_not_go_hungry`; before, a day hungry as they broke camp).
544. A panel pinned by the pin beside its X closes only by its X: the statistics stay open on Esc, which goes on to the game menu; the town screen unpinned closes on Esc, pinned neither on Esc nor on Tab (`a_pinned_panel_closes_only_by_its_x`).
545. The town hall's card pinned is held; a storage yard's then opens beside it, apart from it; a good clicked on the held card sets its flow at the hall; Esc closes the yard's card, never the held one; the held one's X closes it (`src/ui.rs`, unit test `a_held_card_stays_and_the_next_opens_beside_it`).
546. The title's scene, dry and in a thunderstorm as asked: its tavern, fire pit, dock and houses stand - fifty houses and more, the hall, market, mill, smithy, bakery, stores, a well, an alehouse and towers, turned at a dozen headings and more with few square to the frame, the road swinging 40 px and more across the town, a hundred and fifty people and more; and since 2026-11-27 a ring round it for a 3840 x 2160 screen - sixty buildings and more beyond what 1920 x 1080 shows, three farms and more, 30,000 px of fields, the town reaching all four edges of `TITLE_FRAME`; a stone wall on the east with a gatehouse and a garrison, its company of swordsmen up on the wall from the first frame, never coming down and walking 100 px and more along it; for three minutes it stays at dusk, nothing burns, nobody comes or goes, and horse carts pass (`tests/title_scene.rs`).
547. Forty newcomers waiting and a day of food a head: they come all the same, a group at least in two days (`those_waiting_to_come_come_whatever_the_stores_hold`; from 2026-11-24 to 11-26 none set out under the food bar).
548. A forager's card charts its food with today's 3 as the last bar, and the statistics panel's food counts it (`src/ui.rs`, unit test `a_foragers_days_end_with_today`).
549. A mine's card: its horses as a hay block, +0% with none, +50% with a fed pair (`src/ui.rs`, unit test `a_mines_horses_are_shown_as_its_tools`).
550. A chart of the days pointed at names that day alone - today so far, yesterday, n days ago - and the year off its bars (`src/ui/card.rs`, unit test `a_days_tip_is_the_day_pointed_at`).
551. Every garrison - bowmen's, swordsmen's, tower - is open with nothing else built (`every_garrison_is_open_from_the_start`; locked till a war stable stood, 2026-11-24 to 26).
552. The villagers' first tavern goes by the hall, inside a ring of houses 100 px out (`the_first_tavern_goes_by_the_hall`).
553. (Dropped 2026-11-26 with the war stable and its riders.)
554. A wall in hand shows its killing slits toward the dead: along a straight 60 px wall a white 2 x 2 dot before each slit, one every `BATTLEMENT` px, all on the dead's side (`src/ui.rs`, unit test `a_wall_shows_its_slits_toward_the_dead`).
555. Two of the dead lying 3,000 px from the only graveyard, twice as far as its field reaches, are carted in by way of the hall and buried within four days, by two carts at the most (`the_dead_far_from_any_graveyard_are_carted_in_and_buried`).
556. With a town planner or a tower in hand and the cursor off the map, a planner's site and a tower are ringed (`src/ui.rs`, unit test `rings_show_while_their_kind_is_in_hand`).
557. A mine with four miners over four days and nights, tools coming and wearing: its ring is always there, never goes back, moves at most a sliver a tick, holds still while nobody digs, and goes from full to empty at the tick a whole batch comes up into the yard; the stone reaches the stores (`a_mines_ring_fills_steadily_with_many_miners_over_days`; on the old ring it failed, jumping back and forth).
558. (Dropped 2026-11-26 with the war stable and its riders.)
559. On a walled map the dead come by its ways in: in the valley every raid rises at the east edge; through the passes the first two by the eastmost way, the next two by the second, and every one within 500 px of a way in.
560. The work order's panel: an arrow pair a trade, all on the screen above the build menu; the top trade has no up arrow; a down arrow moves a trade down a place, an up arrow up again; its X closes it (`tests/menus.rs`).
561. The smiths go where their work is wanted: a smithy by the storage yard four foresters stand about, not by the hall with one; no second one for the one forester left without, but one by the hall once three stand there, 400 px from the first at least; a weaponsmith within 120 px of the swordsmen's garrison, an arrowsmith of the archery range, and the next arrowsmith of a tower (`smiths_go_where_their_work_is`).
562. No next length is offered on a wall being drawn out: on open ground the next length follows the cursor; on a length already drawn (between its markers, and at its edge) none is offered and a click ends none; just off it, offered again; built, still the lengths drawn.
563. Scarce iron goes to tools first and the smiths do not multiply on it: of 5 ingots 4 are kept for a forester's eight tools, so no sword; a smith counts the metal on its own shelf, not another's; swords before mail though the mail is further short; no iron is brought for wooden arrows or to a smith with nothing to make; with no iron to spare and no ore neither another weaponsmith nor another smelter is wanted, with them both are - but no fourth weaponsmith for some 250 people; and the swords kept are the floor of 10 in an empty town, one for every tenth villager in a town of some 250 (`scarce_iron_goes_to_tools_first_and_smiths_do_not_multiply`).
564. The dead spread out: sixteen risen on one spot come in a band over 15 px wide, none within 3 px of another, and stand apart at the town hall; they wear the ground in a band 10 px wide and more.
565. A giant tramples the trees in its way: through a band of forest every tree whose crown came within GIANT_TRAMPLE of its feet is down with its trunk lying, no leaves under its feet, the trees off its way standing.
566. The sound list keeps what was heard in the order played, the newest first, a file played over and over on one row; a sound locked stays at the top past everything heard after; the play button asks for its file, a tune has none; ALL lists every file; the rows hold still under the mouse, a press on the list goes no further, and its buttons are on a 320 x 180 screen (`tests/menus.rs`).
567. The top bar's arrows: none and no bowmen with nothing in store; five sheaves put in a garrison and two bowmen hired there, every arrow counted where it lies - in store, at the garrison, or in a quiver - the quivers each to a tenth, and a ballista's bolts (`the_top_bar_counts_every_arrow`).
568. Villagers fetch spare bows and arrows: with no garrison, four bows in an armory go to four villagers, each with ten iron-headed arrows, two sheaves opened, none to the guard; with a bowmen's garrison's reserve wanting them, none.
569. A villager shoots the dead then goes on: one of the dead within range brought down with some arrows left, and back to what they were doing; with two arrows and a tough one, both shot, the dead struck, then off to shelter. With arrows left and one of the dead come straight on, they shoot at it and run before it is within 24 px, never shooting with it closer.
570. An arrowsmith arms the villagers: with no garrison, three in four grown villagers have a bow and ten arrows after six days, made at the arrowsmith's.
571. The build menu by the bottom row: before the town hall 1 is the hall, not a speed; with no list open 3 is the third speed; `<` opens the homes and 2 picks the town house and shuts the list, the speed as it was; Z opens the food, Z again shuts it; Esc puts the building away and then shuts the list; a locked tavern is refused with its list left open. A `settings.txt` without `key layout = 3` has its keys left (`tests/menus.rs`).
572. The build tabs stay clear of the minimap and the left-hand buttons at 320 to 640 UI pixels wide (`src/ui.rs`, unit test).
573. A wall crosses a river 40 px wide, standing in it; drawn across 100 px of water or the sea it is laid on both banks and nowhere in the water (`a_wall_crosses_a_river_but_not_wider_water`).
574. One who has strayed onto a pixel of mountain, or of the sea, walks off it: slowly, as through water, where at no pace they stood there for good.
575. A forester's hut the villagers found about a town planner, in the middle of a town of houses 90 px out every way, stands at least 48 px from every home (`a_foresters_hut_by_a_planner_stands_out_of_its_town`).
576. A skeleton come to a sealed stone wall climbs over it where it stands, a giant held short of the wall or not, and the stone is never set alight (`at_a_stone_wall_a_skeleton_climbs_it_where_it_stands`; till 2026-11-29 it crowded by the giant, never onto the wall, and climbed only with no giant).
577. A road runs on through a gatehouse's site; a skeleton tears a section going up down to its trench; a gatehouse burnt out is a gap, open, and raised again (`a_wall_going_up_is_torn_down_and_a_burnt_gatehouse_raised_again`).
578. A wall pulled down section by section: its remembered end moves to the end of what is left, a shared end stays, an empty wall is forgotten and nothing new joins it (`a_wall_pulled_down_moves_its_ends`).
579. The key list in the window as it opens (320 x 180 UI pixels) has a scrollbar: its thumb at the top, a press on it moves nothing wherever the list stands, dragged to the bottom it shows the last rows, a press under it goes a page down; with room for every row there is none (`tests/menus.rs`).
580. A pinned card taller than the room under it (the town hall's, at 320 x 180 UI pixels) scrolls: the wheel over it to the end and no further, the zoom left alone; a good scrolled into view is clicked where it is drawn; the thumb dragged up scrolls it back (`src/ui.rs`, unit test `a_card_taller_than_the_screen_scrolls`).
581. A town of the villagers' own on a 2048 map (seed 2, of six the slowest to stone) has a stone quarry and 250 px of stone road by midsummer, day 12 (`tests/roads.rs`; 300 until 2026-11-25, when a fifth less stone was mined).
582. A click on the town hall with its settlers crowded round it pins the hall's card, not a settler; no build area is ringed, the hall planning none (`src/ui.rs`, unit test `a_click_on_the_crowded_hall_pins_it`).
583. A mine's yard holds four slots (2026-11-24, with its fourth miner): with three slots' worth waiting its miners still have work, with four it is full (`a_mines_yard_holds_four_slots`).
584. Swordsmen break the line to fight: three of the dead close before a posted company, at least two swordsmen leave their places for them, the line does not wheel about, the dead are cut down, and every swordsman is back in his place after (`swordsmen_break_the_line_to_fight`).
585. Two swords at a weaponsmith, under a slot's worth, with a house site waiting: both reach the armory, not the nearer town hall, before the house is built (`arms_at_a_smith_go_to_the_armory_first`).
586. Arrows by the arrow: 45 typed into an arrowsmith's arrow order is three sheaves, and its tip shows 60 more ordered (`src/ui.rs`, unit test `arrows_are_counted_by_the_arrow`).
587. A fishery is no way across: by a 20 px river narrowing to 4 or 2 px beside it the far bank stays out of reach; on a 12 px river none is placed (THE WATER IS TOO NARROW FOR A PIER) (`a_fishery_is_no_way_across_the_river`).
588. One of the dead in the town finds its way round a pond of 30 x 70 px to the house beyond and sets it alight (`tests/audit_proofs.rs`, `the_dead_find_their_way_round_a_pond`).
589. With one of the dead standing 50 px from the hall's door for a week, out of reach on an islet, villagers hide, those a day without food slip out to eat, and nobody starves (`the_hungry_slip_out_of_hiding_to_eat`; before, 68 did).
590. Two cottages joined into a town house: nobody keeps the gone cottage as home, and the town house's residents are the villagers living in it (`tests/audit_proofs.rs`, `the_joined_cottages_household_lives_in_the_town_house`).
591. No building shuts its own door: 28 kinds, each layout, at 19 headings and four places against the grid of cells - the cell its door opens onto is open to walking, with a way out (`tests/audit_proofs.rs`, `no_building_shuts_its_own_door`; 39 were shut).
592. A bakery pulled down while a baker is out with its hand cart: the baker does not stand with it, and the cart is in a store within the day (`a_gone_workshops_cart_goes_to_a_store`).
593. Eight wood left in a barn, which keeps none, is carried to the hall's yards within a day, none lost (`wood_left_in_a_barn_is_carried_to_a_store_that_keeps_wood`).
594. A villager with a crow 54 px off runs past a store yard 30 px away to one 76 px away under a manned tower's bows; from a skeleton, to the nearer (`from_crows_villagers_run_to_shelter_under_a_tower`).
595. A tower pointed at: its reach ringed in gold, another tower's paler (`src/ui.rs`, unit test `a_tower_pointed_at_shows_every_towers_reach`).
596. One kept 600 px from home through every evening of five days, the pantry full: they eat when they come home, and are never more than a day without (`one_home_late_still_has_supper`; before, they starved).
597. With every store empty and a market 500 px from the houses kept stocked, nobody starves in a week (`with_the_stores_empty_people_eat_at_a_market_however_far`; before, they went 3 days without and starved).
598. Of 70 guests five days in the town some stay, and none of those starves of the visit (`a_guest_who_stays_does_not_starve_of_the_visit`; before, 16 of 22 did, beside 5,000 food).
599. A horse farm's count toward its next foal is not goods waiting: with no horses wanted it is not wanted, its pair unfed short of hay, never full; a mine with no miners wanted and a slot's worth left is not wanted, with four slots full (`a_horse_farm_breeding_is_never_full`, `a_mines_yard_holds_four_slots`).
600. A full mine with its own horse cart out, and no miners, is fetched from by the carriers within a day (`a_full_mine_is_fetched_from_by_the_haulers`).
601. Every workplace on its own (`tests/workplaces.rs`, about 5 s): the three mines, mill, bakery, smelter, smithy (with a forester's hut whose hands want tools), tannery, leatherworker, weaver, clay pit (by a pond), tile kiln and potter, each put first in a town of its own with what it uses in store, for three days: at work some of the hours, and in those making no less than half its card's figure for the hands it had (`every_workplace_makes_its_goods`).
602. A pig farm with a flock is heard as pigs, a horse farm with horses as horses, neither with none; an inn's crowd is those by the alehouse, not those by the hall (`src/audio.rs`, unit test `pigs_horses_and_an_inns_crowd`; the new beds, takes and tunes are in `the_town_has_its_sounds`, `buildings_have_their_sounds` and `the_town_has_its_tunes`).
603. No neighbour shuts a door: a house or a town house every 12 px round a stone quarry, a fire brigade and a farm, at five headings - 120 ticks on both doors' cells are open to walking (`tests/audit_proofs.rs`, `no_neighbour_shuts_a_door`; before, 16 of 2,975 pairs were shut, a house's door on the mine's horse pen). And test 8's neighbour, `a_pasture_is_never_fenced_round_a_house`, now asks that the house's door is walked to from the hall: the fence used to stand on its cell.
604. Eight guests at an alehouse over two nights: they sit more than 5 px from its door, and each takes a bed within 3 px of it (`a_guest_walks_to_the_inns_door_to_bed`; before, from 16.9 px off: gone from the table, at the door in the morning).
605. A second bridge marked out half over a first, a tree at its far end: its builders cannot walk to the tree, leave it, and the bridge is built within eight days (`a_site_whose_tree_cannot_be_walked_to_is_built`; before, 0 of 9,600 for as long as the game ran).
606. One of the dead in the town with a mass grave nearest and a barn beyond: it does not make for the grave, sets the barn alight within the day, and of six villagers beside the grave none hides in it (`a_mass_grave_is_neither_tinder_nor_shelter`; before, it stood at the grave and 8 hid there).
607. A hound in a town of a hall and three barns with nobody about: over a day it is never more than 1,200 ticks in one place (`a_hound_in_the_town_roams_from_building_to_building`; before, 5,600 and counting).
608. A group that spends a night in camp on its way in is not a day without food on the road (`newcomers_on_the_road_do_not_go_hungry`; before, a day hungry as they broke camp).
609. A panel pinned by the pin beside its X closes only by its X: the statistics stay open on Esc, which goes on to the game menu; the town screen unpinned closes on Esc, pinned neither on Esc nor on Tab (`a_pinned_panel_closes_only_by_its_x`).
610. The town hall's card pinned is held; a storage yard's then opens beside it, apart from it; a good clicked on the held card sets its flow at the hall; Esc closes the yard's card, never the held one; the held one's X closes it (`src/ui.rs`, unit test `a_held_card_stays_and_the_next_opens_beside_it`).
611. The title's scene, dry and in a thunderstorm as asked: its tavern, fire pit, dock and houses stand - fifty houses and more, the hall, market, mill, smithy, bakery, stores, a well, an alehouse and towers, turned at a dozen headings and more with few square to the frame, the road swinging 40 px and more across the town, a hundred and fifty people and more; and since 2026-11-27 a ring round it for a 3840 x 2160 screen - sixty buildings and more beyond what 1920 x 1080 shows, three farms and more, 30,000 px of fields, the town reaching all four edges of `TITLE_FRAME`; a stone wall on the east with a gatehouse and a garrison, its company of swordsmen up on the wall from the first frame, never coming down and walking 100 px and more along it; for three minutes it stays at dusk, nothing burns, nobody comes or goes, and horse carts pass (`tests/title_scene.rs`).
612. A forager's card charts its food with today's 3 as the last bar, and the statistics panel's food counts it (`src/ui.rs`, unit test `a_foragers_days_end_with_today`).
613. A mine's card: its horses as a hay block, +0% with none, +50% with a fed pair (`src/ui.rs`, unit test `a_mines_horses_are_shown_as_its_tools`).
614. A chart of the days pointed at names that day alone - today so far, yesterday, n days ago - and the year off its bars (`src/ui/card.rs`, unit test `a_days_tip_is_the_day_pointed_at`).
615. Archery and swordsmen are locked until a war stable stands, built or marked (`archery_and_swordsmen_wait_for_a_war_stable`).
616. The villagers' first tavern goes by the hall, inside a ring of houses 100 px out (`the_first_tavern_goes_by_the_hall`).
617. A war stable called to arms at ten in the morning has horses led over and its first raiders enlisted within four hours, the same day (`a_war_stable_called_to_arms_has_its_horses_the_same_day`).
618. A wall in hand shows its killing slits toward the dead: along a straight 60 px wall a white 2 x 2 dot before each slit, one every `BATTLEMENT` px, all on the dead's side (`src/ui.rs`, unit test `a_wall_shows_its_slits_toward_the_dead`).
619. Two of the dead lying 3,000 px from the only graveyard, twice as far as its field reaches, are carted in by way of the hall and buried within four days, by two carts at the most (`the_dead_far_from_any_graveyard_are_carted_in_and_buried`).
620. With a town planner or a tower in hand and the cursor off the map, a planner's site and a tower are ringed (`src/ui.rs`, unit test `rings_show_while_their_kind_is_in_hand`).
621. A mine with four miners over four days and nights, tools coming and wearing: its ring is always there, never goes back, moves at most a sliver a tick, holds still while nobody digs, and goes from full to empty at the tick a whole batch comes up into the yard; the stone reaches the stores (`a_mines_ring_fills_steadily_with_many_miners_over_days`; on the old ring it failed, jumping back and forth).
622. The count: in a town with a fletcher and a weaponsmith and no garrison or armory, five days, tick by tick - each kind of arms in the count is the stores', the shelves' and the carriers' added up, the count and what is in use never fall, and what was made was seen on a shelf and in someone's hands (`what_is_made_is_counted_until_its_user_has_it`).
623. Twelve villagers each bring ten hides to a town with room for five more: all 120 are in the count after, the stores over their room (`a_load_no_store_has_room_for_is_not_lost`; before, 115 were gone).
624. Six of meat in hand and forage taken up: one of forage in hand, the six of meat in the stores (`a_load_in_hand_is_not_turned_into_another`).
625. A carrier who dies with nine of wood and a store's cart: the cart is in a store, the wood in the count (`a_carriers_load_and_cart_outlive_them`).
626. Nine of meat brought to a store with no barrels: six kept, three spoiled, counted as used and summed in `Game::spoiled` (`what_spoils_is_counted`).
627. A camp whose pieces' standing spots are shut off - a post driven in at each - is struck all the same, from beside them, and its company moves off (`a_tent_is_struck_from_beside_a_spot_that_cannot_be_stood_on`).
628. A company of six bowmen: on guard it shoots 90 px from where its bowmen stand and goes out over 500 px round its post; on hold over nothing; on attack anywhere; home in its garrison, 500 px round its door with nobody out to shoot (`a_bow_companys_reach_is_told`).
629. A pass through the mountains 8 or 16 px wide is walled off from face to face, sealed into the rock at both ends, and no way is left through (`a_narrow_pass_is_walled_off`; refused as too short until 2026-11-25). Any layout is taken: over a house (laid either side, the house untouched), across wide water, short, bent sharply (`wall_placement_rules_and_joins`).
630. With the whole east side, the way the first raids come from, a mountain range, the raid still rises on the map's edge - 32 px in from it, elsewhere - every one of the dead within 50 px of the border (`the_dead_rise_on_the_edge_even_with_their_side_shut`; before, it rose at (763, 512), inside).
631. The top bar's skull clicked four times with the dead in groups of five, three and one: the view goes to the five, the three, the one, the five again (`src/ui.rs`, unit test `the_skull_goes_to_each_group_of_the_dead`).
632. A necromancer by three of the fallen raises them one at a time, and each rises on the map's edge, not where the body lay (`a_necromancer_raises_the_fallen`; before, 112 px into the map).
633. The eye at the end of a company's row in its garrison's panel, clicked where it is drawn, picks the company out and takes the view as close as it goes: over its front line just hired, at its rally point; over its garrison when it is at home (`src/ui/army.rs`, unit test `a_companys_eye_shows_it`).
634. A raid of sixty and a giant, arrayed, comes on a front over 100 px across, halts out of a tower's bowshot from the town till it is gathered, and storms together: nobody at the town before the horn, the giant at its first building within 400 ticks of the rest (by the tide's measure since 2026-11-29; within 170 px of the hall till then) (`a_raid_gathers_out_of_bowshot_and_storms_together`).
635. A town planner's site, pinned, has its panel: its build area set to 40% holds, and the villagers build nothing in its ring until it is built, then do (`ui::tests::a_planners_site_can_be_set_before_it_is_built`).
636. With nothing wanted and 12 pots in store, a potter in a town of ten works on to MIN_STOCK (40) pottery and no further (`a_potter_keeps_the_stores_stocked_with_nothing_wanted`; the old rule stopped at 12).
637. A cottage and a town house, both lived in, with their fuel and none in the stores, each burn 10 logs' worth in four winter days - a quarter more than the 8 before 2026-11-25 (`houses_burn_a_quarter_more_in_winter`).
638. A bakery's ring with three bakers is one batch for them all: it never goes back, and comes round from full to empty as bread is made (`a_workshops_ring_is_one_batch_for_all_its_workers`).
639. One of the dead out of sight 340 px from a house that stands 1,500 px from the hall walks toward it, and is still over 150 px off after 300 ticks - not hurried as if far from the town (`the_dead_walk_the_last_of_the_way_to_a_town_grown_far_from_its_hall`).
640. A smithy is built of bricks: none can be placed before a brick kiln stands; its site, with wood to spare and no bricks in store, waits for them; the kiln fires them, the haulers carry them over and it is built with its 10 (`a_smithy_is_built_of_bricks_fired_for_it`).
641. An alehouse within a 20 s walk of a garrison's door marks it - its soldiers hit 10% harder - and a garrison 900 px off is not marked; the house beside it has its inn (`an_alehouse_rallies_the_garrisons_within_a_walk`).
642. With no garrison wanting armour and no wool, a leatherworker makes plain leather clothes while clothes are short, and no coats (`a_leatherworker_makes_leather_clothes`).
643. A company keeps together: on the march a swordsman pulled 40 px back hurries 20% faster while the company eases to 90% - back in place within 80 ticks (86 at the plain paces) - and with all in it marches at full pace again (`a_company_waits_for_its_stragglers`).
644. The war map's button under the gear, clicked where it is drawn, turns the war map off, and again on (`src/ui.rs`, unit test `the_war_map_button_turns_it_off_and_on`).
645. Bricks come early: in spring with no iron mine nobody marks a brick kiln (a clay pit comes regardless since 2026-11-26); an iron mine placed, the villagers mark a clay pit at water 600 px off (beyond the old 320) and a brick kiln with no stone in store; from the first day of summer a second kiln (`bricks_are_started_by_an_iron_mine_and_by_summer`).
646. A skeleton at a stone wall's gatehouse batters it and never sets it alight; knocked down, it is mended with the skeleton 40 px out on the road (`a_gatehouse_is_battered_not_burnt_and_a_breach_is_mended`; before, nobody went near it).
647. An iron arrow coming down 4 px from a hound strikes it every time; 4 px from a skeleton it misses (`arrows_strike_a_hound_a_little_farther_off`).
648. Late in the evening - past anyone's own working day - a wall's builders still build and it rises, while a house's site stands still (`walls_are_built_into_the_evening`).
649. A company on guard sent somewhere goes there first: with one of the dead within its reach off to the side, it marches straight to the point; there, on guard again, it goes out after it (`a_company_sent_somewhere_goes_there_first`; before 2026-11-26 it turned after the dead at once).
650. A tower's crew set to 4, 2 and 0 by `Command::Crew`: raised, cut, let go; twelve grown villagers hiding in it with the dead near: ten of them up at its places, shooting (`a_towers_crew_is_set_and_its_refugees_take_the_open_places`).
651. A tower's panel has a crew slider; pressed two fifths along, the tower gets a crew of four (`a_towers_crew_slider_sets_its_crew`).
652. Attacked at night, the guards off shift leave their beds and man the towers (`attacked_every_guard_mans_the_towers`).
653. A crow near a tower: villagers near by, no guards, go up it, and come down once it is gone (`villagers_near_a_tower_go_up_it_against_flyers`).
654. With 25 houses the villagers found a tower among them in the first winter, not at mid-year (`from_the_first_winter_villagers_found_a_tower_among_the_houses`).
655. The top bar's tips lie over a pinned card: a good pointed at shows its table pixel for pixel the same with the town hall's card pinned beneath it as with none (`src/ui.rs`, unit test `the_top_bars_tips_lie_over_a_pinned_card`; before 2026-11-26 the card covered it).
656. Coal and iron mines are locked, naming the stone quarry, until a stone quarry is marked, then open (`coal_and_iron_mines_wait_for_a_stone_mine`).
657. A town started from its hall alone, by water 300 px off, has its first clay pit built by the sixth day of spring (`the_first_clay_pit_stands_by_the_sixth_day_of_spring`; on day 3 here; none by then before 2026-11-26).
658. A hauler has no ring; a warehouse and a garrison still do (`a_hauler_has_no_ring`).
659. No raid in Y2 brings crows, the first raids of Y3 do (`no_crows_before_the_third_year`).
660. Six houses out of every market's reach in a town of eight people get a market among them; five do not (`a_neighbourhood_of_six_houses_without_a_market_gets_one`).
661. Arms by summer: left to the villagers with no garrison, the first arrowsmith is marked before summer's 5th day and by its 7th a weaponsmith, its stone quarry, coal mine, iron mine and smelter marked first (`an_arrowsmith_and_a_weaponsmith_by_summer`; none at all before 2026-11-26).
662. A carpenter's (locked, no forester) burnt down with one of the dead near the town is not marked out again; the dead gone, it is - the same kind, place and way round - and its ruin cleared (`a_building_burnt_down_is_marked_out_again`).
663. A volume slider is linear in the sound's level: every step from 1 to 10 is that many tenths of full (`a_slider_is_linear_in_level`).
664. A new game starts with the town hall in hand and the start message up, saying to mark where it shall stand; a game loaded with nothing in hand (`src/ui.rs`, unit test `a_new_game_starts_with_the_town_hall_in_hand`).
665. A smithy clicked: one Esc closes its card and its people's marks together, and so does a right click, which never asks for the game menu (`one_esc_or_a_right_click_closes_a_building_clicked`, `tests/menus.rs`).
666. The notice that the dead have come is up after 6 s and gone after 11; the trader's, with no timer, stays (`the_dead_notice_closes_after_ten_seconds`).
667. One of the dead coming in from the north, the town hall and two houses to the south, a bowmen's garrison off to the east: it goes to the garrison (`the_dead_make_for_a_garrison_first`; before, to the houses).
668. With a garrison's card open, a right click on the map puts its rally point there; with a house in hand the same click only puts the house away (`a_right_click_sets_the_open_garrisons_rally_point`).
669. Forty newcomers waiting and a day of food a head: no group sets out in two days; with the stores filled they come (`those_waiting_to_come_wait_for_the_stores`; before, 28 walked in).
670. A forager's card charts its food with today's 3 as the last bar, and the statistics panel's food counts it (`src/ui.rs`, unit test `a_foragers_days_end_with_today`).
671. A mine's card: its horses as a hay block, +0% with none, +50% with a fed pair (`src/ui.rs`, unit test `a_mines_horses_are_shown_as_its_tools`).
672. A chart of the days pointed at names that day alone - today so far, yesterday, n days ago - and the year off its bars (`src/ui/card.rs`, unit test `a_days_tip_is_the_day_pointed_at`).
673. Every garrison - bowmen's, swordsmen's, tower - is open with nothing else built (`every_garrison_is_open_from_the_start`; locked till a war stable stood, 2026-11-24 to 26).
674. The villagers' first tavern goes by the hall, inside a ring of houses 100 px out (`the_first_tavern_goes_by_the_hall`).
675. (Dropped 2026-11-26 with the war stable and its riders.)
676. A wall in hand shows its killing slits toward the dead: along a straight 60 px wall a white 2 x 2 dot before each slit, one every `BATTLEMENT` px, all on the dead's side (`src/ui.rs`, unit test `a_wall_shows_its_slits_toward_the_dead`).
677. Two of the dead lying 3,000 px from the only graveyard, twice as far as its field reaches, are carted in by way of the hall and buried within four days, by two carts at the most (`the_dead_far_from_any_graveyard_are_carted_in_and_buried`).
678. With a town planner or a tower in hand and the cursor off the map, a planner's site and a tower are ringed (`src/ui.rs`, unit test `rings_show_while_their_kind_is_in_hand`).
679. A mine with four miners over four days and nights, tools coming and wearing: its ring is always there, never goes back, moves at most a sliver a tick, holds still while nobody digs, and goes from full to empty at the tick a whole batch comes up into the yard; the stone reaches the stores (`a_mines_ring_fills_steadily_with_many_miners_over_days`; on the old ring it failed, jumping back and forth).
680. The count: in a town with a fletcher and a weaponsmith and no garrison or armory, five days, tick by tick - each kind of arms in the count is the stores', the shelves' and the carriers' added up, the count and what is in use never fall, and what was made was seen on a shelf and in someone's hands (`what_is_made_is_counted_until_its_user_has_it`).
681. Twelve villagers each bring ten hides to a town with room for five more: all 120 are in the count after, the stores over their room (`a_load_no_store_has_room_for_is_not_lost`; before, 115 were gone).
682. Six of meat in hand and forage taken up: one of forage in hand, the six of meat in the stores (`a_load_in_hand_is_not_turned_into_another`).
683. A carrier who dies with nine of wood and a store's cart: the cart is in a store, the wood in the count (`a_carriers_load_and_cart_outlive_them`).
684. Nine of meat brought to a store with no barrels: six kept, three spoiled, counted as used and summed in `Game::spoiled` (`what_spoils_is_counted`).
685. A camp whose pieces' standing spots are shut off - a post driven in at each - is struck all the same, from beside them, and its company moves off (`a_tent_is_struck_from_beside_a_spot_that_cannot_be_stood_on`).
686. A company of six bowmen: on guard it shoots 90 px from where its bowmen stand and goes out over 500 px round its post; on hold over nothing; on attack anywhere; home in its garrison, 500 px round its door with nobody out to shoot (`a_bow_companys_reach_is_told`).
687. A pass through the mountains 8 or 16 px wide is walled off from face to face, sealed into the rock at both ends, and no way is left through (`a_narrow_pass_is_walled_off`; refused as too short until 2026-11-25). Any layout is taken: over a house (laid either side, the house untouched), across wide water, short, bent sharply (`wall_placement_rules_and_joins`).
688. With the whole east side, the way the first raids come from, a mountain range, the raid still rises on the map's edge - 32 px in from it, elsewhere - every one of the dead within 50 px of the border (`the_dead_rise_on_the_edge_even_with_their_side_shut`; before, it rose at (763, 512), inside).
689. The top bar's skull clicked four times with the dead in groups of five, three and one: the view goes to the five, the three, the one, the five again (`src/ui.rs`, unit test `the_skull_goes_to_each_group_of_the_dead`).
690. A necromancer by three of the fallen raises them one at a time, and each rises on the map's edge, not where the body lay (`a_necromancer_raises_the_fallen`; before, 112 px into the map).
691. The eye at the end of a company's row in its garrison's panel, clicked where it is drawn, picks the company out and takes the view as close as it goes: over its front line just hired, at its rally point; over its garrison when it is at home (`src/ui/army.rs`, unit test `a_companys_eye_shows_it`).
692. A raid of sixty and a giant, arrayed, comes on a front over 100 px across, halts out of a tower's bowshot from the town till it is gathered, and storms together: nobody at the town before the horn, the giant at its first building within 400 ticks of the rest (by the tide's measure since 2026-11-29; within 170 px of the hall till then) (`a_raid_gathers_out_of_bowshot_and_storms_together`).
693. A town planner's site, pinned, has its panel: its build area set to 40% holds, and the villagers build nothing in its ring until it is built, then do (`ui::tests::a_planners_site_can_be_set_before_it_is_built`).
694. With nothing wanted and 12 pots in store, a potter in a town of ten works on to MIN_STOCK (40) pottery and no further (`a_potter_keeps_the_stores_stocked_with_nothing_wanted`; the old rule stopped at 12).
695. A cottage and a town house, both lived in, with their fuel and none in the stores, each burn 10 logs' worth in four winter days - a quarter more than the 8 before 2026-11-25 (`houses_burn_a_quarter_more_in_winter`).
696. A bakery's ring with three bakers is one batch for them all: it never goes back, and comes round from full to empty as bread is made (`a_workshops_ring_is_one_batch_for_all_its_workers`).
697. One of the dead out of sight 340 px from a house that stands 1,500 px from the hall walks toward it, and is still over 150 px off after 300 ticks - not hurried as if far from the town (`the_dead_walk_the_last_of_the_way_to_a_town_grown_far_from_its_hall`).
698. A smithy is built of bricks: none can be placed before a brick kiln stands; its site, with wood to spare and no bricks in store, waits for them; the kiln fires them, the haulers carry them over and it is built with its 10 (`a_smithy_is_built_of_bricks_fired_for_it`).
699. An alehouse within a 20 s walk of a garrison's door marks it - its soldiers hit 10% harder - and a garrison 900 px off is not marked; the house beside it has its inn (`an_alehouse_rallies_the_garrisons_within_a_walk`).
700. With no garrison wanting armour and no wool, a leatherworker makes plain leather clothes while clothes are short, and no coats (`a_leatherworker_makes_leather_clothes`).
701. A company keeps together: on the march a swordsman pulled 40 px back hurries 20% faster while the company eases to 90% - back in place within 80 ticks (86 at the plain paces) - and with all in it marches at full pace again (`a_company_waits_for_its_stragglers`).
702. The war map's button under the gear, clicked where it is drawn, turns the war map off, and again on (`src/ui.rs`, unit test `the_war_map_button_turns_it_off_and_on`).
703. Bricks come early: in spring with no iron mine nobody marks a brick kiln (a clay pit comes regardless since 2026-11-26); an iron mine placed, the villagers mark a clay pit at water 600 px off (beyond the old 320) and a brick kiln with no stone in store; from the first day of summer a second kiln (`bricks_are_started_by_an_iron_mine_and_by_summer`).
704. A skeleton at a stone wall's gatehouse batters it and never sets it alight; knocked down, it is mended with the skeleton 40 px out on the road (`a_gatehouse_is_battered_not_burnt_and_a_breach_is_mended`; before, nobody went near it).
705. An iron arrow coming down 4 px from a hound strikes it every time; 4 px from a skeleton it misses (`arrows_strike_a_hound_a_little_farther_off`).
706. Late in the evening - past anyone's own working day - a wall's builders still build and it rises, while a house's site stands still (`walls_are_built_into_the_evening`).
707. A company on guard sent somewhere goes there first: with one of the dead within its reach off to the side, it marches straight to the point; there, on guard again, it goes out after it (`a_company_sent_somewhere_goes_there_first`; before 2026-11-26 it turned after the dead at once).
708. A tower's crew set to 4, 2 and 0 by `Command::Crew`: raised, cut, let go; twelve grown villagers hiding in it with the dead near: ten of them up at its places, shooting (`a_towers_crew_is_set_and_its_refugees_take_the_open_places`).
709. A tower's panel has a crew slider; pressed two fifths along, the tower gets a crew of four (`a_towers_crew_slider_sets_its_crew`).
710. Attacked at night, the guards off shift leave their beds and man the towers (`attacked_every_guard_mans_the_towers`).
711. A crow near a tower: villagers near by, no guards, go up it, and come down once it is gone (`villagers_near_a_tower_go_up_it_against_flyers`).
712. With 25 houses the villagers found a tower among them in the first winter, not at mid-year (`from_the_first_winter_villagers_found_a_tower_among_the_houses`).
713. The top bar's tips lie over a pinned card: a good pointed at shows its table pixel for pixel the same with the town hall's card pinned beneath it as with none (`src/ui.rs`, unit test `the_top_bars_tips_lie_over_a_pinned_card`; before 2026-11-26 the card covered it).
714. Coal and iron mines are locked, naming the stone quarry, until a stone quarry is marked, then open (`coal_and_iron_mines_wait_for_a_stone_mine`).
715. A town started from its hall alone, by water 300 px off, has its first clay pit built by the sixth day of spring (`the_first_clay_pit_stands_by_the_sixth_day_of_spring`; on day 3 here; none by then before 2026-11-26).
716. With a garrison's card open, a right click on the map puts its rally point there; with a house in hand the same click only puts the house away (`a_right_click_sets_the_open_garrisons_rally_point`).
717. A hauler has no ring; a warehouse and a garrison still do (`a_hauler_has_no_ring`).
718. No raid in Y2 brings crows, the first raids of Y3 do (`no_crows_before_the_third_year`).
719. Six houses out of every market's reach in a town of eight people get a market among them; five do not (`a_neighbourhood_of_six_houses_without_a_market_gets_one`).
720. Arms by summer: left to the villagers with no garrison, the first arrowsmith is marked before summer's 5th day and by its 7th a weaponsmith, its stone quarry, coal mine, iron mine and smelter marked first (`an_arrowsmith_and_a_weaponsmith_by_summer`; none at all before 2026-11-26).
721. A carpenter's (locked, no forester) burnt down with one of the dead near the town is not marked out again; the dead gone, it is - the same kind, place and way round - and its ruin cleared (`a_building_burnt_down_is_marked_out_again`).
722. A volume slider is linear in the sound's level: every step from 1 to 10 is that many tenths of full (`a_slider_is_linear_in_level`).
723. A new game starts with the town hall in hand and the start message up, saying to mark where it shall stand; a game loaded with nothing in hand (`src/ui.rs`, unit test `a_new_game_starts_with_the_town_hall_in_hand`).
724. A smithy clicked: one Esc closes its card and its people's marks together, and so does a right click, which never asks for the game menu (`one_esc_or_a_right_click_closes_a_building_clicked`, `tests/menus.rs`).
725. The notice that the dead have come is up after 6 s and gone after 11; the trader's, with no timer, stays (`the_dead_notice_closes_after_ten_seconds`).
726. One of the dead coming in from the north, the town hall and two houses to the south, a bowmen's garrison off to the east: it goes to the garrison (`the_dead_make_for_a_garrison_first`; before, to the houses).
727. Newcomers' food check: with the houses' pantries full the food shown lasts past the harvest and they may come; the stores alone do not (`newcomers_come_while_the_food_shown_lasts_to_the_harvest`).
728. With a forester alone the weaponsmith and the militia hall are open; with no iron the weaponsmith makes wooden spears, then wooden shields; four militia hired each get a spear and a shield (a blow more to fell), and they put down one of the dead (`militia_are_raised_with_wooden_arms_and_fight`).
729. A tree on a house's site falls and lies felled before any wood counts, and is cut up where it lies (`a_sites_tree_falls_and_is_cut_up_where_it_lies`).
730. A raid after one of 300 brings no fewer (`a_wave_is_never_smaller_than_the_last`); no giant in Y1, from Y2 each raid brings what the field is short of (`giants_come_by_the_field_from_the_second_year`, was `giants_come_by_chance_from_the_fourth_raid`).
731. A woodwright opens with a forester; the weaponsmith waits for a woodwright, then a brick kiln; both it and the smelter take 26 bricks; the woodwright makes wooden spears and shields, the weaponsmith none; the arrowsmith is a fletcher by name (`a_woodwright_before_the_weaponsmith`).
732. Soldiers and the dead over hard ground (`tests/pathing.rs`, `soldiers_and_the_dead_cross_every_ground`): on maps painted by hand - a mountain ridge with a pass, a deep lake, a stream of 4 px and a stream's thin top of 6 px to wade, a river with a bridge, and the ridge with a stream down its pass and a lake beyond - a company of swordsmen and one of bowmen march east and back in order (there in time, never over 60 px from the company's middle, every soldier over the middle within 60 px of the rest - one way, not split - nobody standing still out of their place for 600 ticks, nobody on a mountain, deep water or a river too wide to wade, nobody on any of it - its edge, a stream - for over 400 ticks at a time); a raid of every kind (skeletons, the armoured, a giant, hounds, the bloated, a necromancer, crows) comes to the town, and so does the game's own first raid, mustered and storming (none standing still out of it - a necromancer at its work excepted - all within 200 px of the hall; crows fly over anything); and both companies on attack put down eight of the dead held across it within 1,500 ticks. (Before 2026-11-26 the game's raid stood more than a day at a lake's ends, split round it, and one of the dead stood in a lake's shallows where its shore counted as a stream.)
733. With no way over a river a company sent over halts in order on its own bank, its march over there (its post where it stands, its order again), and one on attack against the dead over it stands on its bank (`with_no_way_over_a_company_halts_on_its_own_bank`; before 2026-11-26 its middle went on over the water).
734. A wide river down a 4,096 px map, its one bridge 1,700 px up from the straight way: a company sent over goes round by the bridge in order, never over 150 px from its middle (`a_company_goes_round_by_a_far_bridge_in_order`; before 2026-11-26, 1,800 px - its middle straight over the water, its soldiers trailing round one by one).
735. A crowd of the dead - forty, two giants, four hounds, six in armour - comes through a ridge's pass to the town, none stuck (`a_crowd_of_the_dead_comes_through_a_pass`).
736. On a generated map of each layout (valleys, passes, open land; seed 1) the town's company sent 700 px eight ways gets in order wherever it may stand, nobody stuck or on shut ground (`a_company_marches_out_in_order_on_every_layout`; `SEEDS=1,2,3 ... -- --ignored marches_on_more_maps` for more - on 2026-11-26 seeds 1 to 6 of each, 144 marches, all in order). "Shut ground" in these checks is a mountain, deep water, the sea or water no stream's cell is by, more than its outermost pixel: the walking grid is in cells of 4 px, so one going by may tread the edge pixel of a mountain or a shore, and wade a stream's water a cell from its ford (`Game::wades`).
737. The first raid on a map of passes and one of open land (seed 1) comes on to the town, none standing still on the way (`tests/dead_stuck.rs`, `a_first_raid_reaches_the_town_over_passes_and_open_land`; before 2026-11-26 two stood for good 450 px out on the few open pixels of a cell shut by water, and three in the town).
738. An iron mine waits for a coal mine (its site enough), a spinner for a sheep farm, a farm not enough, and a weaver for a spinner (`an_iron_mine_after_a_coal_mine_and_a_weaver_after_sheep`; `coal_and_iron_mines_wait_for_a_stone_mine` goes on to the coal mine).
739. The settings page has DEFAULTS beside BACK (`the_settings_page_has_defaults_beside_back`).
740. A bridge fitted over a 20 px river is half 16 long: 10 of water and 6 onto each bank (`a_bridge_reaches_six_pixels_onto_each_bank`).
741. On the war map a skull marks where the next wave rises: the first raids from the east, with the view on the town it is pinned to the view's right-hand edge, level with the spot; with the view on the spot, on it, its tip the day and the side; with the war map off, none (`src/ui.rs`, unit test `a_skull_marks_where_the_next_wave_rises`).
742. What the wave timer's tip tells of the next raid - its skeletons, hounds and the rest - is what comes, two raids running (`the_raid_told_ahead_is_the_raid_that_comes`).
743. A fire pit costs 5 stone and no wood; its site, with 30 stone in store and none for roads, is built in a day and the count holds 25 - none brought over (`a_fire_pit_is_built_of_stone`).
744. A new game on a generated map, its first two days: never more than four out for loose stones at once (three as an odd job, the one the town sends), some always, stone comes in (`not_everyone_runs_for_the_stones_at_the_start`; 37 of some 52 went before).
745. The town's haulers carry stone to a wall going up, though they never build it: a logistics center's crew brings stone from a yard far out to the wall's sections while others build, and the wall rises (`haulers_bring_stone_to_a_wall_they_do_not_build`).
746. A wall's star is its whole line's: starring one section stars every piece of that wall still going up - the far one of two walls - and its builders go to it, none to the near one; starring again takes the star off all of it (`a_walls_star_is_its_whole_lines`).
747. A wall going up is clicked as any building: its card is its whole line's (STONE WALL), with a star; clicked, the star stars every section, clicked again, none (`src/ui.rs`, unit test `a_wall_is_clicked_and_starred_whole`).
748. A carpenter's first cart stays at it as its own hand cart, none on its shelf; the second goes to the town (`a_carpenter_keeps_its_first_cart`).
749. The training ground: by day all ten of a garrison's company sent home walk to the ground near it and drill there, none is left on it at night, two days give 1.5 to 2 days of training each; and what training is worth goes in step - 1.6 days 5% more, 8 days 25%, 16 days and more 50% (`soldiers_drill_at_a_training_ground_by_day`).
750. Crows gravitate to grouped soldiers: with no one in sight one flies 750 px to a company far from the town instead of wheeling round it; in sight, a company 60 px off goes before a lone villager 20 px off, and with no soldier out the villager (`crows_go_for_grouped_soldiers`).
751. A mass grave with its cart horse home fetches 18 of the fallen 150 px off by horse cart, a full load of 6 a trip, in under two thirds of the time its diggers take on foot (about 1,000 ticks against 6,400), the cart back and its horse home after (`a_mass_grave_fetches_the_fallen_by_horse_cart`).
752. The title menu: under CONTINUE the day and people of the save it loads, at the foot the longest-held town; with neither, no lines; every button is pressed where it is drawn, those below CONTINUE pushed down by its line (`src/ui/menu.rs`, unit test `the_title_menu_shows_the_save_and_the_record`).
753. Iron arms come with the waves: with the raids on an iron mine is refused till 4 days before the first wave, the first day of its autumn (day 16; "OPENS BEFORE THE FIRST WAVE"), a weaponsmith till the wave's day (20), a ballista till the third wave's (32) - each told with its days left, and after its day what else it needs; no mail is wanted or made to order before day 32; with the raids off nothing waits (`iron_arms_open_with_the_waves`).
754. Iron step by step: a smelter is refused with an iron mine only marked ("FINISH THE IRON MINE BEFORE A SMELTER") and a smithy with a smelter only marked, each open once that is built (`a_smelter_waits_for_a_finished_iron_mine_and_a_smithy_for_a_finished_smelter`).
755. The villagers' iron waits for the waves too: by summer's 7th day a fletcher and a woodwright are marked, the iron mine on the first day of autumn, no weaponsmith before the first wave's day (`the_villagers_iron_waits_for_the_waves`).
756. A company waiting for its kit holds no other back: with no sword in the town, the swordsmen hired first in a garrison wait and the five bowmen hired after them are raised (`bowmen_are_raised_while_the_swordsmen_wait_for_swords`).
757. A paving yard sets the road stone on its panel: the town plan has no roads slider; with no yard the road stone is none; a yard's slider starts at 10, its far end gives 100 and its near end none, and the town's road stone is the yard's (`src/ui.rs`, unit test `a_paving_yard_sets_the_road_stone_on_its_panel`).
758. Only a town planner builds of itself (the owner, 2026-11-27): no build area round the hall, nor its AUTO BUILD box and sliders on the town plan - they are on a town planner's panel, unticked there its ring holds no more (`src/ui.rs`, unit test `only_a_town_planner_builds_of_itself`); the town plan's group icons and a planner's zones named in tips (`the_town_plan_names_its_icons_in_tips`).
759. The first wave later (the new game's FIRST WAVE, 2026-11-28): with +6 and +12 days, each of 119 waves comes that many days later and brings the same as on DEFAULT on its day (the growth by the years moved with it), the iron mine opens that many days later, the first wave comes in winter on +6 and on the first day of the second year on +12 (`a_later_first_wave_moves_all_the_dead_do`).
760. Windows open by what opened them: the town screen, statistics and the war panel in a row from beside the left-hand buttons, none over another; a garrison's panel against its card's left side with an X of its own (since 2026-11-29); a picked company's order menu left of that, or alone at the right; none over the left-hand buttons or the minimap (`windows_open_by_what_opened_them`).
761. A picked company's figures say their words in tips: its soldiers of its size (`0 OF 5 SOLDIERS - HIRING`) and the ground it engages over (`a_companys_figures_say_their_words_in_tips`).
762. A planting day ends with the last spot planted: a hut on its planting day with one felled spot left plants it, `planting` is cleared and its foresters fell again that day (`foresters_fell_again_once_the_planting_is_done`).
763. Hunters with no game within reach do not stand at the door: a lodge on open land with no trees says `Why::NoneNear("GAME")`, and over a day its hunters wait at its door in under a quarter of the working-hour looks (`hunters_with_no_game_in_reach_do_not_stand_at_the_door`).
764. Nobody fells where no tree stands: in `farms_sow_at_once`'s forest farm, farm hands in `Chop` at their target with no tree or trunk there count under a tenth of a day in eight days (151,621 ticks before 2026-11-28).
765. Smiths with no iron for the batch do not flicker at the door: a weaponsmith with swords and shields wanted and no iron in the town says `Why::Short(Iron)`, and its smiths set out for work under 30 times in three quarters of a day (`smiths_with_no_iron_for_the_batch_do_not_flicker_at_the_door`).
766. Villagers found a farm on open land first: on a map with woods west of the hall and the same soil open east of it, the farm `found_farm` marks stands in the open, on eight seeds (`villagers_found_farms_on_open_land_first`; with `FARM_FOREST_SHY` at 0 the second seed's stands in the woods).
767. A town of town houses reaches no further than one of houses: five homes 100 to 156 px from the hall give the same `Game::town_reach`, 150 to 210 px, whether four of them are houses or town houses (`a_town_of_town_houses_reaches_no_further`; before, the town houses' way out was summed and only the houses divided by). With a planner whose build area is 200 px wide, the reach is 100: half way out at most.
768. A farm in thick forest has a full field in its second spring: woods all round the barn, eight settlers, and after a year and eight days at least nine tenths of `FIELD_CAP` is sown (3,400 to 4,100 px of 7,200 before), with `FARM_CLEARERS` hands more than its jobs at some time (`a_forest_farm_has_a_full_field_in_its_second_spring`).
769. Foresters fell on a forest farm's land first: with a hut beside such a farm, within four days a forester is on its way to or at a tree on the farm's land, and the hut has no spot there to plant again (`foresters_fell_on_a_forest_farms_land_first`).
770. In winter the fishers fish through the ice: a fishery's two fishers catch something in half a winter's day, under half what they catch in summer (`fishers_fish_through_the_ice_in_winter`; nothing in winter before 2026-11-28).
771. Every sound has its credentials beside it (`tests/credentials.rs`, since 2026-11-28): each `NAME.ogg` under `assets/audio/` says in its own comments that a machine made it and which (`DIGITAL_SOURCE_TYPE`, `SOURCE`), and has a `NAME.c2pa` holding Stability's Content Credentials; no `.c2pa` is without its sound (`every_sound_has_its_credentials_beside_it`). That each is right for its Ogg, hash and signatures, is `python3 tools/stability.py check` (it needs `c2patool`), run when sound is made.
772. A henhouse's hens, fed, lay 8 eggs in a winter's day and eat 3 of the feed; unfed they lay nothing (`hens_lay_when_fed_winter_too`, since 2026-11-28).
773. Instant build (`tests/debug_tools.rs`, since 2026-11-29): switched off, a house the player marks is a site; switched on, a house, a wall's every section, a gatehouse cut into it and a moat along it stand at once, for no wood and no stone, the site from before left to its builders; what the villagers mark is still a site; a logistics center's upgrade ordered is done; the game is marked.
774. An arrow supply placed with instant build holds 30 sheaves of iron-headed arrows and 240 bolts, all in the count; without the switch it comes empty.
775. The bolts in an arrow supply are carried on: a ballista placed beside it has bolts within a day, brought by the villagers.
776. Instant garrison: switched off, a company waits for villagers; switched on, twenty swordsmen and ten bowmen stand in their garrison at once with nobody taken from the town - in iron, drilled, their kit in hand, the bowmen with a sword and a full quiver of iron-headed arrows, ids of their own; all thirty are out with their companies 600 ticks on; a company filled again and a tower's crew set are there at once, the crew no more than the tower holds; let go, they live in the town.
777. A wave spawned by hand: not before the ways in are mapped, not of none, not over 20,000; ten skeletons, four armoured, a giant, three hounds, two crows, a bloated one and a necromancer rise by the west edge, so many of each, arrayed but for the hounds and crows, the raids' own count and last size untouched, the raids still off; from the east, the south and the north they rise by that edge; 400 ticks on they are nearer the hall.
778. The default waves are told as they would come: the first as the raids' own first, each later wave no smaller, a late one not skeletons alone, and none held to the size of the last raid.
779. The debug tools' window (`tests/menus.rs`): shut, a press goes through; the sound list is pressed under the window's tabs; COMMANDS' switches set and unset the game's and mark it; a figure of the player's own wave is typed, Backspace taking a digit away, the keys the window's while it is and the game's again after Enter; a press elsewhere on the window leaves the figure; the wave spawns from the side picked, and a default wave as it would come; the list's pages go round; every tab fits a 320 x 180 screen, and the X closes it.
780. The load list offers the peaceful town when it is there: three rows without its file, four with it, loaded from its own slot; CONTINUE loads the player's own save though the peaceful town is newer, and with the peaceful town alone there is something to LOAD and nothing to CONTINUE.
781. A tower's ten bowmen loose a stream: with twelve of the dead in reach each looks at one of their own, never two arrows leave in a tick, each has loosed twice in 100 ticks; with three of the dead left, all three are shot at (`a_towers_bowmen_loose_in_a_stream_each_at_their_own`, `tests/debug_tools.rs`).
782. A wave meets a sealed wall along its whole face, at once (`tests/tide.rs`, since 2026-11-29; the `assault` scenario's town, a hall inside a square of stone wall 640 px a side): of 300 skeletons risen in the east, one at 32 or more of the east face's forty 16 px stretches at a time (6 before), nine in ten at the wall within 250 ticks of the first (483 before), 290 over it where they came and in the town 1,500 ticks on.
783. A gatehouse is one more stretch of the wall: of 600 against the same wall with a gatehouse, the face is taken as without one, no more than a quarter of those at the wall are before the gatehouse, and nine in ten are at the wall within 300 ticks of the first.
784. A wall before part of the town is stormed by those it faces: 320 px of wall before two rows of houses 960 px long - of 300, at least 75 go over the wall and at least 75 pass it by, and hardly one does neither.
785. A breach draws those near it: a section knocked out as the wave arrives - at least 25 go through the gap, at least 150 still over the wall, the face taken all the same.
786. Giants come up behind the wave, each to its own stretch: with four giants the face is taken, every giant comes to the wall after half the skeletons and no more than 1,500 ticks behind them (the skeletons go in first, since later on 2026-11-29; till then no later than 300 ticks after them), and they come to it more than 80 px apart.
787. The dead are drawn a little toward the soldiers: forty swordsmen up on one stretch of the sealed wall - of 300, between a tenth and a half more at the wall before that stretch than before the one as far the other side of the middle, the face taken all the same.
788. A soldier in sight goes before a villager: one of the dead with a villager 12 px off and swordsmen 30 px and more away goes for a soldier.
789. A tower before the town is gone for: with a tower 260 px east of the hall and 120 px aside of the straight way in, a raid of 40 from the east sets it alight before any of it is within 100 px of the hall.
790. The ten bowmen of a company posted by a tower with no crew and told to hold, up on it: each looks at one of the dead of their own, never two arrows leave in a tick, each has loosed twice in 100 ticks (`a_posted_companys_bowmen_on_a_tower_loose_in_a_stream_each_at_their_own`).
791. No quarry in the starting opening: on nine maps (three layouts, seeds 1-3, 4096 px) the nearest stone node is more than 320 px from the start (`START_OPENING`) and within the villagers' 900 px reach (`tests/land.rs`, `no_quarry_in_the_starting_opening`).
792. A node cracks the ground: a blank land drawn twice is the same; with a node at its middle more than 60 pixels differ, the same from one frame to the next; under a building's floor nothing of them shows (`a_node_cracks_the_ground`).
793. Villagers found a farm on green land: with dry grass west of the hall and lush grass east of it, six tenths or more of the ground directly round the barn `found_farm` marks is lush, on eight seeds; on land all dry grass no farm is founded so, and the last resort (no green asked) founds one (`villagers_found_farms_on_green_land`; by the field's worth alone, all dry grass passed).
794. Points by square are those a whole pass finds (`sim/squares.rs`, since 2026-11-29): of 3,000 points each is in its own square, in the order given; those within 8 px of a place by the squares round it are those a look over all of them finds; and whether any is within 24 px.
795. What the dead find by square is what a whole look finds (`sim/dead.rs`): over a town with a wall, houses, villagers and soldiers, the building at 4,000 pixels by square is the one a look over every building finds; whether any of 300 dead is within 8 to 190 px of 2,000 places; and whom one of the dead goes for from 4,000 places, with a skeleton's sight and a hound's - soldiers, villagers and no one each found.
796. The sound device plays or stays silent (`src/audio.rs`, since 2026-11-29, when what is heard was parted from what plays it): with the master volume at 0, an effect plays and is noted with its length, the beds fade up, a tune begins and the sound list's button toggles - where there is a sound device; where there is none (the headless runs, a machine that only tests) nothing plays and nothing stops (`a_device_plays_or_stays_silent`). Run as a Windows program on a machine with sound, it is the first; under WSL the second.
797. A menu's button acts on letting go, and a held press stays on its page: down and up on one page is one click at the letting go; down on one page and held into the next, nothing is held there and letting go clicks nothing; pressed anew there, it is that page's (`a_menu_button_acts_on_letting_go_and_a_held_press_stays_on_its_page`, `tests/menus.rs`).
798. Beside a tower on a wall soldiers stay up (`tests/sim.rs`, since 2026-11-29): a company posted with its middle file on the box of logs at the tower's side - one file inside the tower, one on the box, one beyond - goes up by the stair once, and after 3,000 ticks every one of it stands at their place on the walkway (`beside_a_tower_soldiers_stay_up_on_the_wall`). Without the wall at its middle holding them up (`fall_off`), those on the box fall off at each step and climb the stair again without end.
799. A garrison's card and its panel close one at a time, each by its own X, in either order: one closed, the other stays and the garrison is still open; the second closed, it is let go; opened anew, both are back (`a_garrisons_card_and_panel_close_one_at_a_time`, in `src/ui.rs`).
800. Ramparts are a way up where the wall has none (`tests/sim.rs`, since 2026-11-29): off a wall, on a stair it has and at its end they are refused, each with its reason; set between two stairs they are a site of their own, their steps on the wall's inside at the click; with the wall's own stairs struck off a company cannot be sent up till they are built, then goes up by them and over the face nowhere else; pulled down, their stair is the wall's no more and the ground is open; the wall's section under them pulled down takes them along.
801. Villagers build the ramparts: marked out on a wall with wood in the stores, they stand within four days, 10 wood used.
802. A skull marks where someone was lost, for a day, but none where one died of old age; clicked, it is taken away, both losses still listed (`src/ui.rs`, unit test `a_loss_skull_is_clicked_away_and_old_age_has_none`, since 2026-11-29).
803. Villagers found a spinner once a sheep farm stands, wool beyond what the coats keep waits in store and people will have nothing warm by spring - with only the wool the coats keep, none (`villagers_found_a_spinner_for_the_wool`).
804. A raid marches bunched and opens like a drop before the town (`tests/raid_march.rs`, since 2026-11-29: a hall inside a square of stone wall 640 px a side on a map 4,096 px across, the wave risen at the east edge 1,700 px from the wall): 300 dead are between 60 and 160 px broad and no more than 160 deep while their middle is 1,300 to 800 px out; while they open, those nearest the town stand at least 1.4 times as broad as those furthest; and at the horn they are 400 px broad and more, three times what they marched, and still 30 px deep (`a_raid_marches_bunched_and_opens_like_a_drop_before_the_town`).
805. A small raid is a bunch, not a long line: 99 dead before the same wall march no more than 100 px broad, and at the horn stand 120 to 200 px broad and 30 px deep or more - one rank 672 px long, till then (`a_small_raid_is_a_bunch_not_a_long_line`).
806. A raid is no broader than the ground before the wall: with rock north and south of a strip 400 px broad before the east wall, a thousand dead are given a front of no more than 520 px, stand no more than 430 px broad and 100 px deep or more at the horn, and come to the wall (`a_raid_is_no_broader_than_the_ground_before_the_wall`).
807. A front is deep before it is broad (`Muster::fronted`): 99 before a wall 1,552 px long are 20 abreast in five ranks, under 200 px broad, in groups; a thousand fill it; a thousand where the ground is 400 px broad stand no broader, 20 ranks and more deep; thirty are 11 abreast in three ranks; a hundred before a town of one house still 20 abreast (`a_front_is_deep_before_it_is_broad`).
808. The dead wade a river but not a lake (`tests/pathing.rs`, since 2026-11-29): with no bridge over a river 24 px across, a raid of every kind from beyond it comes to the town, none stuck and none on ground the dead do not cross; the river's cell is the dead's to wade (`Nav::river_at`) and shut to the living and to those who wade a stream; a lake 320 px across is no river anywhere - not one of its cells, its rim and its ends neither (`the_dead_wade_a_river_but_not_a_lake`). `soldiers_and_the_dead_cross_every_ground` holds the dead to the same rule: in a river is not on shut ground, nor standing on hard ground.
809. A raid keeps to its slowest (`tests/raid_march.rs`): of 300 skeletons and four giants 1,700 px from the wall, every giant - four ranks behind the column's head on the march - is no more than 150 px short of the halt's line as the first of the raid halts, and the horn blows within 700 ticks of that (`a_raid_keeps_to_its_slowest`).
810. A gatehouse is of stone (`tests/sim.rs`): 30 stone and no wood, and within its footprint more than 150 px of the wall's masonry and flagstones round a passage of more than 60, no stake, plank or post (`a_gatehouse_is_of_stone`).
811. The skeletons go in first (`tests/raid_march.rs`, since 2026-11-29): of 300 skeletons, 60 armoured and four giants, the skeletons stand nearest the wall as the horn blows, the armoured 8 px and more behind them and the giants behind those; and 240 and more of the skeletons have come to the wall before the first of the armoured or the giants does (`the_skeletons_go_in_first`).
812. A moat is waded and the wall beyond it stormed (`tests/tide.rs`, since 2026-11-29): with a moat dug along every side of the sealed wall (more than 600 of the east side's 640 px), of 300 skeletons and four giants 290 and more wade it, 30 and more in it at once, every giant too, and 290 and more of the skeletons go over the wall beyond it (`a_moat_is_waded_and_the_wall_beyond_it_stormed`). Before the bank was let be, 43 waded it in 9,000 ticks.

Not in the suite (ignored): `tests/town_food.rs` (`SEED=1 DAYS=64 cargo test --release --test town_food -- --ignored --nocapture`, about 8 minutes; since 2026-11-28): a whole town the villagers build on a generated map - what each kind of building made against the hands it had (meals per worker-day by year, per building a year, a pig farm's feed), a line on the town every four days (`CUT=10` starts with ten settlers fewer), and villagers found standing still while meant to walk, on one spot at a door through a working hour, or put to wait for want of a way; `FARMS=1` adds a line for each farm every other noon. Not in the suite (ignored): `tests/food_balance.rs` (`SAMPLES=3 cargo test --release --test food_balance -- --ignored --nocapture`, about 30 minutes): each food building alone in a town on generated maps, fully staffed, the workers housed round the hall, two years with the second measured - food a year, per worker a day, a pig farm's feed, how far from the hall it stood (2026-11-27); Not in the suite (ignored): `tests/audit.rs`, a whole unattended game checked as it runs for what should never be (`SEED=3 DAYS=45 RAIDS=1 LAYOUT=valley cargo test --release --test audit -- --ignored --nocapture`; see [audit-2026-11-24.md](audit-2026-11-24.md); since 2026-11-26 `WALLS=30` walls the town that day, with towers, and prints how the dead get in and what they do inside; `SMITH=8` marks a weaponsmith that morning and prints when it stands and makes its first wooden arms, then plays on as the player would - the nearest coal and iron mines with a town planner by each, a planner more for every 150 people (PLAYER lines); every run prints each raid's makeup (WAVE) and every 10 days the iron's way to arms (IRON) - see the file's head), and `tests/audit_proofs.rs`, the proofs of the audit's bugs - in the suite since each was fixed. Also `tests/dead_stuck.rs`'s `look_for_the_stuck`, a raid followed and each of the dead found standing still printed (`SEED=1 DAYS=3 LAYOUT=valley`, LAYOUT valley, passes or open; on 2026-11-27 seeds 1 to 8 of each found none stuck), and `tests/pathing.rs`'s `marches_on_more_maps` (`SEEDS=1,2,3`).

## Measured performance

Development machine (24 threads), `--scenario bench` on the 16,384 px map, paced at speed ×8,
daytime (2,400 ticks), 2026-11-19 (`dokumentation/performance-plan.md`). The bench runs as the
window does: no tick waits for the fields, and with the screen on the town's middle at 1:1 the
villagers off it are stepped every 8th tick. `AF_HOUSES=n` sets the town's size (2,000 houses,
about 10,000 people, by default); `AF_LOD=0` steps everyone every tick.

| Villagers | Tick, mean (median) | With `AF_LOD=0` | Before the plan |
|---|---|---|---|
| 10,400 | 1.8 ms (1.4) | 3.2 ms (2.8) | 6.8 ms (5.7) |
| 30,900 | 4.1 ms (3.6) | 8.4 ms (8.1) | 21.0 ms (19.0) |

**Stutters** (2026-11-26, this VM: 4 threads; `bench` now prints the ticks over 16.6 and 33 ms):
one day of the 10,000 town (`AF_WORK=1 --ticks 7200`) had 59 ticks over a 60 fps frame and 15
over 33 ms (worst 150 ms) - the farms' morning calendars (50-80 ms a round for four rounds), the
worn-chunk cost refresh every 120 ticks (10-17 ms, its search blocks redone some five times over,
one by one) and the dead's map-wide costs every 1,800 ticks (about 10 ms). Fixed: farm calendars
spread over 16 rounds (`FARM_CALENDAR_SPREAD`), at most `REFRESH_CHUNKS` (512) chunks a refresh
from a rotating start, each search block redone once and on every core, the dead's costs on every
core. After: 24 over 16.6 ms, 2 over 33 ms, worst 80 ms; mean 1.5 ms (1.6 before). The 80-day
`winter` town (to about 450 people) ran 0.4-0.75 ms a tick throughout.

| | |
|---|---|
| Needed at ×8 and 60 fps | 2.7 ticks per frame, after drawing it (9-12 ms at 480×270) |
| Map generation | about 35-40 s |
| Map-wide flow field | about 2.2 s, on the fields' own threads, every 1,800 ticks |
