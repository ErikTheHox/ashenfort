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
| Python 3 (and Pillow) | `token-usage.py` before every commit and the art and sound tools; Pillow only for `tools/halve.py` and `tools/font_atlas.py` | `sudo NEEDRESTART_MODE=a apt-get install -y python3 python3-pil` |
| git and the GitHub CLI | branches, PRs, merges | `sudo NEEDRESTART_MODE=a apt-get install -y git gh`, then `gh auth login` |
| ffmpeg | making sounds (`tools/stability.py`), looking at them; art made after a picture (`tools/pixellab.py`); the trailer | `sudo NEEDRESTART_MODE=a apt-get install -y ffmpeg` |
| c2patool | making sounds: it writes each sound's Content Credentials beside it (`.c2pa`), and `python3 tools/stability.py check` reads them | `cargo install --locked c2patool` (some minutes) |
| cargo-nextest | running the tests across every core (`cargo nextest run --release`; since 2026-12-07) | `cargo install --locked cargo-nextest` (about two minutes) |
| Xvfb, xdotool, ImageMagick | running the real window on a machine with no display (`--selftest`, menus clicked through) | `sudo NEEDRESTART_MODE=a apt-get install -y xvfb xdotool imagemagick` |

All at once:

```
sudo NEEDRESTART_MODE=a apt-get install -y build-essential pkg-config libasound2-dev python3 python3-pil git gh ffmpeg xvfb xdotool imagemagick
```

- **Keys** (only for making art and sound): `PIXELLAB_SECRET` and `STABILITY_API_KEY`, each an
  `export` line in `~/.bashrc`, added by the owner. Never print them. An agent's shell may have
  been started before a key was added: load it with
  `eval "$(grep '^export STABILITY_API_KEY=' ~/.bashrc)"`.
- **The Windows builds** are cross-built from Linux or WSL with `cargo-xwin`
  (`cargo install --locked cargo-xwin`, once; it fetches Microsoft's libraries by itself the
  first time it builds). They need none of the Linux packages above, and nothing from Visual
  Studio.
- Check a machine: `cargo build --release && cargo nextest run --release` should pass.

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
  `F:\dev\ashenfort\dist\ashenfort-0.4.0-windows-x64.exe`.
- The two Windows builds are made on any Linux or WSL, whatever its processor (`cargo xwin
  build --release --locked --target x86_64-pc-windows-msvc`, or `aarch64-pc-windows-msvc`). The
  Linux build is made for the machine's own processor only: the other needs that processor's
  linker and ALSA.
- If cargo's build folder would be on a Windows drive seen from WSL, the script builds in
  `~/.cache/ashenfort/target` instead (*Build output location*, below).
- **`web`: the browser demo** (since 2026-11-28; `rustup target add wasm32-unknown-unknown`
  once): `tools/build.sh web` writes `dist/web/` - `ashenfort.wasm` (5.4 MB, 1.8 MB gzipped),
  the page that starts it (`web/index.html`, `web/ashenfort.js`), miniquad's loader
  (`gl.js`, from `vendor/miniquad`) and, since 2026-11-29, the sound as files of its own
  (`audio/sfx/`, `audio/music/`: 37 MB, each Ogg with its `.c2pa`), which the page fetches
  one after another once the game runs; and since 2026-12-05 the painted world's pictures
  (`painted/`, 16 MB), fetched only once it is switched on (`?painted` starts with it on). One thread, the small map, one save kept by the browser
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
   `ashenfort-0.4.0-windows-x64.exe`, `-windows-arm64.exe`, `-linux-x64`, `-linux-arm64` and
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
6. **The release notes** (since 2026-11-30, the owner's): a game update notice, written by hand,
   not GitHub's list of pull requests. Right after pushing the tag, make the release with them -
   `gh release create v0.3.0 --verify-tag --title v0.3.0 --notes-file NOTES.md` (the workflow then
   only attaches the builds; it writes GitHub's list only when no release is there yet) - or put
   them on one already made with `gh release edit v0.3.0 --notes-file NOTES.md`. How to write
   them is in `CLAUDE.md` (*Build, run, test*).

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
own angles, some sixty houses in rows turned along them, an alehouse by a lake with its fishing
dock, the hall with its market, a mill, a smithy, bakeries, a brewery, a weaver, stores, sheep
and pigs in their pens, fire pits, watchtowers, a wood all round, and 180 villagers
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
at most `TITLE_FRAME` (960 x 540) of it: at 4 screen pixels to a world pixel (`NEAREST`), more on a
screen wider than 3840, so no screen shows the wood past the town's edge. It is heard as a town is, its fire crackling, with the inn's tunes. Not a game:
nothing grows, no one comes, the dead never do. NEW GAME opens the new game page (since 2026-11-23): three rows (the dead's difficulty the third
till 2026-11-25, the first wave's day since 2026-11-28) of three, the one picked rimmed in gold, with a few lines on what is picked -

| Row | Picks | Opens on |
|---|---|---|
| MAP | VALLEY, PASSES, OPEN LAND (*Map layouts* in [gameplay.md](gameplay.md)) | VALLEY |
| SIZE | SMALL 3072, NORMAL 4096, LARGE 8192 px a side (4096, 8192 and 16384 till 2026-12-01) | NORMAL |
| FIRST WAVE | DEFAULT (mid-autumn of Y1), +6 DAYS (Y1 winter 3), +12 DAYS (Y2 spring 1): all the dead do comes that many days later (*The dead* in [military.md](military.md)) | DEFAULT |
| MAP NO. | A field, not planks (since 2026-12-05): digits typed on the page go into it (nine at most, `Backspace` takes one off). With a number the game is on that map: the same number, MAP and SIZE make the same map, so a map can be played again or a friend's played. Left empty, a new map | empty |

- and START and BACK (`Esc` is BACK). START makes the world behind a loading screen (under 1 s
for the small and normal maps, about 4 s for the large; the bar moves with the work and names the stage in hand), on
a new map every time unless MAP NO. has a number, the town hall standing (since 2026-12-04, the owner's: in hand to mark out
before) and no window over it (the owner, 2026-12-04; a start message till then). The page keeps its picks while the window is open; the game over page's
NEW GAME opens it too, and keeps the number typed. The game menu (`Esc` in a game) shows the map under its
last button (`VALLEY, NORMAL, MAP NO. 40417`), to be typed in again. CONTINUE loads the
newer of the save and the autosave - its day and people under the button (since 2026-11-27) -
LOAD lists both with their day and people - and under them the **peaceful town**, while its file lies in the save folder (below) - QUIT closes it. Under QUIT the title menu shows the
longest a town has held on this machine (LONGEST HELD, from `scores.txt`), once one has fallen.

**Without a mouse** (since 2026-12-16; PlayDrop's testers of the web demo, 2026-12-10: the title
could not be left without one). The title menu opens with its first live button lit - CONTINUE
with a game to go on with, else NEW GAME - `Tab` or `Down` go on to the next live button (round
from the end), `Shift+Tab` or `Up` back, `Enter` or `Space` press it. The new game page opens on
START: `Up`, `Down` and `Tab` go over the rows (MAP, SIZE, FIRST WAVE; the focused one's name in
gold, a gold line round its planks), START and BACK; `Left` and `Right` pick in a row (only what
can be picked) or go between START and BACK; `Enter` or `Space` presses START or BACK. The mouse
moved over a button takes the focus there (`menu::step_focus`, `SetupPage::keyed`, read in
`app.rs`'s `menu_keys`). Each page opens on its own first focus again. The other pages (load,
settings, key bindings, the game menu) still want the mouse.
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

Options: `--seed N` picks the map (without it, a new map every game; its number
shows in the list of longest-held towns and the game menu, and the new game page's MAP NO. takes it; the headless scenarios use map 1), `--size PIXELS` the map edge (default 16384;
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
| Numpad `+` `-`, or `Page Up` `Page Down` | Zoom a step in or out about the middle of the view (since 2026-11-30, the owner: "can we bind + - buttons on the nunmpad for zooming in and out"; Page Up and Down for a keyboard with no numpad, and any layout - the main row's + is `MINUS` on a Swedish one) |
| Mouse wheel | Zoom - nothing else, but over a pinned card too tall for the screen, which it scrolls (since 2026-11-23). In a browser a burst of wheel events - a notch, a trackpad's flick and its momentum - is one step, wheeling on another every 0.3 s, a pause of 0.2 s or a turn the other way a new one (since 2026-11-30, the owner: "The scroll in the web version of the game is to sensetive"; a step a frame took the whole zoom at one flick: `WheelBurst`, `WHEEL_QUIET`, `WHEEL_REPEAT`). Seven steps, in screen pixels to a world pixel: 8x, 4x, 2x, 1x, 0.5x, 0.25x, 0.125x (since 2026-12-06, the owner: "lets make the game pixel perfect ... from 1x that should be the golden standard"); a game opens at 1x, a world pixel to a screen pixel, on any screen. Zoomed out, each step shows twice the world across with as many pixels as the screen has (the menus keep their size); STATS (`F8`) shows the step |
| `Ctrl`+`F`, or a click on a SEARCH field | Types in the search field of the pinned barn's or yard's list, else of the open statistics: only the goods whose name holds the letters are listed. `Enter` leaves it, `Escape` clears it (since 2026-12-06). In a browser `Ctrl`+`F` may be the browser's own: click the field. |
| `Tab` in a figure being typed (a target, an order) | Sets it, as Enter does, and types the field below; `Shift`+`Tab` the one above, round from the last to the first (since 2026-12-06) |
| `Tab`, or click the house at the top of the left-hand buttons | The town screen: who does what, and the outlook (opened by a click on the house, not by pointing at it, since 2026-11-30). Its "WAR" line opens the war panel |
| Click the town hall | The town plan, and nothing else (since 2026-11-29; its card, with its goods, and the town screen before); again, closed |
| Click a building under construction | Its SITE card: how far it is built, its builders, what it still needs (since 2026-12-06, the owner's: a paving yard's or a town planner's site opened on its ROADS or PLAN panel, a town hall's on the town plan); a planner's or a paving yard's panel a tab away, to be set before it is built |
| Click a garrison | One window on its ARMY tab, its STORE tab the store's card (since 2026-11-30, the owner's: "no building should ever launch 2 windows"; the two side by side with an X each before, and at the top left before 2026-11-28); a tower or ballista the same with CREW, a town planner PLAN, a paving yard ROADS, then the card's tab; `-` `+` set a new company's size five at a time (Shift ten, Ctrl twenty-five, both all the way; at the town hall one at a time, Ctrl five, Shift ten, since 2026-12-07), `HIRE` raises it; its companies (a click picks one out; the eye at the end of a company's row picks it out and takes the view to it, all the way in - since 2026-11-25); its rally point |
| Click a company's soldiers, or its flag | Picks it out: its soldiers marked, its order menu at the bottom right just above the minimap (since 2026-11-30; under the wave timer left of any card open from 2026-11-28, and so still at 1280 x 720; at the bottom left before) - `HOLD`, `GUARD`, `ATTACK`, `JOIN` (then click another company), `DISBAND` (its soldiers go home and are villagers again); it is moved with the right button (below); `Esc` lets it go |
| Left drag on the map, Shift + drag or click, Ctrl + click | A box: picks every company with a soldier in it (Shift adds to those picked, Ctrl + click drops one; since 2026-11-26). With several picked the order menu's orders go to all |
| Click a barn or storage yard | Its goods: tick those it takes, and set how much of each it is to hold (- and +, or click the figure and type). `Esc` closes it |
| Click a villager with a cart | Where it came from and where it is going, both marked; `Esc` lets it go |
| Click a house or a workplace | A thin white line to each grown-up who lives or works there; a second click or `Esc` clears it |
| Click a villager (not on a building: that click is the building's, at every zoom, since 2026-12-03) | Thin white lines to their home and their workplace; `Esc` clears them |
| A building picked from the build menu's list | In hand, and the list closes at once (since 2026-11-20); a build key still opens its tab |
| Build menu colours | Grey stone: locked, something must be built first (the tooltip says what). Wood with an orange name: the stores lack its wood or stone for now (since 2026-11-21) |
| Point at a building in the build menu, or place one | Every one of its kind on the map marked in green, sites too (since 2026-11-20; while placing since 2026-11-21) |
| The food in the top bar | The food in store, and in brackets the days it lasts at winter's rate (`739 (14D)`; `OK` if more is made than eaten; since 2026-11-21) |
| Point at the food in the top bar | Each food in store and yesterday's change; then how many days it lasts against the days till spring - red if it runs out before - and what is held, eaten a day and made a day in winter (`Game::food_outlook`, since 2026-11-21) |
| The left-hand buttons (since 2026-11-20) | Top to bottom: the house (since 2026-11-29: the town screen, opened and closed by a click - shown while pointed at too till 2026-11-30; 2026-11-21 to 29 the hall's card and the town plan), statistics - every good in store, made yesterday and over the past year; too tall for the room under them, they scroll as a pinned card, by the wheel or their bar (since 2026-11-29) -, the war panel, help; lit gold while open. The town screen and the town plan open beside them, not over them |
| The minimap, in the bottom-right corner | The whole map (90 UI pixels square as the game comes - 94 from 2026-11-20, 30% larger, to 2026-12-02; drag its top left corner to make it smaller or larger, 48 to 160 and no more than a third of the screen's height, kept in `settings.txt` as `minimap size`, since 2026-12-02, the owner's; the build tabs centre left of it - where they do not fit there, on a screen narrower than 1920 x 1080 or with the minimap made larger, they take the whole width and the minimap stands above their right end, and narrower than about 1500 pixels (377 UI pixels) they show their pictures and keys only, each name in a tip, since 2026-12-02; from 2026-11-23 they wrapped in rows between the left-hand buttons and the minimap), drawn again every 40 ticks: water, forest, fields, worn roads, rock, grass; over them the buildings in a roof red, never full (since 2026-11-21: each pixel of the minimap under a building tinted by how much of it is built over, looked at every 4 world pixels - a lone house a faint dot, the town's streets a pattern; `MINIMAP_ROOF`, `MINIMAP_BUILT`); the town hall as a small gold ring (a house over the town's middle before 2026-11-21), the screen's view as a pale box; click it to look there |
| The gear, top right | The game menu (as `Esc`) |
| A notice under the top bar | When the dead set out ("THE DEAD HAVE COME - FROM THE NORTH-EAST") and when a loaded save of another version had something left out: in the middle of the screen, as wide as a top-bar plaque and three times as tall. The save's is kept till dismissed; the dead's closes by itself after 10 s, a bar 2 px high along its foot running down meanwhile (since 2026-11-26, the owner's; real time, paused or not; `DEAD_NOTE_SECS`). Its `X` - a small wood button halfway down its right side, clear of the frame's corners (since 2026-11-21; a bare cross over the top right corner before) - dismisses it; a click elsewhere on it takes the camera there. At most four show |
| The arrows at the end of the goods in the top bar | Every arrow the town has - in the stores, towers, arrow supplies, garrisons and camps, and the bowmen's quivers - and in brackets how many full quivers (60) that is for each bowman (`800 (1Q)`); red under one quiver a bowman, amber under two (since 2026-11-23, the owner's: how close to death the town is). Never cut from a narrow bar |
| Point at the arrows in the top bar | The goods table, as for any other good (since 2026-11-23, the owner's: a glance, no lines to read): bolts, iron arrows and wooden arrows (bolts first and wooden arrows last since 2026-11-29, the owner's), each with what is in store, yesterday's change, and made and used a day. Click: where they are made |
| Click the available workers in the top bar | The work order's panel, or closes it (since 2026-11-21; its own panel since 2026-11-23). Pointing at them shows nothing since 2026-11-29 |
| Click the people or the soldiers in the top bar | Their card under the figure, in pictures, the words in tips (since 2026-11-29; a tip on hover before); the people's last line takes the view to where the latest loss was. Again, a click elsewhere, or `Esc` closes it. A small arrow under a figure pointed at (bright while what it opens is open): it opens something |
| Click a good or a group in the top bar | Where it is made, under the figure in its table's place (since 2026-11-29): the buildings that made it this year, each by its picture and name; a row clicked shows that building. The figure clicked again, `Esc` or the X closes it, and pointing at it shows the table again |
| Click a product on a workshop's pinned card | Switches it off there, or on again |
| Click the star on a workplace's pinned card | Puts it first: filled before every trade, always full; again: back in the work order (since 2026-11-21) |
| A pinned card taller than the room under it | Shows as much as fits, in its frame, with a scrollbar in its right margin (since 2026-11-23; in the window as it opens, 1280 x 720, a store's card does not fit): the wheel over it scrolls it, the thumb is dragged, a click above or below the thumb moves a page |
| The pin beside a window's X | Pins it (since 2026-11-24): gold, pressed in. A pinned window closes only by its X - Esc, its button, a click elsewhere leave it open (one showing a company, a villager or a good may still be turned to another); its X unpins it too. A building's card pinned is held: it stays where it is, and the next building clicked opens its card just left of it, both worked by the mouse; its pin pressed again makes it the ordinary card. The town plan shows while the hall is the only building clicked; it has a pin of its own (since 2026-11-24, the owner's: none before, the hall card's counted for it): pinned, it stays open whatever else opens or closes till its X. Pins are not saved |
| With the wall or moat tool | A square round the cursor: press where it starts, drag (or click) to where its first length ends; each click after that ends the next length (drawn on to the cursor); drag the squares on its points, or a length's diamond - which becomes a square; a right click on a length drawn out puts a square there, on a square takes it away (since 2026-12-07, the owner's); its window above the build bar shows its length, its stone, in red why it cannot be built, and how the markers work; its BUILD or `Enter` builds all of it as one wall, FLIP or `F` turns which side of it faces the dead, DROP or `Esc` drops it (a right click off the wall keeps it). The cursor's square is red where no wall can start. While a wall, gatehouse, tower or ballista is in hand, each wall's inside is lined white, with a white bar at each stair foot and gatehouse's inner door; a tower or ballista in hand shows its range. The ends of every wall laid are remembered and shown as small blue squares: the cursor snaps to one within 12 px (filled while it does), to start or end a new length there - even on a wall still going up. With wall stairs in hand (since 2026-12-07): the ghost lies along the inside of the wall under the cursor, where they would go, its foot marked by a white square; `F` turns them to rise the other way; a click marks them out |
| `<` `Z` `X` `C` `V` `B` `N` `M` `,` `.`, then `1` to `9`, `0` | The build menu by the keyboard's bottom row (since 2026-11-24, the owner's; digits 2026-11-23): each key opens its tab, as the tabs stand left to right (`<` - the key left of `Z` on a Swedish or other European keyboard - homes, `Z` harvest, `X` kitchens, `C` resources, `V` industry, `B` storage, `N` town, `M` arms, `,` military, `.` walls (since 2026-12-04, with the traps); its key in the tab's corner. The food is two tabs since 2026-12-02, the owner's: HARVEST what is gathered with nothing brought in - farm, forager, hunter's lodge, fishery, and the hay cutter last since 2026-12-06 (the owner's: "now there is space there") - and KITCHENS what turns something brought into more food - mushroom farm, pig farm (a henhouse too till 2026-12-02), mill, bakery, brewery; till then `Z` was the food and `M` the last, the military, and a `settings.txt` of that key layout gets the game's own keys back), the same key again shuts it; with a list open a digit picks from it, 1 the top and 0 the tenth (its digit at the right of each entry), and the list shuts. No tab holds more than ten (since 2026-12-01, the owner's: the brewery and the thunder mortar were eleventh, shown a 1 that picked the first - the hay cutter went to resources and the training ground to arms; `ui::tests::every_build_tab_has_a_digit_for_each`). House `< 1`, farm `Z 1`, mushroom farm `X 1`, garrison `, 1`. Before the town hall the hall alone is listed: `1`. No building has a key of its own. (A keyboard without the `<` key: rebind the homes in KEY BINDINGS) |
| Build menu (bottom row) | Click a category, then a building |
| Click WORK ORDER on the town screen | Opens the work order's panel; an up or down arrow on a trade's line moves it a place |
| `Delete` or `G` | Remove a building or site (since 2026-11-24; `X` before, now a tab) |
| Middle click, or `Ctrl`+`C` | Copies the building pointed at (since 2026-12-03): one like it in hand, turned the same, to be placed and built as any other; it is set as the first is - a store's barred goods, targets and flows, a workplace's staff limit, priority, switch and products, a planner's sliders, a garrison's rally point (`Building::set_as`). Not its orders, upgrades or a tower's crew. A drag of the middle button still moves the view |
| A wall, gate or tower in hand | Shows the way the dead will walk to the town hall, a dotted red line |
| Click | Mark the site (the tool stays active) |
| Press and drag | Aim the door, release to mark - once the mouse is 40 screen px from where it went down (`DRAG_AIM`); a shorter slip, or the view moving while the button is down, aims nothing (since 2026-11-20). An aimed angle is kept for the next building |
| Placing a house | Near a free plot beside a house or a house site (along its row, or across the street) it snaps into it while turned the row's way (within about 11 degrees); turned away with `Q` or `E` it goes free, turned back it snaps again; anywhere else it goes where the cursor is. Hold `Shift` to place it freely; `J` turns snapping off or on |
| `Q` `E` | Turn the building being placed a step - one of 24 set angles, every 15 degrees - at each press; held past a quarter second, on by itself about twelve steps a second (since 2026-11-20; before: smoothly, then 12 angles); a drag aims to the nearest angle |
| `R` (hold) | The status overlay: the world dimmed, and a sign over every building in trouble - on fire, knocked down, nobody working, full and waiting for carriers, cold, or short of a good (that good's own icon: no food, short of what it works, out of a supply, a site with nothing to build with, horses not fed). Pointing at a sign gives its line; a click on it opens the building's card. Across the top, a strip counts each trouble there is (worst first): pointing at one says what it is, a click takes the view to the next building with it, one after another (since 2026-11-20). Tab, with R held, goes through its layers (since 2026-11-20): TROUBLE (the signs); HAULING (a line for every load waiting from the store to where it is wanted, thicker the more is wanted, red if urgent; fainter lines from loads on their way, carts and horse carts marked; a fill bar over every store); WORK (how many without work in each house; every workplace short of hands green if one of them can walk to it, red if none can). The layers stand at the top right as a row of three signs, the one shown rimmed in gold with its name beside it (since 2026-11-28; `TROUBLE - TAB: HAULING` before, which ran past its plaque). Let go, it is gone |
| `F` (`C` from 2026-11-23 to 2026-11-24, `F` before) | Flip the building being placed front to back, across the line along its front: its door is on the other side, and what was behind it is in front (its parts and yard things mirrored) |
| `T` | The war map on or off (`M` until 2026-11-23; on from the start of a game since 2026-11-26, its button - crossed swords, darkened when off - under the settings' gear): over the world as it is (greyed until 2026-11-23), our soldiers and garrisons blue, the dead red; signs over wall breaches, garrisons short of kit or food, towers low on arrows |
| `'` | The debug view on or off: a blue ring for the reach of the building pointed at or pinned (a farm's land, a dock's fishing water, a market's, a store's, a tower's or ballista's shot, a garrison's turn-out), and a red ring of guard reach round every company on guard - its post when out, its garrison at home; and under the top bar how long the world took to draw (last frame, and on average), the world frame's size, screen pixels to a frame pixel, the zoom, and the fewest screen pixels a world pixel may be (`FINEST`: 1, or 2 when the screen is very wide or the machine too slow, `DRAW_SLOW_MS`) |
| Right click, `Esc` | Close one thing at a time: the tool, the help, a building's card and its marks together (one press since 2026-11-26), the panels, the build list. With nothing left, `Esc` asks for the game menu; a right click never does (with nothing in hand a right click closes as `Esc` since 2026-11-26, except where it sets a garrison's rally point or moves picked companies; with a building in hand it puts it away, a wall drawn out is kept) |
| Right click or right drag, companies picked | Move them there, each kept where it was from the others; dragged, the line is their new front, shared out by their sizes, each soldier's spot shown as a dot while dragging, facing to the line's left. A right click on one of the dead sends them against its army (since 2026-12-02) |
| Ctrl with the right click or drag, companies picked | The same, fighting what they meet on the way (since 2026-12-04) |
| Shift with the right click, companies picked | One more stop on their way, after where they are sent (since 2026-12-04) |
| `Esc` with nothing open | The game menu, the game paused behind it: `RESUME`, `SAVE`, `LOAD`, `SETTINGS`, `KEY BINDINGS`, `QUIT TO THE TITLE`, `QUIT` (both ask first: YES or NO, `Esc` is no). `Esc` closes it (or goes back from a page in it) |
| `Space`, or the `II` button | Pause |
| `1` `2` `3` `4`, or the buttons | The speed: ×1, ×2, ×4, ×8, while no build menu list is open - with one open a digit picks from it (since 2026-11-24; `F` the next speed from 2026-11-23, `1`-`4` before). GAME SPEED: NEXT is in the key list without a key, to bind |
| `5` to `9` | The companies kept in a group picked - picked already, the view to them; with Ctrl or Shift, those picked kept in it (since 2026-12-04; with a build list open a digit picks from it) |
| `F1` | Help |
| `F11` | Fullscreen |
| `F8` | The debug tools on or off (since 2026-11-29, the owner's; the sound list alone from 2026-11-23): one window with four tabs, STATS, AUDIO, COMMANDS and ENEMIES - all but AUDIO under *The debug tools* below. **AUDIO** is the sound list: what is heard, to find the sounds that are wrong. **HEARD**: the sounds locked at the top; then what goes on sounding (the beds heard, the tune); then the sounds started, the newest first - the file's name (`anvil_3`), what it is played as (an effect, the town's life, a bed, music), how loud in decibels, `X3` when the same file played three times on end, and how long ago (`NOW` and in full ink while it still sounds). **ALL**: every sound file, a page at a time (`<`, `>`). Each row has a lock (the sound stays at the top of HEARD however many are heard after) and a play button (the file as it is: full, in the middle, unvaried, at the effects volume; pressed again while it sounds, it stops; a tune has none). The rows hold still while the mouse is over the window; it is dragged by its frame, and what it holds lasts from game to game until the window is closed. |

### The debug tools (F8; since 2026-11-29, the owner's)

For trying defences and waves without playing two years for them. The window is dragged by its
frame, closed by its X or `F8`, and keeps its tab and what was typed from game to game. A press
on it never reaches the game; the wheel over it does not zoom. (`dokumentation/debug-tools/`)

- **STATS** (since 2026-12-06, the owner: "add the zoom level and other imprtant debug stats to
  f8 button"), the tab it opens on: the zoom (screen pixels to a world pixel: `8X` to `0.125X`,
  `1X` real pixels), the world in view (world pixels), the frame (the world as drawn, in its
  pixels) and the screen (its pixels and DPI scale), the frames a second and a frame's
  milliseconds on average, the last frame's ticks and drawing in milliseconds, the painted
  world's (PAINTING, since 2026-12-06: working out what it lays and handing it to the graphics
  card, OFF when the world is not painted), the threads,
  the game's speed, the time, the people, the dead on the map, the buildings standing and the
  sites, and the map's size and seed and where the view is.

**Opened in a game, every tower's ammunition is full at once** (since 2026-11-30, the owner: "if i
press f8 after loading all towers should have full storage of amo"): each built bow tower's
arrows (topped up with iron arrows to its quiver's room, the wooden ones it has kept), each
ballista's bolts, each cannon tower's fire shells, each mage tower's rune stones and each thunder
mortar's shells, whatever they held - made from nothing, counted as made, and the town marked as one the tools were used in (`Game::fill_tower_ammo`).

**COMMANDS** - four switches, each kept with the game (and its save), and a button:

| Switch | On |
|---|---|
| INSTANT BUILD | What *you* place stands at once and costs nothing: buildings, walls, moats, a gatehouse cut into a wall, a mine's or a hauler's upgrade. What the villagers mark themselves they still build. An **arrow supply** placed so is full of iron-headed arrows (30 sheaves, 600 arrows), with 240 bolts set down in it too: it keeps no bolts of its own, so the haulers carry them on to the ballistas and the armory. |
| INSTANT GARRISON | A company you raise in a garrison - or fill again, or a tower's crew you set - stands at once: new people on top of the town's (none is taken from it), in iron (the militia in leather behind a wooden shield), the bowmen with a sword and a full quiver of iron-headed arrows, all with their 16 days of drill. They come out of the garrison's door to where the company meets, as any company does. Those it loses later are replaced the usual way, from the villagers. Let go, they are villagers. |
| THE DEAD COME ON THEIR OWN | The waves on their days, as in any game. Off: none comes but those spawned under ENEMIES. (A game behind its waves' days, switched on, catches up a wave a day.) |
| FOG OF WAR | The dead are seen only near the town's own, and land not explored is black and not built on ([fog-plan.md](fog-plan.md)). Off: the whole map is seen and open to build on. |

Under the switches, **REBUILD ALL** (a button): every building put right at once, for nothing - fires put out and what they charred whole again, what fell or burnt down marked out again where it stood and its ruin cleared, what is damaged mended, and then every site stands: those, the breaches in the walls, the player's and the villagers' own. What was carried to a site is used up. The line under it says how many buildings it put right (`Game::rebuild_all`).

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

Every key above can be rebound but `Esc`, the digits that pick from a build list, and what `Shift`
and `Ctrl` do held or with a click - the key list shows those dim under the others (since
2026-12-04, `Settings::fixed_keys`): `KEY BINDINGS` in the title menu or the game menu
lists them all. Each action has two keys, a main and a second (since 2026-11-20): `W` `A` `S` `D`
move the view, and the arrows too as their second keys; `Delete` and `G` remove a building; the
numpad's `+` and `-` zoom in and out, `Page Up` and `Page Down` too; the rest have a main key only. A `settings.txt` written before 2026-12-02 (no `key layout = 4`) has
its keys left and the game's own come back - its old ones would clash with the tabs' letters, the
speeds' digits and `F`. Click a key and press another - with `Ctrl`, `Shift` or `Alt` held the two together (the last two since 2026-12-04, as Home, End, Insert, Backspace, `[` `]` `\`, the key left of `1` and the numpad's digits; a mouse's side buttons cannot be bound: miniquad does not report them), or a click of
the middle mouse button (since 2026-12-03); whatever had that key - another
action, or the same action's other slot - takes the old one (or none, for an empty slot), so no
key does two things. A right click clears a key; an empty slot shows a dash. `RESET ALL` puts the
game's own keys back. When not all the rows fit (in the window as it opens, 1280 x 720, 9 of 53
show), a scrollbar stands at their right (since 2026-11-23): the wheel scrolls, the thumb is
dragged, a click on the groove above or below it moves a page. The build menu
shows the keys as bound; the help (`F1`) and the first hint still name the game's own.
`SETTINGS` holds fullscreen (a checkbox), the autosave (a toggle), the painted world (a toggle), and sliders for the master volume (everything, over the three under it; since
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

Start by marking the town hall. Thirty settlers and six children arrive, with 1,000 food, and build
it. Then mark a town planner: within its ring they found what they need themselves, and nothing of
their own outside it. Anything you mark is built first. Point at a building to see who lives or
works there.

The top bar shows the grown-ups (the soldiers among them; no children since 2026-12-03) and the free hands - and, while there are any, the
homeless, the soldiers, the dead on the map and the necromancers; then the food, the other goods and
the arms as groups (pointing at one lists its goods), wood, stone, coal and iron, and last the
arrows; at the right the date, the pause and the four speed arrows - close together, about a pixel
apart (since 2026-11-23, the owner's: a reading of the speed more than buttons, `1` to `4` change
it), the pause a little apart from them. On a narrow screen the goods give way from the end - but
the arrows never: the items before them go instead.

## Headless scenarios

`ashenfort --headless --scenario NAME [--ticks N] [--out DIR] [--seed N] [--size N] [--map KIND] [--layout LAYOUT]`
runs without a window and writes PNG screenshots (default directory `shots/`).

| Scenario | What it does |
|---|---|
| `map` | (It prints how many sulphur pits and crystal veins the map has beside its other nodes and how far the nearest of each is from the start, and shoots them: `map_sulphur.png`, `map_crystal.png`; and how far each home hill's node is from the start, shooting each at zoom 1: `map_home_ORE.png`, by the ore's number, since 2026-12-03.) The whole map as an atlas (`map_atlas.png`, a pixel for each 16 px square), the map at every zoom and in every season, the old roads' two longest bridges close up, a range by the north edge at zoom 1, 2, 4 and 16 in summer and winter (`map_range_*`; it prints how high the mountains stand, how long their height map took and what a frame of mountain costs), the highest peak, the wadeable stream and the mountain trickle nearest the map's middle, and the first two fjords' heads at midsummer |
| `winter` | The settle start (the stand-in raising garrisons) through the first winter (`--ticks`, default 40 days; `PLAN=0`, `1` or `2` picks the PEACE, GROWTH or AT WAR plan): each day at noon the people, homeless, born and arrived, deaths by old age, hunger, cold and the dead, food, wood and coal, homes and how many are cold, the soldiers and the dead walking, slain and buildings burnt; then the soldiers' supply (how many hungry and for how long, bowmen with empty quivers, arrows held, at the garrisons and in town, meals at the garrisons) and ms per tick. Run it to 80 days (`--ticks 576000`) for the long check (2026-11-21, see `military.md`); `RAIDS=0` turns the raids off, for the soldiers' supply alone. (2026-11-19: undefended, a town of 210 fell to 29 - the raids burning its homes, the cold taking those left homeless; with the stand-in's 25 soldiers it held at 180-197 through winter.) |
| `village` | Marks out a small town and follows it for a year (or `--ticks`) |
| `settle` | Marks only the town hall, a town planner built by it: everything else is built by the villagers. Since garrisons are the player's, a stand-in plays that part (`Game::stand_in`, also on in `village` and `look`; tests turn it on the same way): it raises two garrisons from 60 people (a swordsmen's and a bowmen's before 2026-11-26) and hires companies of a third of the villagers in all, half swordsmen and half bowmen, split over its garrisons and raised as the village grows (a sixth in each until 2026-11-21: with three garrisons filled, half the town were soldiers and the farms went untended); and it marks a paving yard. At the end, the densest houses up close: `settle_houses` and `settle_houses_close` (since 2026-11-23) |
| `audit` | The workplaces audited (2026-11-24, `dokumentation/workplace-audit.md`): a town of the villagers' own from the town hall and a town planner by it, with no raids, run `--ticks` (a year by default); each working hour every workplace is asked why it is not working (`sim::why`). Printed: the seams and water near the hall, the town each season (villagers, food, deaths by cause, moved away), and per kind how many were built, what they made against their card's figure for the hours at work, a hand's day's work, the share of the looks in each answer (a full yard split into stores full or a load to fetch), the homes by tier, and the workplaces never built. `--size 4096` takes about 1.5 min a year |
| `look` | The village at chosen moments: noon, dusk, night, each season |
| `ui` | The player's view, each picture written as `ui_NAME.png`: HUD, the help, a building near the hall knocked to 40% with its damaged sign and bar over it (`damaged`, since 2026-12-16), a loss on the map with the people's card listing it (`losses`; their tip till 2026-11-29), the build menu's tip for a cannon tower, a bakery, a weaponsmith, a stone quarry and a house (`menu_cannon`, `menu_bakery`, `menu_weaponsmith`, `menu_mine`, `menu_house`: the costs by icon and a clock, what it makes as a band), a building site pointed at and pinned with its star (`pinned_site`), a pinned house (`pinned_house`), a mine's card with its upgrade, a miner part way through a unit on its ring, and the mine upgraded and put first (`pinned_mine`, `pinned_mine_upgraded`, `pinned_mine_first`), a charcoal kiln's card half way through its burn (`pinned_kiln`), a carpenter's card with its order rows, carts ordered and a figure being typed (`pinned_carpenter`), a workshop's card, one page under headings, and with its most set, and its recipe pointed at with the hover tip (`card_workshop`, `card_tip`, `card_workshop_staff`), a pig farm's and sheep farm's cards with their feed, products and rings (`card_pigfarm`, `card_sheepfarm`, since 2026-11-29; a horse farm's, `card_horsefarm`, since 2026-12-02), a pig farm site with its pen staked out, then pinned with its materials required (`pigfarm_site`, `pigfarm_site_card`, since 2026-12-01; a henhouse's till 2026-12-02), an arrowsmith's first trouble sign pointed at (`card_sign_tip`), an arrowsmith's with its order (`pinned_arrowsmith`), a leatherworker's wheeled down to its order row, six leather armours ordered (`pinned_leatherworker`, since 2026-12-16), a bomb forge's wheeled down to its order rows, fire shells ordered (`pinned_bomb_forge`, since 2026-12-01), a store's on one page under its headings, its goods in their groups (`card_store`; a yard's or barn's as lines with their boxes since 2026-12-02; `card_armory`, `card_arrow_supply` and `card_explosive_storage` the same since 2026-12-03), two of its goods forbidden (`card_store_forbidden`, since 2026-12-02), and held by its pin with another store's card beside it (`card_held`; beside the town hall's until 2026-11-29), and in the window as it opens (320 x 180 UI pixels) too tall for the room, two notches of the wheel down, its scrollbar's thumb pointed at (`card_store_window`), a hauler's with its haulers, upgrade and the town's hauling (`card_hauler`, where there is room for one), a town planner by day, its card and panel with its build area ringed, and the town plan (`planner`, `card_planner`, `plan_area`), the dead on the map counted beside the war button (`war_count`), the white lines from a clicked house, workplace and villager (`linked_house`, `linked_work`, `linked_villager`), a site pointed at with its hammer badge (`hover_site`), the companies out boxed in together with their order menu, a line being drawn out with each soldier's spot shown and the line sent (`picked_group`, `line_preview`, `line_sent`), a house marked in the forest, outlined over the trees (`site_in_forest`), the build menu's tabs, each open (`menu_homes` - the alehouse fourth since 2026-12-02, when the tavern went - `menu_harvest` - the hay cutter last since 2026-12-06 - `menu_kitchens` - the food in two, since 2026-12-02 - `menu_resources` - the forester, clay pit, mines and sheep farm (the hay cutter till 2026-12-06) - `menu_industry` - the carpenter there since 2026-11-20, after the smithy - `menu_storage` - the barn first - `menu_town`, `menu_arms`, `menu_military`), farm aura, hover notes, a store's goods panel, a garrison's panel before and after hiring and its STORE tab (`garrison_panel`, `garrison_hired`, `garrison_store`), a company picked out with its order menu, the war panel, the dead's route with a wall in hand, and the top bar's arrows pointed at with ten bowmen hired, arrows in store and in their quivers and a ballista's bolts (`top_arrows`), and the wave timer on the raid's last day, amber in hours, pointed at (`wave_timer`), and the statistics panel with a minimum target of wood unmet (red) and of stone met (gold), the wood's field pointed at with its tip, then pinned by the pin beside its X, then with a line for every good, scrolled two notches (`stats`, `stats_target` - since 2026-12-01 - `stats_search`, its search field with two letters typed, since 2026-12-06 - `stats_pinned`, `stats_scrolled`), and a farm marked out with its card open: barn, silo and shed marked, and its land ringed (`farm_site_picked`, 2026-11-26), and the build menu's tips for a forager, a hunter's lodge and a farm (`menu_forager`, `menu_hunter`, `menu_farm`: what they bring in as a band, as a mine's; the message line is cleared first, since it takes the tip's place; 2026-11-26), and for a garrison (`menu_garrison`: the troops it hires as a band, a villager and the kit > the troop; 2026-12-01); the war map on, the next wave's skull on the minimap alone with its spot out of view (`wave_skull_edge`; none at the view's edge since 2026-11-27) and over its spot (`wave_skull_spot`); a wall going up by the town, its whole line's card pinned and starred (`wall_card`) |
| `gallery` | One of every building at several angles; the homes, and every pose of a grown villager, close up; the town hall, a farm, a warehouse, an alehouse, the workshops and the small buildings (with a dock on a pond) by day and night; the three mines on their ore and a sulphur mine on its pit; the black powder buildings (`gallery_black_powder.png`); the magic buildings east of them - a crystal mine on its vein, a stone circle, a mage tower and a thunder mortar - by day and night (`gallery_magic.png`, `gallery_magic_night.png`; the map 1536 px across since 2026-12-01, when the crystal mine had taken the black powder maker's ground); two mushroom farms close up, their log stacks full and baskets of forage picked (`gallery_mushroom_farm.png`, since 2026-12-02), and two masons' (`gallery_mason.png`, since 2026-12-03) |
| `farms` | Three farms side by side sharing the land, at the end of sowing and in summer |
| `farmyards` | Eight farms at different angles by a wood and two houses, each with its silo at its side and its shed behind (set where there was room until 2026-11-25), and the water barrel, crates and barrels by the shed: `farmyards_north.png`, `farmyards_south.png` (`dokumentation/farmyards/`) |
| `pasture` | A farm on poor ground a week on: its fence and herd |
| `camp` | Ten settlers with their wagon on the road by day, and a group in camp at night |
| `carry` | A warehouse site in a wood with its felled logs by the door, and a fire pit lit from logs carried to it |
| `tiles` | A clay pit at a river, its pit toward the water, and a brick kiln (`tiles.png`; a potter too till 2026-12-02) |
| `paved` | Stone roads every way they run - along, across, both slants, a bend, a square: close (`paved.png`), from one and two steps out (`paved_z2.png`, `paved_z4.png`) and under snow (`paved_snow.png`); kept in `dokumentation/roads/` |
| `alehouse` | The alehouse's three shapes - a corner tower, a wing, a lean-to and kitchen - and one turned and mirrored, by day and at night with its lanterns lit (`alehouse_day`, `alehouse_night`; copies in `dokumentation/alehouse/`) |
| `tiers` | A cottage and a town house at each tier, side by side: thatch, wood shingles, clay tiles (`house_tiers.png`) |
| `sheep` | A sheep farm with a full flock in its pen, at midday in summer (`sheep_farm.png`) |
| `flip` | A horse farm and a brewery placed plain and flipped, side by side |
| `warcamp` | A company of 24 swordsmen, the swordsmen posted at the edge of a wood: pitching its camp at dusk (`warcamp_pitching`), asleep round the fire at night with the watch in a ring (`warcamp_night`); the swordsmen back in their line in the morning with the camp behind it (`warcamp_morning`); on its fifth day, fenced, with watchtowers and clutter (`warcamp_day5`); left behind, half rotted away (`warcamp_left`) |
| `archers` | Twelve villagers given bows, six skeletons coming in on their houses by day (`--size 512`): the villagers standing to shoot (`archers_shooting`); prints how many of the dead are left and slain, the villagers killed and the arrows left in hand |
| `horde` | Thirty skeletons, a giant and three hounds (since 2026-12-01: hunting about the raid) coming in on a town through a band of forest (`--size 512`), arrayed as a raid comes (`dead::Muster`): spread out on the way (`horde_coming`), coming out of the wood in ranks and halting before the town (`horde_forest`), up against the town hall (`horde_through`), and the trodden way and the giant's cut left behind (`horde_trail`); prints how wide the crowd is and how far apart |
| `giants` | A giant and four skeletons at a wall sealed against rock: on the way in, the club brought down on the wall, the gap with the giant through, and the builders raising it again; then a ballista behind the wall shooting a second giant down (see `dokumentation/giants/`; `--size 512`) |
| `cannon` | Black powder: a cannon tower set onto a wall, its crew of four at the cannon (`cannon_tower`), and 64 skeletons (`AF_DEAD` for more) coming in close order - a shell on its way (`cannon_shot`), its burst (`cannon_burst`), its wave of fire (`cannon_fire`), the ground after (`cannon_after`); prints how many of the dead each shell felled (7, 8, 8, 6, 8, then fewer as they thin) |
| `explore` | A new game as it starts (since 2026-12-04): the town hall and its two militia and two bowmen (four militia till 2026-12-07) close up and from afar, the hall's PLAN and ARMY tabs, the militia's way with its stops made a patrol, the map after the militia's walk 640 px west, and the militia struck out of the view (`attacked`: its notice, the minimap's ring); a summoner camp in the fog, near and far (`summoner`, `summoner_far`: its ring, its necromancers' lights, its plate on the minimap; since 2026-12-07) |
| `lairs` | The dead asleep on a new map (since 2026-12-03): each lair printed; the home iron's, one with giants, a camp and a small group in the woods close by, a summoner camp near and farther out (`lair_summoner`, `lair_summoner_far`; since 2026-12-07), and the whole map |
| `salvage` | Pulled down by the player (2026-12-01): a storage yard full of wood, stone, coal, iron ore and clay and a smithy pulled down, their stacks printed and shown (`salvage_stacks`), then a house marked over the smithy's stack (`salvage_site`) |
| `mortar` | Magic, the top weapon (2026-12-01): a thunder mortar 60 px behind a wall, its crew of six (`thunder_mortar`), 96 skeletons and 2 giants (`AF_DEAD`, `AF_GIANTS`) coming in close order - a shell high on its arc (`thunder_shot`), its burst with the forks of lightning (`thunder_burst`), its fire (`thunder_fire`); prints what each shell felled |
| `mage` | Magic (2026-12-01): a mage tower set onto a wall, its mage at the crystal (`mage_tower`), 48 skeletons (`AF_DEAD` for more) coming in close order, a necromancer behind them and 6 crows over them - a bolt jumping through them by day and by night (`mage_bolt`, `mage_bolt_night`); prints what each bolt felled, the bolt that felled the necromancer, and the rune stones left |
| `blastsize` | A fire shell's reach, shown (2026-11-30): a stone wall sealed against mountains with a tower, a cannon tower and a ballista on it, staffed (`blast_towers`); 120 skeletons coming at it in close order with the blast (white, 10 px) and its fire's reach (orange, 14 px) ringed where the densest of them are (`blast_army`); the same once they crowd the wall (`blast_wall`); the cannon's first burst with a ring one pixel thin at the blast's reach (`blast_burst`) and its fire half grown with both rings (`blast_fire`); the three towers' reaches (`blast_reaches`: green 175 px, blue 270, orange 324). Prints how many of the dead each ring holds: 8 and 14 coming on, 27 and 38 at the wall (a blast harms ten of them at most) |
| `walls` | Walls as lines: a straight one with a gatehouse cut in and villagers passing, a moat along it, and a tower set on it with its own crew; a slanting one across a road with its gatehouse put in by itself; a bent one sealed against a rock face; a length going up; wall stairs set along each built one (a wall is laid with none), and on the slanting one a flight more, turned and only marked out (`walls_wall_stairs`; ramparts till 2026-12-07); a swordsmen's and a bowmen's company sent up on the straight one, going up its stairs (`walls_stairs`) and stood along the walkway (`walls_walkway`); the straight one by night |
| `wallpath` | A wall drawn through several points is one wall (since 2026-12-07): a zigzag (`path_zigzag`), a gentle run with a moat along all of it (`path_gentle`), a ring (`path_ring`) and a star (`path_star`) - each one line facing one way; walls joined (`path_joins`: a long wall with a U added onto it, a small tower at each foot; one run on at a sharp turn with its turret, one carried straight on with none; `path_joins_old_before` and `path_joins_old`: the same as an older save has it, before and after loading) and a tower set exactly on a corner's turret (in `path_ring`), its gentle turns rounded, a turret on each sharp corner; with wall stairs set along them after; prints each line's length, sections, corners, stairs and side |
| `war` | Two garrisons' companies hired and met at a rally flag: the soldiers in formation by day, their camp by night; zoomed out, the default map and the war map (autumn, winter, night) with a raid party coming |
| `tower` | A tower with its crew of ten and fourteen of the dead in its reach, three pictures 25 ticks apart (`tower_stream_0..2.png`): the arrows in the air one behind another, from the bowmen's places to different ones of the dead; it prints how many are in the air. |
| `training` | The training ground (2026-11-27): built and empty by a garrison (`training_empty`), then a company each of swordsmen and bowmen sent home, drilling on it in rows before its pells the next morning (`training_drill`); prints how many are there and how far trained |
| `market` | A pair of market stalls side by side between two rows of houses, with their stock behind them (`market_pair.png`) |
| `bridges` | Bridges as the player drags them (2026-12-06): over a bending river square across and askew, over a stream, one still a site, and two upgraded to stone, each from bank to bank: `bridges.png` all of them, and each close up, 160 px across (`bridge_river`, `bridge_askew`, `bridge_stream`, `bridge_site`, `bridge_stone`, `bridge_stone_askew`), and but the site at night too (`_night`: their lanterns lit); then the first bridge's card pinned, its upgrade to stone offered (`bridge_card`), under way (`bridge_card_upgrading`) and done (`bridge_card_stone`) |
| `docks` | A fishery with its smokehouse on a pond, its deck along the bank: in summer nets drying before the hut, the smokehouse smoking, the catch on its racks, the boats moored or out (`dock_summer.png`); in winter the boats upturned on the shore and two fishers on the pier fishing through the ice, a hole cut beside it (`dock_winter.png`; the settlers are added after each turn of the clock, since 2026-11-28 - turned forward under them, they died at once) (`dokumentation/workshops/`) |
| `workfloors` | The later work floors and layouts at work, kept in stock: the brewery's floor round its vats (two, and three: `brewery3`), the arrowsmith's lean-to with racks and bench, the mill's sack bay (the miller in and out of the door), the smithy's yard beyond its forge (`smithy_beyond`), the bakery's oven at its side with its floor, the horse farm's pen with its gate (`stable`): `floors_<kind>_0.png` to `_2.png` (`dokumentation/workshops/`) |
| `workshops` | The workshops with work yards at midday - two smithies (one turned and mirrored), a weaponsmith, a smelter, a carpenter, a leatherworker (a garrison wants its armour), a weaver and a spinner (`spinner_0.png` to `spinner_3.png`), a tannery - two workers at each going round: `smiths_0.png` to `smiths_3.png`, `workshops_0.png` to `workshops_3.png` and `tannery_0.png` to `tannery_3.png`, a few seconds apart (`dokumentation/workshops/`, `dokumentation/hunting/`) |
| `logistics` | The hauler (once the logistics center) at work. First in a town the villagers have founded on the generated map (`--size 4096` is quick), as in `settle`: on its tenth day the player puts up a hauler by the hall, with four carts and two horse carts; each hour of four days, whether it is built, its workers (temps of how many temp places) and what they are doing (carrying, going for a load, idle), the loads waiting, those without work (carrying, building) and the carts out. Then in a small town four times over - its haulers on foot, with six hand carts, with six horse carts, with three of each - bringing wood in from a yard far out all day: each hour its workers and the wood brought in, and the loads on foot, by hand cart and by horse cart; a shot of its haulers on the way (`logistics_people`, `_carts`, `_horses`, `_all`) |
| `yard_goods` | A large yard and a yard close up (`yard_goods.png`): coal in heaps of each size, grey iron ore in a heap, stone and wood in crates, iron in crates (since 2026-11-21) |
| `carts` | A loaded horse cart on its way, and horses at a hauler's rail |
| `moment` | A house going up with people watching, and the moment it is finished: the crowd, the hearts, the flag |
| `felled` | Trees standing and felled side by side, lying each way: a felled tree's crown is as wide as it stood |
| `life` | Carts at nine headings; a scene of the dead (the town's own lying a day, `life_dead_village`; the fallen and their stained ground, `life_fallen`, `life_fallen_gone`; a graveyard scene till 2026-12-02) and a fire scene (a bucket line, a forest fire; then a fire brigade, its water cart on the way and pumping: `life_fire_brigade`, `life_fire_cart_out`, `life_fire_cart`); a village with carts, ruts, its stone roads after a few days at 100 stone a day (`life_paved`), children at their games (autumn's watched for until winter comes; the snowball fight from the second day of winter, while the snow lies deep, and two children - one a side - are enough; kites are rare, so one up is enough), clutter and animals; rain, puddles, lightning and cloud shadows; the rain's heavy bands blowing over a pond dug for the shot, half a second apart (`life_rain_gust_0`..`3`), and the same zoomed out to one screen pixel a frame pixel at 1080p (`life_rain_fine`, 1920 x 1080); a raid's dead, bones, blood and ashes (`life_dead`, `life_bones`, `life_blood`, `life_ruin`; `--size 1024` is enough) |
| `bench` | A ready-made town of about 10,000, round a town hall on the nearest ground to the map's middle where it can stand (the middle may be a lake); prints tick and frame times, and times the map-wide flow field from the hall's door. `AF_HOUSES=n` sets its size; `AF_WORK=1` puts stores and workplaces among the houses, so its people have work (`headless::ready_town`, since 2026-11-22: the idle town hid most of the cost) |
| `peaceful` | The peaceful town (above, *The peaceful town*): two years of a town of the villagers' own with no raids, written as `peaceful.fd` with three pictures of it. |
| `tools` | The debug tools' window (`F8`) in pictures, over the save in `AF_SAVE` or, with none, a village two days old: STATS as a 1920 x 1080 screen at 1x would show it (`tools_stats`); COMMANDS with two switches on (`tools_commands`); a garrison and a wall placed with instant build and a company raised with instant garrison, at once, coming out, and met (`tools_instant`, `_out`, `_met`); ENEMIES with a figure being typed (`tools_enemies_typing`), after the player's own wave was spawned in the east (`tools_enemies`) and on its second page (`tools_enemies_page`); and that wave where it rose and 600 ticks on (`tools_wave`, `tools_wave_on`). |
| `assault` | (Traps: `AF_STAKES=1` lays stakes along every wall, `AF_MINES=n` sets n powder mines 100 px out from the east side.) (Magic: `AF_MORTARS=n` sets n staffed thunder mortars `AF_BACK` px (70) inside the east side, their stores full - kept full with `AF_REFILL=1` - and prints when each fell and the thunder shells shot; the last line says how many giants are left.) (Black powder: `AF_CANNONS=n` sets n staffed cannon towers along the east side, their stores full - kept full with `AF_REFILL=1` - and prints the shells shot, how many of the dead fell to a shell, and when each cannon tower was brought down.) How a wave meets a wall, measured ([horde-plan.md](horde-plan.md), 2026-11-29): on flat open ground a town hall inside a closed square of stone wall 640 px a side - a gatehouse in the middle of its east side unless `AF_GATE=0`, `AF_BOWS=n` bowmen sent up on that side - and `AF_DEAD` skeletons (300) with `AF_GIANTS` giants risen at dawn at the east edge. Every 100 ticks it prints how many of the dead are at the wall, how much of the east face and of the whole ring they cover (by 16 px stretches), how many are within 48 px of the gate, on the wall and inside; at the end when the first came to the wall, when half and nine in ten had, and what a tick cost. Pictures of the east face as the first arrive and 300, 900 and 2,400 ticks on (`assault_N.png`). With `AF_SIDE=1` the wall is the middle half of the east side alone (320 px) before two rows of houses 960 px from end to end, and it prints how many went over the wall and how many passed it by; with `AF_BREACH=1` a section 160 px north of the east side's middle is knocked down as the first come to the wall, and it prints how many went through the gap. `AF_SWORDS=n` sends swordsmen up on the east side as `AF_BOWS` does bowmen (100 px north of its middle); with either it prints the most of the dead at the wall within 96 px of their post and of the spot as far south of the middle. |
| `swords` | A field battle (2026-12-01, the owner: "Make swordsmen weaker right now they tear thru the enemy like paper, do simulation of 60 swords agains 4 giant and 200 skeletons"): on a blank map 2,048 px across, `AF_MEN` soldiers (60) of an instant company - armed, armoured and drilled as the debug tools raise them; `AF_RAW=1` with no armour and no drill - swordsmen of a garrison, or the town hall's militia with `AF_ARM=militia`, formed up 160 px east of a town hall, and `AF_DEAD` skeletons (200), `AF_GIANTS` giants (4) and `AF_CROWS` crows (0) risen at dawn at the east edge. Every 200 ticks a line (soldiers, skeletons, giants and their health, crows); at the end who is left and how long the fighting took. `--ticks` caps it (12,000). `AF_ORDER=hold` or `attack` (guard), `AF_RANK` how many across (10), `AF_LATE=100` sent to attack with the dead that many px off, `AF_SHOTS=1` two pictures of the fight; `AF_ARM=raider` raiders (since 2026-12-16; 30 against 200 skeletons on attack: kitted 25 stand and all the dead are slain, raw - no horse armour either - all fall and 74 are slain). Measured over seeds 1 to 10 on 2026-12-04, 60 drilled against 200 and 4 giants: on guard 5 fights of 10 won, 8 left standing on average; on attack all 10, 30 left; on hold 38 left, one or two skeletons gone past them. Measured on 2026-12-01, seeds 1 to 3: 60 swordsmen against 200 and 4 giants, 21 to 33 stand after 34 to 40 s (54 to 59 after some 10 s before 2026-12-01's blow of 1 every 36 ticks; 2 every 28 till then); with no armour and no drill all fall, 60 of the dead with them (100 before). 10 militia against 20 skeletons (`AF_ARM=militia AF_MEN=10 AF_DEAD=20 AF_GIANTS=0`): 6 or 7 stand after 13 s (9 or 10 after 7 s before); raw, all fall and 4 skeletons with them (11 before). About 10 s a run. |
| `supply` | A supply cart (2026-12-16, `sim::supply`): on a blank map, ten bowmen formed up on hold 400 px east of a town with a hauler's (two horses, fed, two horse carts) and an arrow supply full (30 sheaves), their quivers at 10 of 60. Pictures as a hauler drives a horse cart of arrows out to them (`supply_out`), as it stands behind their line while they come for arrows (`supply_parked`) and as it goes back (`supply_back`), each with the quivers' arrows printed (100, then 600 once filled). Under a second. |
| `wave` | A wave on a saved town (`AF_SAVE=path`, else the save slot - the peaceful town is `peaceful.fd` in the save folder), to see the tide on a real map: `AF_DEAD` skeletons (300) and `AF_GIANTS` giants spawned from the side `AF_FROM` (1 east, 2 south, 3 west, 4 north; 0 where the next raid would come from) - as the raid of the number `AF_RAID` (from the fourth a body comes in packs; the save's own count without it) - followed for `--ticks` (12,000). Prints the tide's window and how long it took to make; every 500 ticks how many of the dead are far off, on their way, within the gathering's 300 px and in the town, how many buildings burn, whether the raid has halted and stormed; any that stood still 1,500 ticks short of the town; the tick's cost. Pictures at the horn and 600 ticks on (`wave_horn.png`, `wave_storm.png`). |
| `raidmap` | A raid on a saved town drawn as a map, to see how it marches, opens and halts on a real map ([horde-plan.md](horde-plan.md), section 11): the save's own raid (`AF_SAVE=path`, else the save slot) - or, with `AF_DEAD=n` (and `AF_GIANTS`, `AF_FROM`, `AF_RAID` as `wave`), a wave risen for it - followed for `--ticks` (2,000), a map every `AF_EVERY` ticks (200): `raid_NN.png`, a pixel of it a walking cell (4 px) times `AF_SCALE`, covering the dead and the town - open ground, forest, water, rock grey, walls black, buildings brown, the line the raid halts on yellow, soldiers cyan, the dead red (in the town orange), giants magenta. Prints for each map how many are left, how broad and deep the raid's front is, when it halted and when the horn blew. |
| `raidtrials` | Raid trials: many raids followed, a line for each and what is wrong with it ([horde-plan.md](horde-plan.md), section 12; the owner, 2026-11-29: "check that enemies hold togher so no enemy runs ahead and dies alone, make sure they dont ahve strange lines, crows the mountains, dont get stuck. run may simulatiosn"). With no save: on maps made for it - each kind in `AF_KINDS` (`fjord,highlands,lakes,plains`) for each seed in `AF_SEEDS` (`1,2,3`), `--size` across - a ready-made town of `AF_HOUSES` houses (300) in a ring of stone wall with four gatehouses and `AF_BOWS` bowmen (20) up on it at each of the four winds (`AF_WALL=0`: none of that), a wave of each size in `AF_DEAD` (`300,1000`) from the side the seed picks. On a save (`AF_SAVE=path`): a wave of each size from each side in `AF_FROM` (`1,2,3,4`: east, south, west, north; 0 where the next raid would come from), the save loaded anew for each. A wave is skeletons and what a late raid brings with them (a fifth as many armoured, a giant for every 250, one of the bloated for every 100, a necromancer for every 200). For each raid: when the first halted and the horn blew, and how much of it was together then (within 250 px of the halt's line); when a tenth, half and nine in ten of it were at the town's works; how many were inside the halt's line before the horn; how many were slain - in all, before the horn, alone (fewer than three others within 100 px), and alone ahead of the raid; how broad it stood on the march against its column (each body of a wave against its own, since 2026-11-30: a valley's gorge body beside the mouth's, both from the east, was taken for one line 1,200 px broad); how many are left and in the town; the longest any of it stood still where it rose (forming up) and how many stood still 1,500 ticks on the way and came on all the same (held up: a raid keeps to its slowest); the tick's cost. A FAULT line names what is wrong: more than one in fifty inside the line or slain alone ahead, a line on the march (2.5 times its column and 300 px broad for 100 ticks), anyone on rock or in water the dead do not wade, any that stood pressed against rock or still 1,500 ticks short of the town, had not come to its works by the end and stand still then too (stuck - the line says what each is, where, on what ground and what it is doing; not a necromancer, which stands by the fallen while it has them to raise, nor one at a building or a site, which it is striking), a horn after the whole wait with fewer than four in five of the raid together then (a raid at its giants' pace is a column a thousand ticks long: the horn blowing as its tail closes up is no fault), an arrival strung out over more than 210 px of walking at the pace the raid storms at (nine in ten behind the first tenth: 600 ticks at a skeleton's pace, some 1,170 at a giant's), fewer than four in five come to the works. `AF_MAPS=1` writes maps of each raid (as `raidmap`) as it halts, at the horn, 600 ticks on and at the end, and of a line on the march. `--ticks`: how long each is followed at the most (16,000). `AF_RAID=n` has each wave rise as the raid of that number (from the fourth a body comes in packs: [siege-plan.md](siege-plan.md), R3). Since 2026-12-01 (horde-plan.md, section 13): the trial towns on the map layout `--layout` gives (open land unless so), `AF_FROM` one side for all of them (0: where the map's next raid comes from - a valley's way in), `AF_SEEN=1` the whole map in sight (out of sight and far out the dead are hurried on in one file, so without it the march is not walked), `AF_EVERY=n` a map every n ticks; and each line says how often its walkers were within 8, 16 and 32 px of rock or a lake on the march, in per cent, and the scrape score made of them (4, 2 and 1 times; 0 is clean), where the land left room to keep off. |
| `svalley` | The S valley (2026-12-01, `headless::s_valley_town`, [horde-plan.md](horde-plan.md), section 13): a map 4,096 px across, all mountain but a basin in the west - a town hall in a square of stone wall 640 px a side - and a valley 460 px broad winding in one whole S to the east edge, an 80 px gorge near the way in, two lakes against its north wall and one against its south. A mixed wave of each size in `AF_DEAD` (300, 1000, 3000) for each variant in `AF_SEEDS` (1, 2 - the same mirrored north to south), all in sight, followed as in `raidtrials`: a line each - when it halted and stormed, how many walkers ever touched rock and a lake on the march, how often they were within 8, 16 and 32 px of either, the scrape score, faults - and at the end the mean score. Where the land left no room (in the gorge) a touch is not counted. With `AF_MAPS=1` the raid maps and a picture of the whole march (`svalley_V_N_trail.png`: rock grey, lakes blue, where they walked red, touches yellow); `AF_EVERY=n` a map every n ticks. About two minutes for all six. |
| `style` | Every interface piece in every state on one sheet (`style.png`): a panel and a note, buttons default, hover, pressed, disabled and chosen, the recess, the palette's signal colours |
| `menus` | The title menu, the new game page (`new_game`, and with +12 DAYS picked and map 40417 typed, `new_game_later`, and by keyboard, the first wave's row focused, `new_game_keys`), the load list, the loading screen, and over a game the debug tools' AUDIO tab (`sound_list`), the game over page, the game menu, the settings (`settings`), the confirmation before quitting (`confirm`), the box after saving (`saved`) and the key list (`keys`; and in the window as it opens, 320 x 180 UI pixels, at its end with its scrollbar, `keys_window`) (see `dokumentation/menus/`) |
| `promo` | The promotion pictures for the website (2026-11-28, `src/promo.rs`, [website-plan.md](website-plan.md)), till 2026-12-10 written into the website's repository with `--out ../ashenfort-site/img` (since then the website shows the painted world, `--film promo` below, and takes only the maps from here: its `tools/pictures.sh`; about two minutes; four of them are also kept in `dokumentation/readme/` for the README): the title's town dry and in its storm (`title`, `title-storm`); a map of each kind, whole (`map-fjord`, `map-highlands`, `map-lakes`, `map-plains`, 8,192 px maps a pixel to 16); a town of the villagers' own on map 1 at 4,096 px (its own, whatever `--size` and `--seed` say) from the town hall and a town planner by it - the same view on days 2, 5, 10 and 18 (`grow-1` to `grow-4`), `first-days`, `farm`, `market`, `night`, `autumn`, the whole valley (`valley`) - then, a copy of it on its 19th day, a stone wall bowed across its east with gatehouses where the roads cross, two crewed towers and three companies up on it (`wall`, `wall-close`), 150 of the dead and three giants before it by day (`horde`, the fight at the gate: `gate`) and as many again at dusk (`night-attack`, `fires`); the town left alone in snow (`winter`, `winter-night`); the game with its interface as the player sees it (`play`, 1920 x 1080); and the picture shown where the site is linked (`card`, 1200 x 628, the name in the game's letters). All but `play`, `card` and the maps are 480 x 270, the frame of a 1920 x 1080 screen at the pixel size 4, for the page to enlarge with hard edges; `AF_FULL=1` writes each at 1920 x 1080 as well (`full/`). Prints each picture's day, villagers and houses, and for the fights the dead, the soldiers, the slain and the fallen. When the game changes the town grows otherwise: look the pictures over again before committing them |
| `trailer` | The trailer (2026-11-28, `src/trailer.rs`, [website-plan.md](website-plan.md)): the game filming itself, each frame handed straight to `ffmpeg` (which must be installed) - `OUT/trailer-silent.mp4`, 1920 x 1080 at 60 frames a second, 44.5 s (41.5 till 2026-11-30), about three minutes to make, `OUT/shots.txt` (each shot's name, start and length) and `OUT/sounds.txt` (since 2026-11-30, the owner's: each cannon shot and fire shell's burst on screen - when, which, how loud and how far across, as the game would play it). The shots: the title's town in its storm, the name over it; the `promo` town on days 2, 5, 10, 14 and 18, the view drawing back (*Let the villagers loose* - *The town builds itself* till 2026-11-29); a copy of it walled on its eve, its companies marching to the stairs and then up on the wall (*You hold the wall*); the dead in ranks before it (*The dead are coming*); *Black powder* (since 2026-11-30, the owner: "make the attack of cannon balls on the way dont let the enemy hit the walls") - another copy, its wall past the town's last buildings with eight cannon towers on it (`promo::fortify_at`, `promo::cannons`), and a wave shelled in the wood 340 px out, cut down before it reaches the wall; the fight at the gate, a second wave at dusk and the fires after; the town in snow (*Free. Open source.*, the site's address), the fires dissolving into it over 1.5 s, the two overlapping (since 2026-11-30, the owner's), its words coming in over the dissolve's second half. Words are in the game's letters. Not run by hand as a rule: `tools/trailer.sh [OUT]` runs it and then lays the game's music under it (`title`, `battle`, `winter_day`, each faded into the next) and over it `cannon` and `blast` where `sounds.txt` has them, 4 dB under the music (as the game plays effects against music) - `trailer.mp4` (H.264, AAC), `trailer.webm` (VP9, Opus), `poster.jpg`, and `loop-attack.mp4`/`.webm` (the dusk attack and the fires, 960 x 540, silent, for the top of the website). Watch it through before it goes on the site |
| `title` | The title screen's scene (`scene::Scene`, 2026-11-24; the frame's - in the window it is painted with the painted world on, since 2026-12-10), dry and rainy, at 960 x 540 (a 4K screen), 480 x 270 and 320 x 180, 5 s and a minute in, the title menu over it (`title_{dry,rain}_{start,minute}_{960,480,320}.png`), and the whole town with no menu, wider than a window shows it (`title_{dry,rain}_town.png`, 1200 x 700; prints its buildings by kind); prints the hour, the weather and how many are by the alehouse |

`ashenfort --selftest FILE.png` opens the window, makes a world behind the loading screen
(skipping the title menu), builds a village, runs for 240 frames, saves what is on screen and
quits. It proves the window path works on a given machine. On the Linux VM, which has no
display, run it under `xvfb-run -a -s "-screen 0 1280x720x24"`. With `--town HOUSES` (since
2026-12-05) it is the ready-made town instead, the view on its hall. The window is always
painted (since 2026-12-10: `--painted`, `F3` and the setting PAINTED WORLD gone, the owner: "we
are not gonna keep that in the game any more"; a `settings.txt` line or key for it is passed over).

`--trees-each-frame` (since 2026-12-06): the painted trees drawn a picture a tree each frame
and the woods from afar as a tiled texture, as before they were kept on the graphics card in
pieces of the map (`architecture.md`, *Kept on the graphics card*). For comparing the two.

`--cpu-fog` (since 2026-12-06): the fog of war drawn by the processor, as before, not by the
graphics card (`architecture.md`, *Renderer*). For comparing the two:
`ashenfort --town 100 --size 4096` and the same with `--cpu-fog`, the debug line's drawing time
at each step out.

`--measure` (since 2026-12-07): where a frame's time goes, on the machine it runs on. The
window opens fullscreen, not held back for the screen (no vsync, no cap), on a `--town` or on a
save (`--save FILE`: a copy of the owner's, never the save folder's own - nothing is stored),
steps through every view of the zoom ladder and prints for each how long a frame took and what
of it each stretch of the work took (`src/probe.rs`: the ticks, each pass of the world's
drawing, the interface, each upload, the painting's parts, the card's work), then closes. The
figures that count are the owner's Windows; from WSL the Windows build runs natively from a
folder on a Windows drive: `./ashenfort.exe --measure --save owner.fd`.
At each view the first 120 frames are not measured, then 150 with the view still and 150 with
it gliding as fast as the keys pan (17 frame pixels a frame at 4K from 1:1 out; `--glide N`: N
of them), out and back, every view from where the first stood: the mean, the slowest in a hundred and the
slowest of each, and what the slowest frame went on. With it: `--shots DIR` holds the game paused, every frame a sixtieth of a
second, and writes a picture of the window at each view (`DIR/view_K.png`) - two builds'
pictures, or one build's with and without a switch, are then compared pixel for pixel;
`--run-on TICKS` runs the game on first (3,600 from midnight: noon; the paths are found on other
threads, so not the same twice) and `--keep FILE` saves it as it then stands, to measure and
picture from again; `--rain` moves the clock alone on to the next heavy rain; `--as-played`
leaves the 60 a second cap and vsync on, to see what the screen gets; each step of the zoom
prints what its first frames took (every tile made at once); `--ground-each-frame` works the standing world out into the whole frame each frame, lit and
handed over whole, as before it was kept (`painted-far-plan.md`, phases B to D): the picture
to compare with.

### Films of the painted world (since 2026-12-10)

The painted world is drawn by the window, on the graphics card, so the headless scenarios
(`promo`, `trailer`) show the pixel art only. `ashenfort --film NAME --out DIR` opens the
window at 1920 x 1080 and has it draw what a script asks for (`src/film.rs`): the game as a
player has it with the painting on, the interface left out, no fog of war. The script runs on a
thread of its own, steps its games itself (the same every run) and hands each frame's session
to the window (`film::Stage::frame`); a frame is a sixtieth of a second of film however long it
took to draw. Nothing is stored: no settings, no autosave. It needs no graphics card and no
screen - from WSL or the VM:

`xvfb-run -a -s "-screen 0 1920x1080x24" ./target/release/ashenfort --film promo --out DIR`

(several frames a second; a picture takes 60 frames first, for the painting to have all its
pieces.) Films are handed to `ffmpeg` frame by frame, as the trailer is
(`DIR/NAME-silent.mp4`, with `NAME-shots.txt` and `NAME-sounds.txt` as `trailer` writes them).
A film or a picture shows the world, not the interface: the bars of strength over the
companies in a fight and the companies' flags are left out of it (the owner, 2026-12-11:
"remove the healtbars when you do the video", "hide the flags as well. do that for the
pictures as well"); a picture taken with the interface on has them.

| `--film` | What |
|---|---|
| `raiders` | Twenty raiders at the nearest view, half their horses in horse armour, formed up on open grass, then charging through 120 skeletons and wheeling about: `raiders-ready`, `raiders-charge`, `raiders-turn`, and the charge from afar `raiders-far` (2026-12-16; half a minute) |
| `check` | A look at the filming itself: the promotion town on its fifth day close and from afar, walled and come at, in four pictures and three seconds of film |
| `parts` | The star fortress of the war films whole, a tip of it close, its host before it and the fight in pictures 300 ticks apart |
| `promo` | The promotion pictures for the website, painted, 1920 x 1080 each (about 30 minutes; `promo-town` and `promo-war` make its two halves alone): `promo`'s town through its year (`grow-1` to `grow-4`, `farm`, `market`, `night`, `autumn`, `valley`), walled and manned (`wall`, `wall-close`), in snow (`winter`, `winter-night`), as it is played (`play`, the interface over it), the title's town (`title`), the card (`card`, 1200 x 628); and of the dead only victory (the owner, 2026-11-30) - the war films' star fortress (`fortress`, `fortress-tip`, `fortress-east`) and its two battles, a picture every 200 ticks from the 400th, from afar and close (`star-NNNN`, `giants-NNNN`, `-close`) with the field after (`star-field`, `giants-field`), to choose from; each printed with what the town had lost by then. The maps stay `--scenario promo`'s (`map-*`): the game's map |
| `war-star`, `war-giants` | The war films, about 38 seconds each (some 18 minutes to make): the fortress whole and its wall close, the host on its way, the killing ground from afar and close, the giants, the field after and the fortress whole again; each film's three shots of the fight at a pace of their own, to show its battle at its height. The host rises as the film begins and the towers' stores are filled on `--scenario war`'s ticks, so the battle filmed is tick for tick the one tried there (with the opening shots' 540 ticks run before the host rose, the same star lost a part of its wall and 22 of the dead got over it). The film prints what the town lost: a take that is not a victory is thrown away. `tools/film.sh NAME OUT` makes one with its sound - the game's music, the cannon and the bursts where they are seen - as `NAME.mp4` and `.webm`, with a poster and a silent loop of the shot `slaughter` |
| `war-town` | A town, its growth, then war (the owner, 2026-12-10: "start with a town, make it grow, then war", "attacked on a larged curved wall, with tmoat and spikes infront"), about 47 seconds: `promo`'s town, built by its villagers, on its days 2, 5, 10 and 18; the same town on its eve behind a long arc of wall (`film::walled`); then the war films' shots of its battle `town`. (Every shot's view is kept inside the map: beyond its edge the window draws nothing.) |
| `loop-dusk` | The loop behind the website's top (the owner, 2026-12-11, of the pixel trailer's dusk attack: "remake somehting similar again with the new textures"; and of the first take, one still view 960 px across: "i like the shaky action filled video in the first home scren, it feals caotir, can still be done with this wall, with higer zoom and panning camera, some over view sho to finish it of"), eight seconds, not darkened at its ends: the battle `town` begun at 0.662 of the day, so that its killing (its ticks 840 to 1,550) falls in the evening's last light. Two shots: `near` (5.5 s, the battle at 1.8 of its pace: the pixel loop's view, measured, hardly moved - its unrest was the battle at twice its pace), from before the stakes in to them and along the arc of wall (it began among the host: "slightly more right so the wall is more visible and enemies run more into frame"), 480 px across - filmed 960 across, and `tools/film.sh` keeps the middle half of a loop's shot named `near...` - and shaken 5 px by every cannon shot and burst heard in the view (`Film::shake`, dying away in a quarter of a second); then `over` (2.5 s, at 0.8), the whole killing ground 960 px across. (Past tick 1,600 it is too dark; begun at 0.652 instead, the battle lost a part of its wall.) The painted evening: day till 0.84 of the day, dusk to 0.89, then night too dark to see the dead in (begun at 0.677 the last second is too dark, and that battle lost a part of the wall: the hour changes the outcome, so the take's own line is the check). Victory only, which the pixel loop was not. `tools/film.sh loop-dusk OUT` writes it as `loop-dusk.mp4` and `.webm`, 960 x 540, with a picture of its first frame. Measured 2026-12-11: all 2,260 slain, the wall's 56 parts whole, nothing burnt, no villager killed, none of the dead behind the wall, 1 soldier fallen |

**The war films' fortress** (`film::fortress`, the owner, 2026-12-10: "large scale war auto
genrated wit hdefenses and even star defenses with moats and pikes, with massive army attack
and alot alot of giants"): a ready-made town (`headless::ready_town`) on the first plains map,
4,096 px, walled by itself beyond its farms - a star of so many tips (one wall through all
its points, `plan_path`) or a ring of 24 lengths - with four gatehouses, a cannon tower on
every tip, a bowmen's tower on every corner between, ballistas and towers in turn along each
length, stairs, a moat and stakes along all of it (laid after the towers: a tower stands proud
of the wall, where a moat dug first is in its way), thunder mortars inside the corners, a
garrison inside each tip with companies of 60 bowmen (sent up where the wall has room), and
the trees felled out to where the dead rise. The towers' stores are kept full
(`Game::fill_tower_ammo`). The clock is left at the morning of the clearest of the next twenty
days (no rain, the least cloud): under a heavy sky the painted world is too dark to see the
dead in. `film::host` raises a host in ranks, its giants behind;
`film::battle` names the battles:

| Battle | The fortress | The dead |
|---|---|---|
| `star` | 100 houses; a star of 6 tips 260 px deep; 9 works a length, 6 mortars a corner | 1,920 in 12 ranks and 12 giants from the east |
| `giants` | the same | 240 in 4 ranks and 100 giants from the east |
| `town` | the town that grew by itself (`promo::town`, its day 19): an arc of 100 degrees, one work a length, 3 mortars a point | 2,240 in 14 ranks and 20 giants, before the arc's middle |

`--headless --scenario war` (`AF_BATTLE=star`, `--ticks` 6,000) runs one with no window, to see
that the town wins it before it is filmed: every 200 ticks the dead and giants left, the
soldiers and the fallen, the wall's parts standing, buildings burnt and villagers killed;
`AF_SHOTS=1` a picture every 400 ticks (and the town and its wall's middle before the fight). `AF_HOUSES`, `AF_TIPS`, `AF_DEEP`, `AF_WORKS`,
`AF_COMPANIES`, `AF_MORTARS`, `AF_WIDE`, `AF_RANKS`, `AF_GIANTS`, `AF_OUT`, `AF_SIDES` set its
figures otherwise. Every line also counts the dead inside the wall
(`film::within`). Measured 2026-12-10: `star` all 1,932 slain in 2,600 ticks, the wall whole,
nothing burnt, no villager killed, none of the dead inside; `giants` all 340 slain in 2,200, the
same. That is the most the star holds cleanly: with 24 giants a giant breaks a part of the wall,
with 16 ranks (2,560) some forty of the dead get over it before they are cut down - more works
(11 a length, 8 mortars a corner) do not help. (With 7 works a length and 3 mortars the giants'
battle lost a part of the wall too.)

**A town that grew, walled** (`film::walled`, `film::wall` with `Works::arc`): the town of
`promo` is spread over a lake land - docks, mines and outlying houses 600 to 900 px from its
hall, a river through it, lairs of the dead beyond - so no wall goes all round it (the dead hold
the ground it would cross). Its wall is an arc of 100 degrees, a length to every ten, centred
on the hall: toward each of 36 points of the compass the furthest building within the arc's
span is found, and the arc laid 50 px beyond it on the side where that is nearest (here the
west, 650 px out, some 1,130 px of wall; `AF_FROM=DEGREES` asks for a side, `AF_ARC` for
another span). On it a cannon tower on every third point and bowmen's towers on the others,
one ballista a length (more leave no wall between them for stairs or bowmen), stairs every
40 px, a moat and stakes along all of it, three thunder mortars behind every tower point, a
garrison behind every cannon tower, its companies up on the lengths beside it; the trees
felled before it, from 60 px behind the wall out to `AF_GLACIS` (350) px beyond, the wood
within left standing. It has no gatehouse but where a road crosses it: the town walks round
its ends. The town then lives on to the clearest morning of its next three days (its season
the same), and the host rises 500 px beyond the arc's middle. What the town had lost before
that - it has had its years: some thirty villagers killed by the dead that wander from the
lairs - is left out of the battle's count, and so are the lairs' own dead (the host's ids are
from 100,000). `AF_EVE=FILE` keeps the town's eve in a file, to try the battle again without
the nineteen days before it (two and a half minutes). Measured 2026-12-10: `town` all 2,260
slain in 2,000 ticks, the wall's 56 parts whole, nothing burnt, no villager killed, none of the
dead behind the wall, 2 soldiers fallen; with 2,880 in 18 ranks and 30 giants a part of the
wall is lost. Behind an arc "inside" is nearer the hall than the wall less 30 px, whichever
way round.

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
WSL); one written by another build loads too, as in the game (*Build and play*). `AF_SAVE_OUT=path`
makes the `settle` scenario write its town as a save at the end.

### Frames on a save

`AF_SAVE=path ./target/release/ashenfort --headless --scenario frames [--ticks N]` runs the
window's own loop on a save (the file in `AF_SAVE`, or the save slot) for N frames (1,200 by
default), a 60th of a second apart, as on a 1920 x 1080 screen at the pixel size 4 with the
mouse over the world. `AF_VIEW=k` sets how far out the view is (0, the nearest, by default: the
steps of the mouse wheel) and `AF_SPEED=k` the speed (3, x8, by default). As the window, it
leaves the fog of war to the graphics card, here undrawn (since 2026-12-06; `AF_CPU_FOG=1`
draws it, as `--cpu-fog`). It prints how long the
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

`cargo nextest run --release` runs the tests listed below, by the file they are in, but for the ones
marked *run by hand* - every file's tests in one pool across the cores (6 minutes on this VM,
2026-12-07; `.config/nextest.toml` gives `walkers_are_moved_ahead_on_all_cores` the machine to
itself). `cargo test --release` runs the same one file after another (8 minutes). Each is listed with the start of its comment, where the rest of it is said. A new
test gets its line under its file.

Run by hand:

- `tests/guard.rs`'s `guard_cost` (`cargo test --release --test guard -- --ignored --nocapture`): eight companies on guard along a river's near bank and a thousand skeletons coming on, the tick's mean over 3,000 ticks (0.47 ms on this VM, 0.46 before the guard waited on the dead's way, 2026-11-29).
- `tests/town_food.rs` (`SEED=1 DAYS=64 cargo test --release --test town_food -- --ignored --nocapture`, about 8 minutes; since 2026-11-28): a whole town the villagers build on a generated map - what each kind of building made against the hands it had (meals per worker-day by year, per building a year, a pig farm's feed), a line on the town every four days (`CUT=10` starts with ten settlers fewer), and villagers found standing still while meant to walk, on one spot at a door through a working hour, or put to wait for want of a way; `FARMS=1` adds a line for each farm every other noon.
- `tests/food_balance.rs` (`SAMPLES=3 cargo test --release --test food_balance -- --ignored --nocapture`, about 30 minutes): each food building alone in a town on generated maps, fully staffed, the workers housed round the hall, two years with the second measured - food a year, per worker a day, a pig farm's feed, how far from the hall it stood (2026-11-27).
- `tests/audit.rs`, a whole unattended game checked as it runs for what should never be (`SEED=3 DAYS=45 RAIDS=1 LAYOUT=valley cargo test --release --test audit -- --ignored --nocapture`; see [audit-2026-11-24.md](audit-2026-11-24.md); since 2026-11-26 `WALLS=30` walls the town that day, with towers, and prints how the dead get in and what they do inside; `SMITH=8` marks a weaponsmith that morning and prints when it stands and makes its first wooden arms, then plays on as the player would - the nearest coal and iron mines with a town planner by each, a planner more for every 150 people (PLAYER lines); every run prints each raid's makeup (WAVE) and every 10 days the iron's way to arms (IRON) - see the file's head), and `tests/audit_proofs.rs`, the proofs of the audit's bugs - in the suite since each was fixed.
- `tests/farm_stuck.rs` (`SEED=1 DAYS=44 cargo test --release --test farm_stuck -- --ignored --nocapture`, LAYOUT valley, open or passes; about 4 minutes; since 2026-11-30): a whole town's farm hands watched at work in the field - found standing an hour against something (working from there, or idle, pacing or standing), or inside a building - with what is in their way, and the pixels sown in all; `WATCH=id FROM=day` prints one villager's every change. On 2026-11-30, seeds 1 to 4, 36 days: idle stalls 12, 3, 2 and 8 kinds down to 2, 0, 0 and 2, and the first spring's sowing as fast or faster on all four.
- `tests/dead_stuck.rs`'s `look_for_the_stuck`, a raid followed and each of the dead found standing still printed (`SEED=1 DAYS=3 LAYOUT=valley`, LAYOUT valley, passes or open; on 2026-11-27 seeds 1 to 8 of each found none stuck), and `tests/pathing.rs`'s `marches_on_more_maps` (`SEEDS=1,2,3`).

### `tests/sim.rs` (445)

- `foot_traffic_wears_a_consolidated_path`: People walking between their houses and the town hall wear a path that is continuous and narrow: traffic consolidates instead of smearing.
- `people_keep_to_the_road_round_a_corner`: People keep to the road there is (the owner, 2026-11-20): an L of road from the hall round to the houses stays walked and worn, and the straight way across the corner - shorter, over grass - wears no new road.
- `crops_spread_grow_and_yield_to_buildings`: A farm sows the free ground around it; the crop then grows through its stages to ripeness; and a house built on the field replaces what is under it.
- `land_tells_what_a_farm_could_be`: The land is read the way the farm aura shows it: good soil promises a full field, a neighbouring farm takes the ground nearer its own barn (and this one reaches further for its field), and rock promises nothing.
- `villagers_found_farms_on_open_land_first`: Villagers found a farm on open land before forest (the owner, 2026-11-28: by soil alone most farms stood in thick forest, and their hands felled for years before the field was sown).
- `villagers_found_farms_on_green_land`: Villagers found a farm where the ground round the barn is green (the owner, 2026-11-29: "at least half their area directly around the farm building"): with dry grass west of the hall and lush east of it, half or more of the ground directly round the barn is lush, on eight seeds (by the field's worth alone, all dry grass passed).
- `a_town_of_town_houses_reaches_no_further`: How far the town reaches is the same whichever homes it is built of (fixed 2026-11-28: town houses were summed but not divided by, so the town "reached" many times further and no farm was founded in the build area again) - and never past half of its build area.
- `trades_bring_in_wood_game_and_stone`: Woodcutters, hunters and miners go out for what the village lacks and bring it back to the town hall - the hunters by way of their lodge, where the meat and the hides wait for the haulers.
- `hunters_hunt_under_trees_and_not_twice_in_one_spot`: Hunters walk from a lodge in the open out to the forest and hunt only under the trees, never twice at a spot the lodge has hunted lately: every spot on its list stands under trees, and none close by another.
- `forage_gathered_for_the_stores_is_not_the_workplaces`: Food short, idle hands forage for the stores - a weaponsmith's with nothing to make among them - and what they gather is not their workplace's making: its card lists none.
- `hunters_and_foragers_share_their_woods`: Hunters and foragers do not stack (the owner, 2026-11-20): each hut works the woods within WOODS_REACH of it, as a dock its water, so huts built side by side share them - three make well under three times one.
- `town_buildings_go_to_their_quarter`: Villagers put town buildings where they belong: industry by industry - the first out toward the woodcutter its goods come from - the armory by the industry, food trades and barns by the farms and houses; never out by a far-off lumber yard, though it is a store.
- `a_starred_site_is_built_first`: A starred site is built before the rest: free hands go to it first, and bring its wood first - though another site is nearer, with its wood on hand - so it stands sooner than it would without its star.
- `workshops_and_docks_feed_the_village`: Grain is carried to the mill, flour to the bakery, and bread comes back to the stores; fishers bring in food from the pier; the hall keeps a watch.
- `the_work_order_decides_who_works_where`: The work order decides which trade gets the hands: moving a trade to the top fills it, drawing people from the trades below.
- `a_workplace_put_first_is_filled_first_and_full`: A workplace put first (the owner, 2026-11-21: "force people into a coal mine that is far away"): filled before every trade, drawing hands from the farm above it in the work order, kept full though the stores hold plenty of what it makes; switched off, the work order rules again.
- `a_horse_farm_breeding_is_never_full`: A horse farm's count toward its next foal is not goods waiting to be carried (2026-11-24: it read as a full yard, so the status overlay showed FULL over a horse farm most of the time): with no horses wanted it is not wanted, with its pair unfed short of hay - never full.
- `a_mines_yard_holds_four_slots`: A mine's yard holds four slots (the owner, 2026-11-24: four miners dig a third more, and the yard fills no sooner): with three slots' worth waiting its miners still have work; with four, they wait for carriers.
- `an_upgraded_mine_takes_twice_the_miners`: A mine upgraded (the owner, 2026-11-21), its materials brought and built in: twice the miners, two more sheds behind it on free ground; refused a second time.
- `a_stone_quarry_feeds_its_own_upgrade`: A stone quarry's upgrade is fed its stone by the quarry alone (the owner, 2026-12-16): the 30 stone in its yard go into it the moment it is ordered, all it digs after till the 80 are there - in a town with 2,000 stone to spare, where it would stand idle - and none is hauled to it from the stores.
- `two_cottages_in_a_row_are_joined_into_a_town_house`: Two cottages side by side in a row are joined into a town house of five households once the town is big enough (the owner, 2026-11-21): the second's people move in with the first's; a cottage on its own stays.
- `the_end_pair_of_a_row_is_joined_into_a_town_house_turned_across_it`: The pair of cottages at the end of a row is joined into a town house turned across the row's end, its door out of the block (the owner, 2026-11-29: "3x2 with a corner building rotated 90 deg ish (close enough, slightly off)"): on the end cottage's plot, a quarter turn and two to five degrees; the row's other pair is joined as it stands - one turned to a block.
- `a_spinner_spins_wool_then_hemp_and_the_farmers_no_more`: The spinner spins yarn in summer as in winter - wool first, then hemp - and the farmers spin no more in winter (the owner, 2026-11-29).
- `a_dragged_bridge_lands_on_both_banks`: A bridge dragged across a river (the owner, 2026-12-06) lies from bank to bank, BRIDGE_ONTO_LAND (6) px onto each past the water, both corners of each end on the land: the same bridge wherever the drag is let go along the line - far up a bank, or in the water - and square across or askew. 17 px wide (25 for an afternoon); its wood by its length; built, a lantern at each corner and piers in the water.
- `a_bridge_crosses_a_stream_and_is_walked`: A bridge may cross a stream (the owner, 2026-12-06), and it counts as a road: cheaper to cross than wading the stream beside it.
- `a_bridge_upgraded_to_stone_is_walked_faster`: A wooden bridge upgraded to stone (the owner, 2026-12-06): its stone by length and the bricks carried to it, worked in by the builders while it stays open; then its deck is flagstones, walked at a stone road's pace, and the search still knows it for a bridge.
- `a_bridge_opens_the_way_across`: A river can only be crossed where there is a bridge - and once one is built, the way is open.
- `households_have_children`: Two adults with a house of their own and food in store have children, who grow up without working.
- `people_find_their_way`: Routes go around buildings, and a newcomer at the edge of the map reaches the town hall.
- `villagers_build_what_is_marked_and_what_they_lack`: The player only marks a site.
- `a_pasture_is_never_fenced_round_a_house`: A pasture fenced round a barn stops short of a house standing near: the fence runs between them, never round the house (the owner, 2026-11-20: an animal pen was put up over a house).
- `poor_land_becomes_fenced_pasture`: On poor grazing land a farm chooses by itself to keep animals: the farmers fence a pasture, which costs wood, and a herd grows inside and gives food.
- `forest_grows_back`: Forest is the land's default state: a patch cut bare grows trees again by itself when it is left alone - slowly, from saplings.
- `simulation_is_deterministic`: The same seed and the same actions give exactly the same world, although flow fields are built on other threads.
- `boats_fish_far_out`: A dock's boats go out as far as DOCK_REACH from the tip of the pier: they catch in water two regions off, beyond the squares around the dock itself.
- `settlers_spread_out_at_the_start`: A new village does not all crowd round the hall: some settlers start on houses, a fire pit and a woodcutter's. (No more than a quarter felled trees until 2026-11-20, when the owner lifted the cap for free hands with nothing else to do.)
- `farms_side_by_side_share_the_land`: Two farms side by side share the land between them, each sowing what lies nearest its barn - so both still sow a full field, reaching further out.
- `farms_clear_forest_off_season`: A farm short of land - built after the sowing, its land mostly forest - clears it in autumn and winter for next year's field: its farmers fell the trees as foresters do, tree by tree - down, cut up - and mine the loose stones on it (the owner, 2026-11-26), with extra hands while it clears, till its land has room for a full field (the stones beyond that left for its tidying, `a_farm_tidies_its_field_in_its_down_time`).
- `a_farm_by_a_forest_sows_the_grass`: A farm at the edge of a forest, open grass the other side (the owner, 2026-11-30: "if a farm is placed beside a forest and have open farmland to the side will it build the farm land on the open grassland or cut down trees?"): its first full field is nine tenths and more on the grass, and by the end of its first summer its own hands have felled less than a tenth of the forest within its reach - the trees close by the barn (FIELD_CLEAR_NEAR).
- `a_farm_on_rock_sows_the_grass_beyond`: A farm whose barn stands on bare rock 20 px from the grass (the owner, 2026-11-30: "if on the side of a mountain with grassland, will it still build same size farm on the grassland even if the farm building is on the stone?"): its field crosses the rock and is sown on the grass - nine tenths and more of the arable ground within its reach (it sowed none before) - and reaped there.
- `a_farm_tidies_its_field_in_its_down_time`: A farm tidies its field in its down time (the owner, 2026-11-30: "allow farmers to clear forest and stones from its field when the farm is sown as well, then next year it will have a better layout"): its field sown round clumps of trees and loose stones, its own hands fell the clumps standing within it and gather the stones there by the end of spring; those beyond the field stand and lie as they were.
- `a_forest_farm_has_a_full_field_in_its_second_spring`: A farm in thick forest has a full field in its second spring (the owner, 2026-11-28: "forest farms get a few more hands to clear the forest").
- `foresters_fell_on_a_forest_farms_land_first`: Whoever fells for the stores fells first on the land of a farm short of room (the owner, 2026-11-28): a forester from the hut goes to a tree on the farm's land, and plants nothing there again.
- `loose_stones_are_gathered_once`: Loose stones lying about are mined by villagers with nothing better to do, each whole in one trip, carried to the stores, and do not come back.
- `twenty_stone_are_kept_before_anything_else`: Under STONE_KEEP in store, idle hands mine stone before they fell trees for wood, however short of wood - STONE_HANDS of them, the rest felling (the owner, 2026-11-27: not everyone); over it, the trees come first (the owner, 2026-11-26: "always try to keep 20").
- `one_is_always_sent_for_stone_under_twenty`: With every hand at work and under STONE_KEEP in store, one villager is still sent to mine loose stone, leaving their work (the owner, 2026-11-26: "someone should always cut stone until the 20 mark, at least 1") - and kept at it till the stores hold twenty; then nobody is sent.
- `trees_and_stones_are_cleared_by_the_builders`: Every tree and loose stone at a building is cleared by hand, never only gone (the owner, 2026-12-04: "we should always clear the stones like we clear trees"): placing it takes none of them - not at its door either - its builders clear them all, its garden and yard too, before it goes up, and none is left when it stands.
- `a_site_on_stones_is_cleared_of_them_first`: A site marked over loose stones (since 2026-11-26): they lie on it till its builders mine them, and nothing goes up before; their stone goes to the building as far as it wants it - a town house's twenty, three stones of five toward it - and the rest is piled there for the haulers (a house wants none: both its stones).
- `a_sheep_farms_pen_is_cleared_before_it_is_built`: A sheep farm marked over a stone and a tree in its pen (the owner's, 2026-11-29): the whole of its ground - the pen too, not only the shed and fold - is cleared before anything goes up.
- `remote_woodcutter_gets_a_storage_yard`: A woodcutter far from any store gets a (small) storage yard beside it, not a warehouse.
- `stores_keep_their_own_goods`: Every store keeps its own goods, which add up to the village's.
- `a_yard_barred_from_a_good_sends_it_away`: A yard barred from a good takes none of it in and sends away what it holds (the owner, 2026-12-02: "disable/allow all, then ability to disable individual input"): the hall's yard among the houses, barred from wood, has no room for it, and its wood goes to the other yard; let again, it pulls wood back.
- `a_yard_is_filled_to_its_target_from_what_others_have_over_theirs`: A yard is filled up to its target (the owner, 2026-12-03) from another with more than its own - never from what that one's target keeps - while those who use the good take it whatever the target.
- `the_soldiers_stores_go_by_their_targets`: The soldiers' stores go by targets as the yards do (the owner, 2026-12-03): one is filled from what another has over its own, and it stays there; an unticked good is carried to a yard.
- `targets_have_their_share_of_the_errands`: With more building to do than hands, one errand in TARGET_TRIPS at least is still a load to a target (the owner, 2026-12-03).
- `a_yard_by_a_woodcutter_empties_its_wood`: A storage yard with only a woodcutter near empties its wood toward the houses, into the hall's yards - but for what the player's target keeps.
- `a_store_by_a_mill_pulls_grain`: A warehouse beside a mill pulls grain from the hall, and haulers bring the mill its grain.
- `horses_eat_only_hay`: A mine's pair of horses eats MINE_HAY_PER_HORSE hay each a day - all of it or none: short of enough for both, none is eaten - till hay comes later that day: then they eat and work the same day.
- `farms_make_hay_for_horses`: While the village has horses to feed, farms make hay: they mow the grass on their land in summer, and wheat leaves straw.
- `breweries_need_barrels_which_add_room`: Barrels: each in a store adds room for food and ale, and a brewery fills one with every batch - without barrels it brews nothing.
- `breweries_brew_wheat_and_potatoes`: Ale is brewed of wheat as well as of potatoes: a stack of each at the brewery, and a batch of the one, then of the other (the owner, 2026-12-03).
- `carpenter_makes_barrels_and_carts`: A carpenter's turns wood into the barrels the stores want and the carts the people want.
- `the_homeless_pitch_tents_and_strike_them_unused`: The homeless pitch tents of their own round fires beyond the town's edge and sleep in them, two to a tent, still counted homeless; tents nobody slept in are taken down at noon, and a fire with its last tent.
- `a_tent_city_is_pitched_nearest_the_hall`: A tent city goes up on the nearest open ground to the town hall, every way round looked at - not far out across a forest (the owner, 2026-11-20).
- `a_tent_city_goes_nearest_by_the_way_walked`: A tent city goes on the open ground nearest the hall by the way walked, not as the crow flies (the owner, 2026-11-26): a clearing near to the south-east but behind water, walked to only the long way round, loses to one further off to the north-west straight out through the gap.
- `a_tent_city_in_the_forest_is_cleared_and_used_again`: With no open ground near enough by the way walked - the town ringed by forest - a tent city goes into the forest, its sleepers felling the trees on their tents' ground before they pitch them (the owner, 2026-11-26); and the ground stays cleared: once that city is gone, the next homeless pitch theirs on it again, felling nothing.
- `a_fishery_turns_to_the_water_and_decks_the_shore`: A fishery set down by a lake turns its pier to the water by itself, lays its deck along the water's edge both ways from the pier, and lifts it again when it is pulled down.
- `foresters_plant_their_felled_ground_after_the_wood_is_in`: With the town holding all the wood it aims for, a forester's hut keeps its foresters to plant the ground it felled; once it is all planted they are let go to other work. (Before 2026-11-19 the plan let them go as soon as the wood was in, the ground left bare.)
- `a_clear_cut_forester_never_plants`: A forester's hut set to CLEAR CUT (the owner, 2026-11-30) never plants: with the wood in, its foresters are let go and its felled ground stays bare, still remembered.
- `a_felled_tree_leaves_its_neighbours_whole`: The tree map: felling a tree takes its whole crown and nothing of the trees about it - their crowns, drawn again over the gap, stay whole.
- `a_finished_store_counts_its_leftover_wood`: A store's site that is finished with wood left over from building it counts that wood in the town's stock, and pulled down again takes no more than that with it. (Before 2026-11-19 the leftovers were never counted.)
- `carpenter_stops_at_what_is_used`: The carpenter's targets grow with the people but stop at what is used: barrels the first BARRELS_COUNTED in each main store, carts CARTS_LOOSE and one for each logistics hauler, horse carts only for a logistics center's rail. (Before 2026-11-18 every barn and garrison wanted 20 barrels, and 300 people 12 carts and 10 horse carts.)
- `a_weaver_clothes_the_village_against_the_winter`: Clothing against the winter: in autumn a weaver weaves yarn into clothes while people will have nothing warm by spring, and they fetch them from the stores.
- `a_weaver_makes_coats_warmer_than_clothes`: Coats: a weaver weaves coats from yarn and leather (the owner, 2026-11-30; leather and wool at the leatherworker's before) while people will have nothing warm by spring, and they take a coat before clothes.
- `a_pig_farm_turns_any_food_but_meat_into_meat_and_hides`: A pig farm: fed on any food but meat carried to it (owner, 2026-11-20), its herd grows to PIG_HERD and is thinned for meat and hides, which reach the stores; with only meat in the stores the herd does not grow (the owner, 2026-11-20: "add a pig farm, for meat and hides").
- `buildings_are_locked_until_what_they_need_stands`: Buildings are locked until one of what they need stands, a marked site enough (owner, 2026-11-20): a horse farm until a hay cutter, a smelter until an iron mine and a coal mine or charcoal burner, the industry until a forester, an armory until a weaponsmith, an arrow supply until an arrowsmith, a pig farm until a farm, a garrison until a weaponsmith or a fletcher is built; the player is told what to build first, and the villagers found none either.
- `no_building_waits_for_a_day`: No building waits for a day (the owner, 2026-12-01: "no building should be locked to a timestamp"): on the first day of a game with the raids on, the iron mine and the weaponsmith ask only for what they need (till then they waited for the first wave's autumn and its day), the ballista for nothing, and mail is wanted at once (the third wave's day till earlier that day, the owner: "i dont like artificial locks").
- `a_later_first_wave_moves_all_the_dead_do`: The new game page's FIRST WAVE (the owner, 2026-11-28: "+6days and last is +12 days"): all the dead do comes that many days later - every wave's day and what each wave brings, their growth by the years too - so it is the same game, the dead's clock started later. +6 brings the first wave in winter, +12 on the first day of the second year.
- `a_smelter_waits_for_a_finished_iron_mine_and_a_smithy_for_a_finished_smelter`: Iron step by step (the owner, 2026-11-27): a smelter waits for an iron mine built, not only marked out, and a smithy - and since 2026-11-29 a weaponsmith - for a smelter built - the player told to finish the one that stands marked.
- `a_weaver_weaves_coats_first_and_clothes_to_one_aim`: Coats and clothes are the weaver's, coats first and both to one aim (the owner, 2026-11-30: "wamr coat should always be produced first over cloath, they can use the same pool so dont produce cloth because there is enough warm coats"): with leather it weaves coats, not clothes; with coats enough in store, nothing; with no leather, clothes.
- `a_sheep_farm_keeps_a_flock_for_wool`: A sheep farm: its shepherds' flock grows with lambs in spring to FLOCK_SIZE; every sheep is shorn WOOL_SHEARS times in WOOL_ROUND days, each on days of its own (since 2026-11-25; once a year in summer before) - a flock's worth twice in any WOOL_ROUND, a little every day, brought in to the stores - and it is thinned on the first day of autumn to FLOCK_KEEP for meat and hides.
- `an_alehouse_goes_where_the_houses_are_thickest_away_from_other_inns`: Villagers found an alehouse where the lived-in houses with no inn stand thickest - never by a lone few - and never within ALEHOUSE_SPACING of another inn, even one whose houses do not yet count as served (the owner, 2026-11-22: they went up 86 px apart, and by two houses far out).
- `the_top_bar_counts_every_arrow`: The top bar's arrows (the owner, 2026-11-23: how close to death the town is): every arrow, where it lies - sheaves in the stores, a garrison among them, and the bowmen's quivers - and the ballistas' bolts.
- `a_smelter_goes_between_its_mines`: A smelter goes midway between an iron mine and a coal mine within SMELTER_COAL_NEAR of it, else beside the iron mine (the owner, 2026-11-22).
- `smiths_go_where_their_work_is`: The smiths go where their work is wanted (the owner, 2026-11-23; before, all beside a smelter).
- `shepherds_walk_their_round`: A shepherd walks the whole round - the hay rack at the pen's gate, a sheep out in the pen, the trough before the shed - at a sheep farm and a pig farm turned every which way. (Before 2026-11-21 they stood at the front all day: the round never went on, and the way to the pen was shut by the trough and the rack.)
- `a_pen_is_kept_from_the_start_and_neighbours_walk_their_round`: An animal farm's pen and the lane to its gate are kept clear from the day it is marked out, and no pen goes on another (the owner, 2026-11-22: its fence went up only when it was finished, so a house could be put in the pen meanwhile; and two sheep farms side by side had their pens over each other, a shepherd stuck against the other's fold).
- `weaponsmith_arms_the_garrison`: A weaponsmith's arms a swordsmen's garrison: swords (of iron and coal) and shields; with no garrison to arm, still ARMS_FLOOR of each it has the metal for (the owner, 2026-11-20: a smith with iron and coal made nothing) - with no coal, shields alone, and with no leather (a shield takes none). (Spears, of wood and iron, till 2026-11-23: the owner took them out.)
- `weapons_are_made_before_armour`: Weapons before armour: for a swordsmen's garrison alone, a weaponsmith's makes swords first, then shields, and no mail at all till the stores hold ARMOUR_AFTER_WEAPONS weapons.
- `wooden_arrows_without_iron`: With no iron an arrowsmith's makes wooden arrows, and bowmen take them.
- `bowmen_take_swords_and_strike_the_dead_beside_them`: Bowmen take a sword each, no shield, from their garrison (the owner, 2026-11-26): with one of the dead within a sword's reach a bowman holds his place and strikes it, shooting none; further off he shoots as before.
- `a_company_is_hired_and_meets_at_its_rally_point`: A company is hired in a garrison: nobody enlists before; then it fills from the villagers - those who can be spared first - each taking their kit from the garrison's store, and its soldiers meet at the garrison's rally point, formed up, on guard.
- `recruits_fetch_their_kit_from_stores_and_smiths`: Recruits fetch their own weapons (the owner, 2026-11-22): from any store, or straight off the smith's shelf, then go to the garrison.
- `arms_at_a_smith_go_to_the_armory_first`: Arms at a smith are fetched from the first one made, before civil work, and carried straight to the armory - not to the nearer town hall (the owner, 2026-11-24: arms sat at the smiths as the first wave came).
- `haulers_clear_a_weaponsmiths_full_shelf`: A weaponsmith's full shelf - swords made and waiting, the smith stopped for want of room - is cleared by the hauler's own haulers within a day, every sword carried to the armory (the owner, 2026-11-24: "make sure that haulers remove produced weapons from the weaponsmiths").
- `a_company_of_sixty_is_raised_at_once_and_kept_full`: A company of sixty, though the garrison has soldiers out already (the owner, 2026-11-24: "49 of 60 max - I want to set 60"): hired, its recruits come at once - workers too, their work dropped - each taking their kit from the garrison's own store before an armory's; and when soldiers fall, replacements join by themselves.
- `a_company_drawn_out_in_a_line`: A company drawn out in a line with the right button (`Command::Form`) marches there, stands as many across as the line was long, and faces the way it was drawn - not the way it came.
- `hounds_run_down_the_living_but_not_over_a_wall`: Hounds come from the second raid on, more as the raids go by.
- `crows_fly_over_walls_and_fall_to_shots_or_to_blades_when_low`: Carrion crows come from the fifth raid.
- `a_necromancer_raises_the_fallen`: A necromancer comes from the eighth raid.
- `a_villager_cut_down_rises_within_the_hour_unless_a_soldier_is_near`: The bitten turn (danger-plan.md, 2026-12-07): a villager a skeleton cuts down lies bitten, still lying before the hour is up, then gone, a skeleton risen where they lay; a bitten body with a soldier 40 px off lies at rest.
- `the_armoured_dead_shrug_off_arrows`: From the tenth raid a share of the skeletons wear iron, growing raid by raid up to half.
- `arrows_strike_a_hound_a_little_farther_off`: An arrow coming down 4 px from a hound strikes it - HOUND_ARROW_HIT, the owner's "a little better at hitting dogs", 2026-11-26 - where 4 px from a skeleton it misses (ARROW_HIT).
- `the_bloated_dead_burst`: The bloated dead come from the twelfth raid.
- `a_stone_tower_does_not_burn_but_a_giant_clubs_it`: The towers are of stone (the owner, 2026-11-30): a tower and a ballista cost 40 stone besides their wood, and nothing sets one alight - one of the bloated bursting at its foot, as it does a house - but the dead still bring it down: a giant at it clubs it.
- `no_skeleton_harms_a_tower_but_a_giant_does`: No skeleton harms a tower (the owner, 2026-11-30: "make sure that skeletons dont attack tower, make sure the only attack wals and climbns them"; earlier that day only from before the wall it stood on): ten skeletons crowding a tower's outer face leave it whole, and so do ten at it inside the wall; a giant before the wall clubs it.
- `a_garrison_is_fed_from_small_stores`: A garrison's food is brought from the town's stores even when the town has only a little of each kind, and only kinds a garrison cannot keep for long (potatoes): soldiers at home eat from it. (A war stable's until 2026-11-26, when it was dropped.)
- `haulers_weigh_need_against_the_walk`: A hauler weighs a load by the most wanted for the walk (owner, 2026-11-20): ten wood wanted 30 px further beats one wood near; but not at any distance.
- `soldiers_loads_go_before_civil_ones`: Soldiers' loads go before civil ones (owner, 2026-11-21): a free hand takes the arrows for a tower before the wood for a fire pit that has run out, though the fire pit is nearer.
- `bowmen_on_guard_fetch_arrows_when_out`: A bowman out with a company that has no camp, their quiver empty, goes for arrows to the nearest store with some - since 2026-12-02, with none of the dead about, anywhere (`ARROW_RUN`) - and comes back with some (2026-11-21: only a camp's kitchen tent refilled them, and in a long game half the bowmen on guard stood with empty quivers beside a town full of arrows; a camp pitched by then has none in its kitchen tent).
- `soldiers_eat_from_pantries_when_the_stores_are_empty`: Soldiers eat before households (owner, 2026-11-21): with the stores empty of food, a garrison's soldiers are fed from the houses' pantries rather than starve beside them.
- `a_fed_soldier_at_rest_loses_a_wound_a_day`: Wounds heal: a soldier fed at midnight and resting - in the garrison, or asleep in camp - loses a wound a day; one on watch, or gone hungry, keeps them all.
- `in_war_the_arrowsmiths_are_staffed_first`: In war the war workshops are staffed first (owner, 2026-11-21): with too few hands for every workplace, an arrowsmith gets all its places once the dead are about, and fewer in peace.
- `raids_grow_by_the_wave_and_newcomers_with_the_town`: The main army grows by the wave, not by the town (the owner, 2026-12-02): 20 plain skeletons at the first, 150 at the last of Y2 (wave 12), some 20% more a wave between and after, without end; the newcomers making up their minds to come grow with the town.
- `the_town_falls_when_no_one_is_left`: With no one left alive in a real game, the town has fallen: the day is kept and no more newcomers make up their minds to come; its score holds its record.
- `the_dead_come_and_houses_burn`: The dead come on the morning they are due, walk in on the town and set what stands in it alight (the houses, the hall's yards), tearing at it as it burns (since 2026-11-29: siege-plan.md, B) - and a building they are at falls, torn down or burnt out.
- `the_dead_rise_at_the_map_edge_and_hurry_unseen`: The dead rise at the edge of the map (owner, 2026-11-21), the way the raid comes from - far beyond RAID_DISTANCE - and, far out and out of sight, hurry along their way at DEAD_FAR_PACE times their pace (since 2026-11-30); in sight they walk at their pace.
- `the_dead_rise_on_the_edge_even_with_their_side_shut`: The dead rise on the map's edge, without exception (the owner, 2026-11-25: "any enemy spawn must be on the world border"): with the whole east side, the way the first raids come from, a mountain range, the raid rises on the edge elsewhere - before, it rose nearer the town - and every one of them by the border.
- `companies_put_down_the_dead`: When the dead come near, companies on guard go out and put them down, and then go back to their posts.
- `a_towers_crew_is_set_and_its_refugees_take_the_open_places`: A tower's crew is set by its slider (`Command::Crew`): raised, cut, let go.
- `from_crows_villagers_run_to_shelter_under_a_tower`: With a crow after them, a villager runs past the nearest shelter to one under a manned tower's bows; from the dead on foot, to the nearest as ever (the owner, 2026-11-24).
- `the_tower_is_open_from_the_start`: The tower is open from the start (the owner, 2026-11-26; a war stable first 2026-11-24 to 26, dropped since).
- `one_garrison_raises_swordsmen_and_bowmen`: One garrison raises both (the owner, 2026-11-26: the bowmen's and the swordsmen's garrisons merged, a hire button for each): a company of swordsmen and one of bowmen hired in it, each recruit of his company's arm and with its kit.
- `bowmen_are_raised_while_the_swordsmen_wait_for_swords`: A company waiting for its kit holds no other back (2026-11-27: iron arms come with the first wave, the bows before it): with no sword in the town, the swordsmen hired first in a garrison wait, and the bowmen hired after them in the same garrison are raised all the same. (Only the garrison's first short company was looked at till then.)
- `smiths_with_no_iron_for_the_batch_do_not_flicker_at_the_door`: Swords and shields wanted and no iron in the town: the weaponsmith's smiths have no work (the card: SHORT OF IRON), and do not go in and out of the door. (Till 2026-11-28 a batch of shields was begun without a look for the iron of their rims, could not be finished, and its smiths thought again every tick - at work, on the way to work - for as long as there was no iron.)
- `militia_are_raised_with_wooden_arms_and_fight`: The militia (the owner, 2026-11-26; the town hall's since 2026-12-04, with a wooden shield needed): the woodwright is open with a forester alone; a hall with wooden spears but no shields raises nobody; with a woodwright making both from wood, no iron, it raises the company, each with a spear and a shield, and they put down the dead.
- `the_raid_told_ahead_is_the_raid_that_comes`: What the wave timer's tip tells of the next raid (`Game::raid_mix`) is what comes (the owner, 2026-11-27: the enemies listed on hover).
- `the_dead_make_for_a_garrison_first`: The dead are drawn to a garrison before the town hall and the houses by it (the owner, 2026-11-26: "a magnetic pull"): one coming in from the north, the hall to the south, a garrison off to the east, goes to the garrison.
- `coal_and_iron_mines_wait_for_a_stone_mine`: Coal and iron mines wait for a stone quarry (the owner, 2026-11-26), open as soon as one is marked; the iron mine then waits for a coal mine built, not only marked out (the owner, 2026-11-29).
- `a_sulphur_quarry_waits_for_a_brick_kiln_and_a_smelter_and_stands_on_a_pit`: Black powder (the owner, 2026-11-30): a sulphur quarry waits for a brick kiln and a smelter, both built, stands only on a sulphur pit - its middle on the pit's, the pit the middle of it ("auto lock it to the round hole"): in hand it goes onto a pit within PIT_SNAP and turns round it - and is built of iron ingots and bricks besides wood and stone - his figures as they are.
- `a_tower_takes_iron_and_an_iron_mine_and_a_smithy_stone`: The owner's figures (2026-12-01, as they are, not raised): a tower takes 10 iron ingots besides its wood and stone (a ballista none), an iron mine 40 stone besides its wood and bricks, a smithy 20 stone besides its wood and bricks.
- `loose_things_are_built_over_and_given_back`: A neighbour's loose things - its barrels, crates and stacks - are built over, not in the way, its body never; the building over them pulled down gives them back, and the old one pulled down leaves no hole in the new (the owner, 2026-12-10).
- `a_building_may_come_up_to_a_door_but_not_onto_its_step`: A building may stand on part of a neighbour's door cell, the door's step open and the cell walkable; on the step itself it may not (the owner, 2026-12-10).
- `a_home_load_carried_by_day_goes_home`: Fuel for the house still carried by day - the evening's walk home cut short - goes home and into the house; before (the owner's save, 2026-12-10) the villager was sent to a store with it, which would not take it, over and over - turning round at a storage yard's middle all day.
- `a_building_pulled_down_leaves_a_stack_of_three_quarters`: Pulled down by the player (the owner, 2026-12-01): a building leaves a stack at its middle of three quarters of what it was built of - a house's 20 wood, 15 - and a store everything it held besides, whole; a stone quarry what waits in its yard.
- `a_building_pulled_down_leaves_its_bench_in_its_stack`: What is on a building's bench lies in its stack too, though it has nothing to make just then: a house's firewood, an unlit charcoal kiln's wood, a weaponsmith's wood between orders.
- `a_site_over_a_stack_waits_till_it_is_carried_off`: A site marked over a stack (the owner, 2026-12-01: "new buildings can be placed on these stacks, but they must be cleared before the building can be built"): it is placed, but nobody builds it till the haulers have carried the stack off; then it goes up.
- `a_crystal_mine_blasts_crystals_out_with_black_powder`: Magic (the owner, 2026-12-01; magic-plan.md): a crystal mine waits for a black powder maker, built; stands only on a crystal vein, its middle on the vein's as a sulphur quarry's on its pit, and goes onto one within PIT_SNAP in hand; is built of wood, stone, bricks and iron ingots; and, a workshop since 2026-12-02 (the owner's: "like a producer, like smithy"), blasts a batch of MINE_BATCH crystals out with each barrel of black powder its miners fetch, CRYSTAL_POWDER at most, while the town holds fewer than CRYSTAL_KEEP and a stone circle site's crystals besides.
- `a_crystal_mine_from_an_old_save_is_a_workshop`: A crystal mine from a save made while it dug as a mine (before 2026-12-02): the barrels in its store become what it works on, the units dug toward its batch the batch begun, and its horses are led to the hall the next morning.
- `a_stone_circle_makes_rune_stones_of_crystals_and_stone`: Magic, the stone circle (2026-12-01; magic-plan.md): it waits for a crystal mine, built; costs 20 wood and 120 stone; with crystals and stone in store, and no ale, its keepers make a rune stone of one of each, and stop once the town holds RUNE_KEEP of them.
- `a_mage_tower_strikes_the_necromancer_first_and_its_bolt_jumps`: Magic, the mage tower (2026-12-01; magic-plan.md): it waits for a stone circle and is built with five rune stones besides; its own mage at it and rune stones in its store, it casts at a necromancer in reach before the nearer dead, never at a giant alone, and the bolt jumps through the dead in close order - six struck, the dozen's ranks 7 px apart.
- `a_thunder_mortar_lobs_a_thunder_shell_into_the_mass`: Magic, the thunder mortar (2026-12-01; magic-plan.md): built with two cannons and five rune stones besides, once a mage tower and a cannon maker stand; never set onto a wall.
- `the_bomb_forge_makes_thunder_shells_once_a_mortar_is_marked`: Magic, thunder shells (2026-12-01): the bomb forge makes them - iron ingots brought, a barrel of powder and a rune stone to each batch of THUNDER_BATCH - only while there is a thunder mortar, and then while the town holds fewer than it keeps and its store besides.
- `a_powder_maker_makes_what_is_ordered_past_its_keep`: Black powder to order (the owner, 2026-12-01: "add orders like carpetener has"): a powder maker with the POWDER_KEEP barrels the town keeps in store stands idle, and makes the barrels ordered on its card all the same - those, and no more.
- `black_powder_becomes_fire_shells_in_the_explosive_storage`: Black powder, the chain (the owner, 2026-11-30): with sulphur, coal, barrels and iron in store, the powder maker fills barrels of black powder, the bomb forge makes fire shells of them and of iron, and the explosive storage gathers the shells.
- `a_cannon_tower_shells_the_densest_of_the_dead`: Black powder, the cannon tower (the owner, 2026-11-30): built with a cannon and iron ingots; its own crew of four at the cannon, fire shells in its store, it shells the densest of the dead in its reach - not the few nearer by - and the one shell fells those in its blast, about half of that group; at two of the dead it never shoots.
- `the_first_alehouse_goes_by_the_hall`: The villagers' first inn - an alehouse since 2026-12-02, a tavern before - goes as near the hall as it fits: houses all round it 60-120 px out, it is still put inside them, not out past them (the owner, 2026-11-24).
- `newcomers_come_in_groups`: Settlers come in groups, of a morning, with children among them; nobody sets out after dark. (Travellers came two or three together too, till 2026-12-02.)
- `a_locked_population_takes_only_grown_newcomers_into_free_beds`: The population locked (the owner, 2026-11-24): newcomers come grown only, no more than the room under the cap; the cap raised, no more than the free beds - nobody arrives homeless.
- `newcomers_stream_in_every_day_even_in_winter`: Newcomers stream in every day, winter the same (the owner, 2026-11-26): each day the day's newcomers come and no more - a crowd left waiting from before does not all come at once.
- `groups_on_the_road_camp_by_night`: A group still far from the village at bedtime makes camp, and walks on in the morning.
- `groups_near_each_other_camp_together`: Two groups on the road within CAMP_JOIN of each other at dusk camp as one: the group nearer the map's edge walks to the other's camp.
- `the_status_overlay_shows_troubles`: The status overlay (R held): a building on fire shows fire, a workshop nobody works at shows it; one with no trouble shows nothing.
- `villagers_keep_their_own_hours_and_stop_to_talk`: The village does not move as one: some are up before the common hour, others still abed after it.
- `villagers_sit_by_the_fire_and_take_breaks`: Places to be: of an evening people sit on the benches round the fire, and bakers and millers take a break on the bench outside - but not while the village is short of food.
- `a_finished_building_draws_a_crowd`: People standing about go and watch others build; when the building is finished those near by stop to look, and a flag goes up; and after dark children at play keep to their own porch.
- `haulers_stock_a_minded_market`: Haulers stock a market while someone minds its stall - a farm's people, or with no farm someone without work.
- `a_cart_triples_a_load`: A hauler fetching from a store that holds a cart takes it, and carries three loads at once; at the far end the cart goes back into store.
- `kites_go_up_over_a_meadow_and_only_a_few`: On a windy autumn day kites go up only over a meadow - open ground with no tree, building or fence near, none in the streets - and only a few children hold one: on average under one in ten.
- `children_play_games`: Children at play take up several games, not one.
- `the_dead_lie_a_day_and_are_gone`: The dead lie a day where they died, as the enemy's bones do, and are gone: nobody buries them (no graveyard since 2026-12-02, the owner's).
- `logistics_haulers_take_horse_carts_with_fed_horses`: Logistics haulers set out with a horse cart from their center while a spare horse, fed, is free to draw it - else with a hand cart.
- `haulers_trade_hand_carts_for_horse_carts_once_a_horse_is_fed`: Haulers out with hand carts - no horse at the center fed that morning - trade them there for horse carts once one is: hay carried in late, or a horse come (the owner, 2026-11-29: they kept the hand carts all day).
- `horse_carts_in_a_yard_reach_the_logistics_center`: Horse carts waiting in a yard, as the carpenter's do, are fetched to the logistics center, and its haulers drive them (before 2026-11-21 a center, with room for fewer than a load of them, never pulled any).
- `a_hauler_is_staffed_first_and_keeps_its_haulers`: A hauler (owner, 2026-11-20) has LOGISTICS_STAFF haulers of its own and no temps, filled first of all the trades: with a woodcutter's hut also wanting hands and only that many free, the haulers are hired.
- `a_hauler_upgraded_takes_twice_the_haulers`: A hauler upgraded (owner, 2026-11-21) takes twice LOGISTICS_STAFF haulers of its own; and the most allowed there, set with - and + on its card as at any workplace, holds: those over it are let go.
- `a_mason_upgraded_takes_twice_the_masons`: A mason's upgraded (the owner, 2026-12-16) takes twice MASONS masons, for twice what one is built of and 20 bricks, brought and built in as any upgrade.
- `haulers_carry_an_upgrade_before_other_loads`: An upgrade's materials go before any other civil load (the owner, 2026-11-30: they went last of all): with a site beside it out of everything - urgent loads - a center's haulers all set out first with the upgrade's.
- `logistics_haulers_carry_on_foot_by_hand_cart_and_by_horse_cart`: The center's haulers bring wood in from a yard far out all day - on foot with no carts, by hand cart, by horse cart, or both - each load by what there is: a hand cart taken off by a hauler gone to other work is fetched back, and carts go home to the center at the end of the day.
- `every_building_says_why_it_is_not_working`: Why a building is not working (`sim::why`): a site with no wood waits for it; one holding its wood with nobody about waits for builders; at night everything rests; a bakery with bakers and no flour is short of it.
- `a_tannery_by_a_full_yard_tans_its_hides_or_says_there_is_no_room`: A tannery by a yard full to the brim of hemp and hides tans - each hide taken frees the room for its leather (till 2026-12-07 its rule counted the free room alone, and the owner's tannery never began, reading NOT NEEDED NOW); with no hides left in the yard and its own to work on it reads NO ROOM IN THE STORES FOR LEATHER.
- `workers_help_build_when_hands_are_short`: While more sites want hands than there are free hands, the workmates beyond the first of each workplace help build (the owner, 2026-11-20: a growing town's 45 sites waited on a handful of jobless builders) - but not those who make food.
- `a_house_in_hand_snaps_to_sites_and_turns_free`: A house in the player's hand snaps to the plot beside a house - one still being built too - while it is turned the row's way; turned away, it goes where it is put; turned back, it snaps again (the owner, 2026-11-20).
- `removing_an_untouched_site_leaves_no_footprint`: A site removed before anyone worked on it leaves the ground as it was: no bare footprint (the owner, 2026-11-20: a yard placed and removed at once left one); a building that stood leaves trodden earth.
- `a_foresters_site_is_built_first`: A forester's hut is built before any other site, however far (the owner, 2026-11-20: "woodcutters should always be built first").
- `a_hay_cutter_mows_hay_for_the_horses`: A hay cutter's mowers cut the open grass round it while the horses want more hay than the stores hold, and the hay is carried to the stores (the owner, 2026-11-20: hay is a key chain, and farms alone made too little).
- `foresters_keep_to_their_own_area`: Two foresters' huts 500 px apart, in one forest: each fells and chops round its own hut, never in the other's area (the trunks lying there).
- `planted_trees_are_left_till_full_grown`: A planted tree is left till it is full-grown, however short of wood; one where a house is placed is felled for it.
- `foresters_fell_two_days_then_plant_one`: A forester's hut fells for FELL_DAYS days, setting no saplings, then spends a day planting round the spots felled - felling again that day only once the last of them is planted (since 2026-11-28: before, its foresters stood at the door for the rest of it).
- `foresters_fell_again_once_the_planting_is_done`: A planting day ends when the last felled spot is planted: with wood still wanted the foresters fell again. (Till 2026-11-28 they stood at the hut's door for the rest of the day: `planting` stayed set, and there was nothing to plant.)
- `hunters_with_no_game_in_reach_do_not_stand_at_the_door`: Hunters with no game within reach are free hands for a while - at a site, a load, the fire - and the lodge says why. (Till 2026-11-28 they stood at its door, looking again every minute, the lodge "at work".)
- `a_felled_tree_goes_whole`: A felled tree goes whole: the axe lands near the edge of the crown, but none of the crown is left standing.
- `houses_burn_a_quarter_more_in_winter`: In winter a lived-in house - a cottage or a town house alike - burns two and a half logs' worth a day from its own fuel (a quarter more since 2026-11-25): ten in four days, where it burnt eight.
- `households_keep_a_pantry`: Households carry food home to a pantry of a couple of days, and eat supper from it - while the stores have food to spare.
- `farms_sow_at_once`: A farm founded in the middle of spring sows at once - before its pen is fenced, and even with no wood in store for the posts - and harvests on time; and a farm in the forest sows its first spring, felling as it goes - the wood logged as the farm's, for its card.
- `miners_clear_the_horse_gin_first`: A new mine in the forest: its miners first fell the trees where the horse gin and its pen are to stand - wood for the village - and then dig.
- `horse_farms_deliver_horses_to_mines`: A horse farm clears its pen first, then breeds; each horse it can spare goes to a mine short of its pair and stays there.
- `a_neighbourhood_of_six_houses_without_a_market_gets_one`: Six houses or more out of every market's reach get a market of their own, however few people the town has; five do not (the owner, 2026-11-26: "an autobuild if market is not covering a house area").
- `villagers_set_up_market_stalls_one_by_one_among_the_houses`: A market is a single stall minded by one; the villagers set them up one by one, close among the houses - not in pairs side by side (the owner, 2026-11-25) - till every house has one in reach (2026-11-26).
- `nobody_teleports`: Nothing in the village teleports: from one tick to the next nobody - villager, child, fisher, farmer, miner - moves further than a quick step. (Someone going indoors, or coming out of a building, may appear at its door: that is a few pixels at most.)
- `raids_come_from_the_east_first`: The dead come from the east the first raids, then from the south or the north, and only then from any side.
- `on_a_walled_map_the_dead_come_by_its_ways_in`: On a walled map the dead come by its ways in: in the valley always from the east, the old road's side never; through the passes, the eastmost for the first raids, the next for those after, then any of them.
- `a_company_keeps_its_order`: A company keeps its order.
- `a_company_sent_somewhere_goes_there_first`: A company sent somewhere goes there (the owner, 2026-11-26: raiders on guard rode on after flyers over a lake instead): on guard, with one of the dead in its reach off to the side of the way, it marches to the point, its swordsmen keeping their places; there, on guard again, it goes out after it.
- `a_company_attacks_the_enemy_army_clicked`: A right click on one of the dead sends the picked companies against its army (the owner, 2026-12-02): the dead linked to it by gaps of ARMY_LINK or less, not one standing off to the side.
- `a_company_waits_for_its_stragglers`: A company keeps together (the owner, 2026-11-26): on the march, a soldier pulled 40 px back from their place hurries CATCH_UP faster while the company eases to STRAGGLE_PACE - back in place within 80 ticks (some 120 at the plain paces) - and once all are in, it marches at full pace.
- `companies_join_and_fill_again`: A swordsmen's and a bowmen's company out at two posts, joined: one company of both, the swordsmen in front and the bowmen behind, at the first one's post.
- `stationed_soldiers_camp_and_are_supplied`: A company standing out at its post pitches a field camp at nightfall; haulers keep it in food and water, which the soldiers live on - with none there, nor food at their garrison, they eat and drink from the town's stores; sent home, the camp is struck - its kitchen tent kept for some days for a company to move into, then taken down.
- `a_stand_in_defends_a_village_nobody_plays`: With the stand-in for the player on, a village nobody plays raises a garrison and its levy, and puts down its first raid.
- `farms_keep_two_spare_horses`: With no horse farm, a horse brought in goes to a farm while its pen has room for FARM_HORSES, walking there; beyond that, to the town hall.
- `flipped_buildings_stand_mirrored`: A building placed mirrored stands mirrored side to side - its barn, its door's surroundings, all on the other side.
- `the_dead_walk_the_last_of_the_way_to_a_town_grown_far_from_its_hall`: The dead hurry out of sight only far from every building, not just far from the hall (the owner, 2026-11-25: a raid "spawned directly in my settalment" - his houses stood 1,960 px from the hall, and the dead, still "far off", hurried up to them in a few game minutes).
- `a_fire_pit_is_built_of_stone`: A fire pit, a ring of stones, costs 5 stone and no wood (the owner, 2026-11-27); a site of one is built with the stone brought, and stone left on it carried back to a store - nothing leaves the count.
- `not_everyone_runs_for_the_stones_at_the_start`: A new town has no stone, and while the stores hold under STONE_KEEP a stone comes before any other odd job - but for a few at a time, not everyone (the owner, 2026-11-27: "make sure that not everyone runs for the stones in the beginning of the game").
- `a_raid_does_not_wait_for_its_stuck`: A raid whose stragglers are stuck - two on an island in a pond, where the dead's way leads nowhere - goes on without them: those ahead do not hold for them for good (the owner's save, 2026-11-26: two skeletons in a lake's corner held eight and a giant a whole day).
- `a_raids_hounds_hunt_about_it`: A raid's hounds hunt about it (the owner, 2026-12-01: "make the enemy hounds follow the skeletons, make them hunt around the army it follows"; till then they ran on ahead): on the march every hound keeps within HOUND_LEASH of the raid's middle - never on ahead to the town - going round it; its raid fallen, it runs free on to the town.
- `the_dead_count_every_tower_among_the_works`: Every tower and engine is one of the works the dead's way leads to and a raid halts short of: 100 px from one, the town is under 100 px off by their measure, not as far as the hall.
- `a_raid_gathers_out_of_bowshot_and_storms_together`: A raid comes on arrayed: spread across a broad front, halting short of the town - out of a tower's bowshot - till it is gathered, then storming together: the skeletons first, at their giant's pace, and the giant behind them - at the town's first building after the first of them and no more than 700 ticks later (to the nearest of the town, by the tide's measure, since 2026-11-29 - not to the hall's middle; and the giant behind, not with the first, since later that day: the owner's "high end units should not go first" and "the skeletons can keep the same speed as the giants stay with them while getting closer". Five ranks, the giant's own and RAID_AFTER ticks' walk are some 400 ticks at its pace). (Until 2026-11-25 the dead came in a file and were shot down a few at a time: the owner's "spread out, hold together, and try to engage together".)
- `the_next_raid_is_foretold`: The war panel's forecast: the next raid's day and the side it comes from - the east for the first ones, then the south or the north.
- `goods_are_carried_to_where_they_are_used`: Goods are carried to where they are used, never taken from afar: a fire pit burns only the logs brought to it, and a site is built only from the wood carried to it.
- `lightning_is_rare`: Lightning strikes the ground about once a year, no more.
- `thunder_follows_lightning`: A storm's flashes are followed by thunder, and lightning striking the ground by the crack of the strike - once, not thunder as well.
- `a_bucket_line_puts_out_a_fire_near_water`: A house struck by lightning catches fire.
- `a_fire_brigades_wagon_puts_out_a_fire`: A fire brigade's wagon puts a fire out with no water near and no bucket line (the owner, 2026-11-24): the BRIGADE_CREW nearest the brigade run there, the first drives the wagon - its horse in the shafts - to the burning house, the rest go on to it and throw water from it; the house stands, and the wagon and its horse go home.
- `the_nearest_fire_brigade_goes_however_far`: The nearest fire brigade goes to a fire however far (the owner, 2026-11-30: "not care about distance"; within BRIGADE_REACH till then - a save's coal mine 444 px from its brigade burnt down with nobody there): a house twice that from the only brigade, no water by it, is put out by the brigade's wagon and those nearest the brigade.
- `a_fire_brigade_gets_its_wagon_horse`: A fire brigade has its wagon's horse led in from a horse farm, and fed.
- `villagers_found_a_spinner_for_the_wool`: The villagers found a spinner once a sheep farm stands, there is wool to spin beyond what the coats keep, and people will have nothing warm by spring - the only way to yarn since the farmers spin no more (the owner, 2026-11-29).
- `villagers_found_a_fire_brigade_among_houses_out_of_reach`: The villagers found a fire brigade among houses that stand out of reach of every other, and no second one while those houses are in its reach.
- `nobody_works_in_a_burning_building`: Nobody works in a burning building: a mine's crew leaves it when it catches fire, and nothing more is dug while it burns.
- `a_forest_fire_burns_a_small_patch`: Lightning in a wood starts a forest fire that burns a small patch round the tree it struck, and dies out.
- `fields_go_on_past_a_path`: A path across a farm's land does not stop its field: the field goes on beyond it, the path left unsown.
- `a_smelter_makes_ingots_from_ore_and_coal`: A smelter makes iron ingots from iron ore, a unit of coal for each, the coal carried to it, in batches of SMELT_BATCH (owner, 2026-11-21); with no coal it makes none.
- `a_tannery_tans_hides_with_wood_into_leather`: A tannery tans hides into leather, three at a batch, a unit of wood (its bark) carried to it for each; with no wood it makes none.
- `a_charcoal_kiln_with_coal_left_is_emptied_and_lit_again`: A kiln with less than a load of coal left is emptied all the same and lit again.
- `a_charcoal_kiln_burns_wood_into_coal`: A charcoal burner fells wood and stacks it in the kiln; full, the kiln burns for days on its own - the burner free for other work - and leaves coal for the carts.
- `quarrymen_keep_their_own_places`: A stone quarry's quarrymen keep their own places (the owner, 2026-12-06: "have npc work on fixed sites"): each at the spot of their place among their workmates all day - two at the faces, one at the windlass, one at the banker - whichever way the quarry is turned or mirrored, and an upgraded quarry's crew too, its eight places all open; and it digs.
- `a_mines_ring_comes_round_as_it_digs`: A mine's card ring tells the truth: with one miner, it comes round to full just as a batch (MINE_BATCH units) comes up, and starts again (`Game::batch`); nothing comes up between batches.
- `a_workshops_ring_is_one_batch_for_all_its_workers`: A bakery's ring with three bakers (the owner, 2026-11-25, of a smithy: "after it is 100% does it sometimes start 80% then 20%" - each worker had a batch of their own, and the ring showed the furthest): one batch for them all, which never goes back but, as bread is made, from full to empty.
- `a_bakery_bakes_only_with_coal_and_a_mill_grinds_five_at_a_time`: The bakery's oven takes coal (the owner, 2026-12-01: "make bakery take flour + coal to make bread"): with flour and no coal its bakers bake nothing; once coal comes, a unit to each batch of three loaves.
- `a_mines_ring_fills_steadily_with_many_miners_over_days`: A mine's ring with four miners, over four days and nights, tools coming and wearing out (the owner, 2026-11-24: it jumped back and forth, and lost its place): every tick it is there, it never goes back and never moves more than a sliver - but when it comes round, at the very tick a whole batch comes up into the yard, from full to empty; it holds its place overnight; and the stone reaches the stores.
- `a_far_mine_gets_a_yard_and_a_house`: A mine far from any store gets a storage yard close by; and a workplace far out beyond the town gets a house beside it for its people. (A small yard until 2026-11-22, the owner: taken out, not worth having.)
- `far_food_gets_a_barn_and_a_far_workshop_a_yard`: Far from any store, those who bring in food get a barn beside them, and a workshop making anything else a storage yard: a barn keeps only food (the owner, 2026-11-22; the small barn and small yard, taken out the same day, before).
- `the_war_map_flags_breaches_kit_food_and_arrows`: The war map flags what wants the commander's hand: a broken wall section, a garrison raising soldiers without the kit for them, one with soldiers and no food, a tower low on arrows - and each flag goes once it is put right: the kit by bows in an armory, where its recruits fetch them.
- `villagers_have_bonuses_and_their_window_says_so`: What makes a villager faster or slower (the owner, 2026-12-03, in place of happiness): ale at the alehouse in the past three days, three kinds of food at home, the roof and hunger at work; in winter the coat, and the evening before by the fire pit, walking - each a line in their window.
- `an_inn_serves_the_houses_a_walk_away`: An inn serves the houses within TAVERN_WALK_SECS' walk of it, along the way there (`Game::walk_secs`), not those beyond; their drinkers go to it of an evening.
- `an_alehouse_seats_twenty_four_on_two_sides`: An alehouse seats 24 (the owner, 2026-12-02: 16 before, "2 sides of the buildign can be tables"): its tables before it and down the side its tower, wing or lean-to is not on - in every shape, mirrored or not, every seat and table on the yard it keeps, none on the building.
- `a_tiled_household_grinds_more`: A household with tiles and ale works faster (ROOF_PACE, ALE_PACE): a mill grinds more.
- `a_mill_grinds_with_the_barns_full`: A mill beside a barn of grain keeps its millers with every store full (the owner, 2026-12-01: "If i dont priorityze the building they dont work in it", 2,830 food in storage): the room for flour counts what taking the barn's grain frees.
- `houses_are_reroofed_from_spare_stone`: House tiers (the owner, 2026-12-03: a flat price): with stone to spare the villagers put a shingled roof on the houses for ROOF_STONE each - carried there, a roofer's work - and the house is drawn again under it, a tier up; a town house takes twice that.
- `a_building_burnt_down_is_marked_out_again`: A building burnt down is marked out again as it stood - the same kind, place and way round, past its lock - once the dead have gone from the town, not while they are near (the owner, 2026-11-26).
- `an_arrowsmith_and_a_weaponsmith_by_summer`: Arms by summer (the owner, 2026-11-26): left to the villagers, with no garrison to arm, the first arrowsmith is marked before summer's 5th day, and within summer a weaponsmith - its stone quarry, coal mine, iron mine and smelter first, each standing before the next is marked (the owner, 2026-11-29), so that it is unlocked by then. (By the end of summer's 7th day till 2026-11-30, when the iron mine wanted a coal mine only marked; the iron mine's 40 stone, the owner's, has it built a day later.) With the raids on: no day waited for since 2026-12-01 (the owner: "no building should be locked to a timestamp"; the iron mine waited for autumn and the weaponsmith for the first wave from 2026-11-27, and this ran with the raids off).
- `the_villagers_iron_goes_step_by_step`: With the raids on the villagers' iron goes step by step as the player's does, with no day to wait for (the owner, 2026-11-29): the iron mine marked only once a coal mine stands, the weaponsmith once a smelter does - and by summer's 7th day the fletcher and the woodwright are marked.
- `the_first_clay_pit_stands_by_the_sixth_day_of_spring`: The villagers' first clay pit stands by the sixth day of spring, in a town started as a new game starts (the owner, 2026-11-26).
- `bricks_are_started_by_an_iron_mine_and_by_summer`: Bricks come early (the owner, 2026-11-26).
- `a_clay_pit_stands_by_water`: A clay pit stands by water again (the owner, 2026-11-30: the villagers had dug one among the farms): water within CLAY_WATER of it, for the player and the villagers alike.
- `a_clay_pit_and_a_tile_kiln_roof_a_house_in_tiles`: Tiles: a clay pit stands only by water; it digs clay, and the tile kiln fires it with wood into the roof tiles a shingled house earning its tiles waits for - carried there and laid, the house a tier up under tiles.
- `a_mushroom_farm_grows_forage_from_wood_in_winter`: A mushroom farm grows forage on wood in winter too, when the woods give nothing (the owner, 2026-12-02): MUSHROOM_WOOD wood into MUSHROOM_FOOD forage a batch, about MUSHROOM_BATCHES batches a day for its growers (fewer in the short winter days, as all work follows the light) - while the town is short of food.
- `walls_are_built_into_the_evening`: A wall's builders work on past the evening, two hours (WALL_OVERTIME), while a house's stop (the owner, 2026-11-26).
- `a_right_click_sets_the_open_garrisons_rally_point`: With a garrison's card open, a right click on the map sets its rally point there; a right drag still moves the view, and with a building in hand a right click only puts it away (the owner, 2026-11-26).
- `a_narrow_pass_is_walled_off`: A pass through the mountains narrower than WALL_MIN_LEN is walled off by a wall from face to face, sealed into the rock at both ends (the owner, 2026-11-25: "how can a wall be too short?").
- `walls_shut_the_way_and_gatehouses_open_it`: A wall laid from point to point - straight or bent through the point it was dragged to - shuts the way with no gap, at any angle; its sections own each pixel once; a gatehouse cut into it opens the way again.
- `a_wall_across_a_road_gets_a_gatehouse`: Where a road crosses a wall, a gatehouse goes in by itself, facing across the wall; a road running along under it gets none.
- `a_wall_seals_against_the_mountain`: A wall's end near a mountainside is carried into the rock, the pocket between filled: the way round its end is shut.
- `a_wall_section_goes_alone`: A section burnt or pulled down takes only its own pixels: the sections either side stay whole, and the way opens only in the gap.
- `wall_placement_rules_and_joins`: Any layout is allowed (the owner, 2026-11-25; refused until then): over a house - left standing, the wall either side of it - across wide water, short, bent sharply; a second wall started near the first's end joins it exactly.
- `a_gatehouse_is_stone_with_a_stone_at_each_corner`: A gatehouse is stone (the owner, 2026-11-30: "make the gate house in stone and not wood, visually i mean, add corner stones or protruding corners like the tower has"): every pixel of one built is the stone wall's or the way through - so the dead still take it for the wall - and a corner stone stands out past each corner, beyond both its sides.
- `stairs_come_down_alone_and_the_wall_stays`: Stairs onto a wall come down alone (the owner, 2026-11-30: "allow the destruction of ramparts up onto the wall during construction and after"): Clear on wall stairs, the wall going up and again built, takes them and nothing else - even from a step that lies against the wall's face; the wall keeps every section.
- `a_moat_follows_its_wall_with_a_gap_at_the_gatehouse`: A moat dug along a wall lies outside it, its length, with a gap before each gatehouse; it shuts the ground it lies on.
- `a_gatehouse_cut_in_later_opens_its_moat`: A gatehouse cut into a wall whose moat is dug already: the moat gets its gap before it, as one dug after, and the way out of it is open.
- `the_living_wade_a_moat_slowly`: The living wade a moat, slowly (the owner, 2026-11-30: "make the moats thicker like 50% thicker, make it so normal soldiers, and npcs can walk across moats slowly"): one dug with no gap is 12 px of water, the ways of villagers and soldiers lead across it - each of its cells dearer than grass - the dead still pay COST_CLIMB there, and its water is walked at MOAT_WADE_PACE.
- `a_wall_is_drawn_out_and_bent_by_its_marker`: The wall tool, driven as a player would: press where it starts, drag to where it ends and let go; drag the diamond halfway along - it becomes a point of the wall, a square - to bend it; press Enter: one wall, rounded at that point.
- `a_wall_is_drawn_out_in_lengths_and_built_at_once`: A wall drawn out length after length (the owner, 2026-11-22): the first by a drag, each next by a click where it ends, the wall following the cursor in between; a joint dragged takes both its lengths along; and nothing is laid until a right click builds all of it.
- `no_next_length_is_offered_on_a_wall_being_drawn`: With the cursor on a length already drawn out (the owner, 2026-11-23), as on one of its markers, no next length is offered and a click ends none there: only off the wall is the next length drawn on to the cursor.
- `the_dead_coming_raises_a_notice_that_can_be_dismissed`: A notice under the top bar when the dead set out, saying from where; its X dismisses it (the owner, 2026-11-20).
- `a_figure_is_typed_in`: A figure typed (here the town's population cap): its digits typed, Enter sets it, and the digits do not change the game's speed while typed (the owner, 2026-11-20: an input field to type in, as well as - and +).
- `the_wheel_zooms_and_f_flips`: With a building in hand the wheel only zooms; F flips it front to back - a point ahead of its middle is as far behind it, the door on the other side, a house's too - and a second F flips it back; there is no R; and Q/E turn it at TURN_SPEED, about a quarter turn a second.
- `zooming_out_keeps_the_pixels`: Zooming out keeps as many pixels as the screen has: the frame's pixels shrink first - 4, 2, then 1 screen pixel - and only then does each stand for more of the world; each step shows twice the world across, the spot under the mouse stays under it, and a change of the finest allowed keeps the step.
- `every_good_has_one_place_in_the_top_bar`: The top bar: every good is in exactly one place - on its own (the basics), in the food, in the arms, or among the other goods.
- `no_cheer_when_a_building_is_finished`: No cheer is heard when a building is finished (the owner, 2026-11-20: "the cheering when finishing needs to stop"): two houses built, no cheer.
- `wall_ends_are_remembered_for_snapping`: The ends of every wall laid, as clicked, are remembered for the wall tool to snap to - each once, however many walls meet there.
- `at_a_stone_wall_a_skeleton_climbs_it_where_it_stands`: A stone wall sealed into the rock at both ends with no gatehouse shuts the way for the living; the dead still have a way to it.
- `a_wall_going_up_is_torn_down_and_a_burnt_gatehouse_raised_again`: A wall going up: the road runs on through its gatehouse's site from the first; a skeleton tears a section down that is still going up, a blow a quarter of a giant's; a gatehouse burnt out is a gap, open, and the builders raise it again (the owner, 2026-11-23).
- `a_wall_pulled_down_moves_its_ends`: A wall pulled down section by section: the remembered point at its end moves to the end of what is left, a shared point stays while the other wall stands there, and a wall with nothing left is forgotten - a new one drawn there does not join it.
- `a_product_switched_off_is_not_made`: A workshop's product switched off on its card is not made there: a carpenter told not to make barrels makes something else, or nothing.
- `a_carpenter_makes_its_order_then_goes_back_to_the_town`: A carpenter's order (`Command::MakeOrder`) is made whatever the town wants, one of each ordered good in turn, each order counting down; with all made, it is back to what the town wants.
- `smoke_rises_from_the_chimney`: Smoke rises from a building's own chimney: on a cottage of any shape, mirrored or not, the point it rises from is a chimney pixel.
- `a_miner_drives_the_mines_own_horse_cart`: A mine keeps its own horse cart and a third horse: once a load waits, its first miner drives it to the nearest store with room and brings the cart back to the mine, its horse to the pen - and haulers leave it alone while its yard has room (`a_full_mine_is_fetched_from_by_the_haulers`).
- `a_full_mine_is_fetched_from_by_the_haulers`: A full mine is fetched from (2026-11-24): its own horse cart out and its yard full, the carriers - the haulers, or free hands - take its stone away; before, it stood full till the cart came back and a miner happened to be at work to drive it, its crew carrying a load or two by hand.
- `work_yard_spots_and_legs_are_open`: A workshop's work yard (smithy, weaponsmith, smelter, carpenter, leatherworker): every work spot stands on open ground of the yard, and every leg of the round - and from the door to the first spot - is a straight walk on open ground, mirrored or not, at every turn. A stone quarry's fixed places (since 2026-12-06) stand on open ground or its pit, each reached from the door, with no round between them.
- `smiths_walk_their_round_of_the_work_yard`: Two smiths at a smithy walk their round of the work yard - each to at least three spots, never jumping, never at the same spot at once - and the tools are made as before.
- `companies_are_hired_and_ordered_from_their_panels`: The army's interface, driven as a player would: a click on a swordsmen's garrison opens its panel; `-` and `+` set the size five at a time, never under five nor over what it houses; `HIRE` raises the company and picks it out.
- `companies_are_boxed_moved_and_drawn_out_together`: Companies picked by a box drawn round them with the left button, Shift adding and Ctrl dropping one by a click (the owner, 2026-11-26); a right click moves them as they stand, a right drag draws them out along one line, shared out by their sizes, each on the stretch nearest it - and each soldier stands where the line drawn out showed it would.
- `the_war_panel_finds_rehires_and_disbands`: The war panel's list of companies (the chamber of war's until 2026-11-26, the building dropped): a click on a company's name finds it - the view taken to it, the company picked out; `REHIRE` on one that has lost soldiers fills it back to its size; `DISBAND` asks, and on a second click the company is gone and its soldiers are villagers again.
- `soldiers_are_not_lost_among_houses`: Soldiers are not lost among houses: a company in wide ranks marched through a crowded village to a point beyond it, then to a point in its midst and back out, has every soldier in their place each time, none standing on a building or in a kitchen garden.
- `farms_all_stand_alike`: Every farm stands the same way (the owner, 2026-11-25): its silo at its side, its shed behind the barn - placed by hand or by the villagers.
- `soldiers_take_the_stairs_onto_the_wall`: A company moved onto a wall goes up it by a stair and stands on the walkway round where it was sent, the swordsmen on the outer half and the bowmen on the inner: every step a walked one, no longer than their pace, the faces crossed only at a stair, nobody on the wall but by it.
- `a_turned_flight_on_a_slanted_wall_and_one_with_the_wall_down_at_its_foot`: A flight turned to rise toward the wall's start, on a wall that slants: up it and down it again step by step, nobody jumping. And with the wall broken under a flight's foot - its head standing - the company still goes up by it
- `wall_stairs_are_the_way_up_a_wall`: Wall stairs (the owner, 2026-12-07; ramparts since 2026-11-29): the way up a wall, set onto it by the player - only on a wall, clear of its ends and of the stairs it has, a flight of stone steps lying along its inner face, rising toward the wall's end or, turned, its start. A wall is laid with none: no company can be sent up it till wall stairs stand; then it goes up by them - from their foot along the flight to its head, over the face nowhere else - and comes down the same way, no step longer than their pace. Pulled down, their stair is the wall's no more; and the wall's section pulled down takes the stairs on it along.
- `villagers_build_the_wall_stairs`: Wall stairs marked out are built by the villagers, of stone from the stores, as any site is (of 10 wood till 2026-12-07).
- `up_on_the_wall_out_of_reach`: Up on the wall, the soldiers are out of reach of the dead below: one held at the foot of the outer face, within a blow of a swordsman, strikes nobody in 600 ticks.
- `soldiers_on_foot_go_by_the_gatehouse`: Soldiers on foot do not cross a wall: a company sent to a point beyond it goes round by the gatehouse, and gets there.
- `a_company_makes_camp_at_nightfall`: A company out at its post: at nightfall its soldiers pitch a camp behind the line - a tent for every two in rings facing their fires, a kitchen tent and a wood pile, every piece of it up (no tent's door on a fire) - and by night all but the watch are asleep in the tents; at dawn they are back in the line.
- `soldiers_find_their_way_round_and_keep_to_their_side`: Soldiers find their way round, near or far, and take up their places on their company's own side (the owner, 2026-11-22: by a river, a soldier whose place fell across the water stood at the bank for good, the bridge out of reach of the short search for a way round).
- `a_camp_goes_to_a_clearing_or_fells_its_trees`: Behind a company posted at the edge of a wood the camp goes to a clearing near by, if there is one.
- `a_camp_is_never_in_an_animal_pen`: A camp is never pitched in an animal farm's pen (the owner, 2026-11-21): with a sheep farm's pen just where the camp would go, the camp goes elsewhere, no piece in the pen and its ring clear of the farm's ground.
- `a_camp_left_behind_is_brought_no_meals`: A camp left behind is brought nothing more (the owner, 2026-12-06: villagers ran to and fro between an old kitchen tent and a barn): the company marched off and camped anew, the old kitchen tent is emptied and taken down.
- `a_camp_kept_is_neither_drawn_on_nor_filled`: Nor is a camp left behind and kept, no other pitched, drawn on by the town (the owner's save, 2026-12-06): a day on, with a barn by it, it holds what it held.
- `a_camp_tent_brought_down_is_pitched_again`: A camp's kitchen tent brought down is its camp's no more: a house put up after it, taking its number, is not the camp's kitchen, and the company pitches a kitchen tent again.
- `a_camp_is_struck_before_the_company_moves`: A company in camp, moved, strikes its tents and puts out its fires before it leaves its post.
- `a_tent_is_struck_from_beside_a_spot_that_cannot_be_stood_on`: A tent whose standing spot cannot be stepped onto - a post driven in there - is struck from beside it, and the company moves off. (Until 2026-11-24 a soldier sliding to and fro before such a spot, moving at every tick and no nearer, never began: the owner's bowmen were held at their camp for days by their last tent.)
- `on_a_wall_the_camp_is_on_the_inside`: A company posted on a wall comes down at night and camps on the wall's inside, never on the dead's side.
- `a_camp_that_stays_grows_and_rots_when_left`: A camp that stays grows: a fence on its third day, watchtowers on its fifth, and crates and barrels a couple a day, up to a dozen - a company of CAMP_SMALL (20) soldiers' or more.
- `a_small_companys_camp_grows_nothing`: A company of fewer than CAMP_SMALL (20) soldiers camps in tents round a fire, with its kitchen tent and wood pile, and nothing grows round it (the owner, 2026-12-06): past its fifth day no fence, no watchtowers, no clutter.
- `a_tower_has_its_own_crew`: A tower staffed from its panel raises a crew of TOWER_ARCHERS bowmen of its own (ten since 2026-11-25, four before), who stand up on it and shoot further than from the ground; they take no orders but to be disbanded, and then are let go.
- `a_tower_shoots_at_once_and_trains_as_it_is_staffed`: A tower's bowmen loose at once when the dead come into reach - all together, then each on their own beat - and the tower trains as it is staffed: after TOWER_TRAIN_TICKS (a year) its arrows hit TRAIN_MOST harder (the owner, 2026-11-30).
- `a_towers_training_goes_with_its_crew`: A tower's training is its own crew's (the owner, 2026-12-01: "if you remove staff from arrow tower then that tower will lose that training level, if completely emypty all training is lost, if 1 stay max training will be 10% if it was 100% when fully staffed"): trained to the full with all ten, cut to one it keeps a tenth; ten again, it is no more than that at first; let go, none; guards up on it add nothing.
- `a_towers_kills_are_counted_to_it`: What a tower's crew fells is counted to the tower, a day at a time as a workplace's goods (the owner, 2026-11-30: its kills charted on its panel): so far today, then into its record of the year at dawn.
- `a_gatehouse_is_of_stone`: A gatehouse is of stone, as its wall (the owner, 2026-11-29: "the wall gate needs to be stone"; of timber till then): it costs 30 stone and no wood, and what stands of it round the passage is the wall's own masonry and flagstones - no stake, plank or post.
- `a_tower_stands_on_a_wall`: A tower set down by a wall goes onto it: over its middle, its door on the inside.
- `beside_a_tower_soldiers_stay_up_on_the_wall`: Beside a tower on a wall the walkway holds: a company posted there goes up by the stair once, and every one of it stays up at their place. (At the tower's side a box of logs lies on the walkway, and the edge it is drawn with is neither wall nor inside the tower: a soldier whose place lay on it or beyond it fell off at that step, walked back to the stair and went up again, for ever - three bowmen of sixty in the owner's town, 2026-11-29.)
- `wall_bowmen_run_for_arrows_close_by_with_the_way_clear`: Bowmen up on a wall out of arrows in a fight (the owner, 2026-12-02: "1.5 bow ranges, closest win ... and enemy is not in the way"): with one of the dead at the door of an arrow supply close behind the wall, they hold their places - and do not go to their garrison, out of ARROW_RUN, either; with the dead out beyond the wall instead, they come down, fill their quivers there and go back up.
- `a_tower_and_a_ballista_go_onto_a_wall_not_yet_built`: A tower - and a ballista, which stands on a tower's structure (the owner, 2026-11-22) - goes onto a wall still to be built as onto one that stands ("SOMETHING IS IN THE WAY" until then): the trench under it cut away, the wall knowing it; never onto a moat being dug.
- `piles_show_the_stock`: Stock you can see: a mill's bay shows its grain sacks and flour sacks as it holds them (no more than the bay has room for), a warehouse's crates as full as it is; and every pile lies on the building or just before it, in every layout, mirrored or not, at every turn.
- `breeders_go_round_by_the_pen_gate`: The breeders walk their round of the horse farm: out before the door, round the stable and in by the gate in the pen's fence to a bale and a horse, and back out to the trough - never over the fence, never jumping.
- `a_dock_smokehouse_stands_on_the_bank`: A dock may have a smokehouse on the bank beside its hut - on dry ground only: where it would stand in the water, that layout is refused and the plain dock chosen.
- `woodcutters_ease_off_around_the_wood_target`: The town plan: woodcutters all work while the town is short of wood, all but one are let go above one and a half times the target, and the last once there is twice the target; those let go are free hands.
- `a_min_target_puts_the_makers_back_to_work`: The player's minimum target of a good (the statistics, the owner, 2026-12-01): with twice the plan's wood and food to spare the foresters and the foragers are let go; a minimum target of wood over what the town holds, and of wild food, fills their places again.
- `plan_shares_move_together_and_share_out_the_hands`: The town plan's shares: moving one moves the others, the whole always 100; and short of hands, the places wanted are filled by the shares.
- `raising_a_share_moves_workers_to_it`: Short of hands, raising wood's share of the plan moves workers from the forager to the woodcutters: in the forecast at once, then in the town.
- `a_war_focus_raises_the_aims_for_what_arms_take`: At war, the arms the garrisons still want raise the town plan's aims for what they are made of: wood, iron, coal - and the ore to smelt the iron.
- `a_smithy_is_built_of_bricks_fired_for_it`: A smithy is built of bricks (the owner, 2026-11-25): none can be placed before a brick kiln stands; its site, with wood to spare and no bricks in store, waits for them, the kiln fires them for it - with no roof wanting any - the haulers carry them over, and it is built with its 10.
- `villagers_found_another_workshop_the_plan_is_short_of`: A weaponsmith with every place filled that stays short of the arms the garrison wants: the villagers found a second, while there are free hands.
- `a_giant_breaks_through_a_wall_raised_again_once_it_is_gone`: A giant does not climb a wall: it clubs a section down and walks through the gap.
- `giants_come_by_the_field_from_the_second_year`: No giant comes in the first year (its two raids since 2026-11-26, a raid every 6 days: the chance from the fourth raid never comes up); from the second year each raid brings what the field is short of the year's giants (`giants_wanted`), none while it holds them.
- `swords_and_arrows_bring_a_giant_down`: Every weapon hurts a giant: swordsmen and bowmen called out against one bring it down.
- `workers_living_by_each_others_work_swap`: The nearer worker takes over: woodcutters living by each other's hut, across the village, swap huts at midnight - each walk shorter, and the whole walked less.
- `a_staffed_ballista_brings_down_a_giant_from_afar`: A ballista staffed with its own crew of two, bolts in its store: the first harm to a giant walking in is a bolt's, struck beyond a tower bow's reach, and the giant is brought down.
- `a_company_posted_by_a_ballista_works_it`: A company posted by a ballista with no crew of its own works it - two of its men, swordsmen when it has no bowmen - and looses its bolts at a giant coming in.
- `a_machine_holding_less_than_a_load_is_restocked`: A mage tower holds fewer rune stones than a hauler's load, a thunder mortar fewer shells: they are brought what they have room for all the same.
- `soldiers_and_horses_outlive_their_building`: A garrison pulled down leaves its soldiers villagers, and a horse farm's horses are led off to where they are kept.
- `a_company_posted_by_a_mage_tower_casts_nothing`: A mage tower is its own mage's alone: a company posted by one without works nothing there, up on it or beside it, and it casts at none of the dead in reach (magic-plan.md).
- `an_arrowsmith_makes_bolts_for_a_ballista`: An arrowsmith with a ballista to keep makes bolts - wood carried to it, iron from the stores - and the haulers carry them to the ballista.
- `woodcutters_drive_their_logs_in_a_timber_wagon`: A woodcutter's hut with a horse keeps a timber wagon: its woodcutters stack the logs at the hut, and once a wagon load is there one of them drives it to a store and back.
- `a_felled_tree_lies_until_it_is_chopped_up`: A forester's felled tree lies on the ground, its crown gone, until the same forester has chopped it up there - as long again as felling it - and only then is there wood; then it is gone from the map.
- `tower_and_ballista_crews_are_fed`: A tower's and a ballista's own crews eat from their store, which the haulers keep in meals: a week on, neither crew has starved.
- `a_group_in_the_forest_fells_trees_to_camp`: A group on the road at dusk, deep in a forest with no clearing near: at dark it camps where the trees are fewest, its grown-ups fell those trees first, and in the morning the logs the fire did not take are left lying where it camped.
- `a_group_at_dusk_camps_in_a_clearing_it_finds`: With a clearing beside the road ahead, a group at dusk finds it and camps there: nothing to fell, nothing left lying.
- `the_sim_notes_what_there_is_to_hear`: The sim notes what there is to hear (`Game::sounds`): a raid's horn, heard everywhere; bows loosed and arrows striking where the fight is; the dead falling.
- `bakers_take_bread_home`: Of an evening a baker leaving the bakery with bread there, while the home pantry has room and the stores food to spare, carries a load of it home - walking, not set down there - and it goes into the pantry.
- `a_site_in_the_forest_is_cleared_before_it_is_built`: A building marked in the forest keeps its trees: its builders fell them first - clearance - the logs left on the site; nothing goes up till the site is clear; then it is built, no crown over it.
- `the_war_is_calm_then_a_threat_then_a_battle`: The war as the music hears it: calm with none of the dead about, a threat while they are on the map far off, a battle once one is close to a building.
- `chain_ore_to_iron_to_weapons`: Ore and coal -> iron ingots (smelter) -> swords (weaponsmith).
- `chain_grain_to_flour_to_bread`: Grain -> flour (mill) -> bread (bakery).
- `chain_hides_to_leather_to_armour`: Hides and wood -> leather (tannery) -> leather armour (leatherworker), for a bowmen's garrison.
- `chain_hay_and_horses_to_horse_carts`: A horse farm and a hay cutter -> a horse at the logistics center, fed -> its haulers out with horse carts.
- `the_player_caps_a_workplace`: The player caps how many work at a workplace (the - and + on its card): those over the cap are let go, the cap lifted lets the plan's number back.
- `a_villager_says_what_they_do_and_why`: A villager clicked on says what they do and why (owner, 2026-11-20): free hands with a site to build say they build it, as the nearest site needing hands; with nothing to do, they say why - no site, no load, and the wood and stone the town wants already in store.
- `full_stores_get_a_new_store`: Stores full of wood, and logs waiting at the forester's hut with no room for them: the villagers mark out a new store that keeps wood (a barn holds the most of it) by the hut (owner, 2026-11-20: "if there are no empty places, new storage is needed").
- `free_hands_walk_to_trees_out_of_the_halls_reach`: Free hands at the hall with no tree in its reach, and wood wanted: they walk to a forester's hut with trees in reach and fell there - no cap on how many (owner, 2026-11-20: "why do they not cut ... cutting down trees if needed").
- `a_villager_who_has_not_eaten_for_days_starves`: A villager who cannot get to food starves like the rest, though the stores are full (owner, 2026-11-21: stuck on a mountainside, they lived on for ever, as hunger was counted only at a store): the days gone by without a supper count wherever they are.
- `the_food_outlook_reckons_against_winter`: Whether the food sees the town through winter (owner, 2026-11-21): the stores and the pantries against a meal a day for everyone, less what the food makers made a day on the winter days gone by - none before the first winter; more made than eaten, it never runs out.
- `a_placed_building_keeps_its_blueprints_layout`: A building the player places is built as its blueprint showed it (the owner, 2026-11-21: a brewery's blueprint changed size as it was moved): the first layout, though the ground would suit another better; villagers founding one still fit it to the ground.
- `a_barn_keeps_food_and_a_yard_the_rest`: A barn keeps food and its makings - what is eaten and drunk, what that is made of, hay, and the barrels food is kept in - and nothing else; a yard whatever a barn does not; no good fits in both, and each has a place (the owner, 2026-11-22: "it should only store food to make it distinct from the yard storage").
- `only_haulers_take_horse_carts`: Horse carts are the haulers': anyone else carrying a load on from a hauler's center - here the jobless, the center's own places closed - takes a hand cart, never a horse cart, though horse carts and fed horses stand there (the owner, 2026-11-22; until then they drove off with one).
- `yards_and_barns_hold_one_total_shared_by_their_goods`: A yard and a barn hold one total, one to an item, shared by every good in them (the owner, 2026-11-21: a yard's capacity read 75/15,320): a yard YARD_HOLDS - all of it wood if it holds nothing else, half for each of two goods - a barn BARN_HOLDS; carts in a few slots of their own, outside the total.
- `goods_flow_a_day_and_its_trend`: The goods table's production and consumption (owner, 2026-11-21): what came in and was used a day over the last FLOW_DAYS days, and which way it goes - the latest half of those days against the half before.
- `a_smith_makes_its_order`: A weaponsmith's and an arrowsmith's take orders as a carpenter's does (owner, 2026-11-21): made whatever the garrisons want, one of each ordered good in turn, each counting down; a carpenter's good is not made there.
- `a_leatherworker_makes_its_order`: A leatherworker's takes orders as a smith's does (the owner, 2026-12-16): with no garrison wanting armour it makes the armour ordered, the order counting down to none.
- `a_garrison_raises_companies_of_up_to_sixty_each`: A garrison raises companies of up to GARRISON_SIZE each, however many it has already (the owner, 2026-11-24: "I want to set 60"; from 2026-11-21 it raised no more than it housed, sixty in all): a thirteenth company of five is hired as the first was, and one asked for at a hundred is sixty.
- `a_disbanded_company_hands_in_all_its_gear`: A disbanded company hands in all its gear (owner, 2026-11-21): the kit and the armour worn into its garrison; what that has no room for into an armory; with none, into the garrison all the same, over its room.
- `free_hands_pave_the_busiest_path_with_the_days_road_stone`: Free hands pave the busiest worn path with the day's road stone, PAVE_PX pixels a stone, no more stone a day than its paving yard sets; a stone road is walked at PAVED_PACE, and a yard set to 0 lays none.
- `soldiers_better_their_kit_from_a_store_close_by`: Soldiers better their kit from a store close by, while none of the dead are near (owner, 2026-11-22): swordsmen posted by an armory walk over for its mail - one in leather hands that in - and a tower's crew for leather and for iron-headed arrows in place of their wooden ones.
- `a_hauler_goes_by_the_most_industry_away_from_other_haulers`: Villagers found a hauler where the most industry jobs are, never within LOGISTICS_SPACING of another hauler, and none at all where every spot is that close (the owner, 2026-11-22: six went up a building apart).
- `a_hauler_goes_beside_a_road`: A hauler goes with a side along a road where it can (the owner, 2026-11-24): by the same workshops, a worn road running past them, it is set down with a side on the road.
- `villagers_build_only_inside_the_build_area`: The villagers mark out buildings of their own only inside a town planner's build area (the owner, 2026-11-23: they built across the world and beyond the walls; since 2026-11-27 the hall has none): with it drawn in to a tenth, nothing of theirs stands further out; with it at nothing, or with no planner, they build nothing at all.
- `a_town_planner_takes_the_zones_it_is_given`: A town planner has a build area of its own, a clerk, and zones: the planners take turns at each zone as often as their weights say, and a building of a zone goes only to the area of the one whose turn it is.
- `a_planner_plans_nothing_a_long_walk_away`: The villagers mark out nothing more than PLAN_WALK of a planner's radii away on foot (the owner, 2026-11-30): a spot just across a long strip of water, inside the ring but a walk right round it, is refused; round a short one, a bend, it is not; and on the planner's own side it is.
- `tools_are_carried_to_the_forester_and_worn_out_there`: Tools are kept at the workplace that uses them (the owner, 2026-11-23): carried from the stores to a forester's, TOOLS_PER_JOB a place; the work there goes faster for them; and each wears out with work there, not in the store.
- `a_workshops_tools_make_it_work_faster`: Tools at the workshops (the owner, 2026-11-30): at the black powder maker's, cannon maker's, bomb forge, carpenter's, arrowsmith's, weaponsmith's, woodwright's, smelter and brick kiln a tool for every place makes the work WORKSHOP_TOOL_BOOST faster - a brick kiln with its tools carried to it makes its first 20 sooner than one without.
- `a_bakery_fetches_a_days_flour_with_its_own_cart`: A workshop keeps a day's work of what it works on (the owner, 2026-11-23), and its own workers fetch it with the workshop's hand cart: a cart's worth at a time, the cart brought back and parked.
- `scarce_iron_goes_to_tools_first_and_smiths_do_not_multiply`: Scarce iron goes to tools first, and the smiths do not multiply on it (the owner, 2026-11-23; `dokumentation/smiths-plan.md`, phase 2).
- `made_goods_wait_on_the_shelf_while_no_store_has_room`: With every store full of what a workshop made, it waits on the shelf - none is carried to the hall and lost (the owner, 2026-11-23).
- `the_dead_spread_out_and_wear_a_wide_way`: The dead spread out (the owner, 2026-11-23: so the player sees how many are coming): sixteen risen on one spot walk in on the town hall apart from one another, a band wide; and their steps wear the ground where they went, a band of it, not a line.
- `a_giant_tramples_the_trees_in_its_way`: A giant tramples every tree in its way (the owner, 2026-11-23): walking in through a band of forest it leaves a cut - each tree whose crown came within GIANT_TRAMPLE of its feet down, its trunk lying - while the trees off its way stand.
- `a_company_moves_back_into_its_old_camp`: A company that comes back near a camp it left moves into it again (the owner, 2026-11-23): the same kitchen tent, what it held still in it, the tents pitched again where they stood.
- `villagers_fetch_spare_bows_and_arrows`: Villagers take up bows (the owner, 2026-11-23): with bows to spare - more than the garrisons' reserve wants, and the town hall's (ten for a company of its bowmen, since 2026-12-07) - grown villagers each fetch one and VILLAGER_ARROWS arrows from the armory, a sheaf arming two; with none to spare, the garrison's reserve wanting them all, they take none.
- `a_villager_shoots_the_dead_then_goes_on`: A villager with a bow stands and shoots at one of the dead within BOW_RANGE till it is down, then goes on; out of arrows with the dead still coming, runs for shelter as anyone does; and with arrows left but one of the dead come within VILLAGER_RUN, runs too (the owner, 2026-11-23) - and is not struck down where they stood.
- `an_arrowsmith_arms_the_villagers`: Bows made for the villagers (the owner, 2026-11-23: after the garrisons): with no garrison wanting any, an arrowsmith's makes a bow for every grown villager and wooden arrows for them (no iron in store), and they fetch them from its shelf.
- `a_villagers_own_bow_goes_with_them`: A villager with a bow of their own is raised a bowman with it, though no store has one; raised a swordsman, hands it in; and a bowman let go keeps the bow and a villager's arrows (the owner, 2026-12-03).
- `wooden_arrows_are_given_iron_heads`: An arrowsmith with iron makes no wooden arrows, swords wanted or not, and gives those in store iron heads, with no fresh wood (the owner, 2026-12-03).
- `villagers_change_wooden_arrows_for_iron`: A villager with wooden arrows changes them for iron-headed ones at a store that has them; the wooden ones stay there (the owner, 2026-12-03).
- `a_wall_crosses_a_river_but_not_wider_water`: A wall crosses a river up to WALL_WATER_SPAN wide (the owner, 2026-11-23), standing in it; wider water and the sea it leaves out.
- `one_strayed_onto_a_mountain_walks_off_it`: One strayed onto a mountain walks off it.
- `a_foresters_hut_by_a_planner_stands_out_of_its_town`: A forester's hut (or any hut of the country trades) the villagers found about a town planner stands out of its town, never beside a home (the owner, 2026-11-23: one went up beside a house in the town).
- `swordsmen_break_the_line_to_fight`: Swordsmen do not fight in their line (the owner, 2026-11-24): with the dead close, each breaks from his place for the nearest and fights on his own, the line neither moving on them nor wheeling about; with the dead gone, all are back in their places.
- `a_fishery_is_no_way_across_the_river`: A fishery is no way over a river (the owner, 2026-11-24: villagers crossed on its planks): where the river narrows near it, its deck stops short of the far bank; and none goes on water so narrow its pier nearly spans it.
- `the_hungry_slip_out_of_hiding_to_eat`: Villagers hiding from the dead do not starve in hiding (the owner, 2026-11-24): with one of the dead standing 50 px from the hall's door for a week - on an islet, out of reach - those hiding there slip out to eat once they have gone a day without food, and nobody starves.
- `a_gone_workshops_cart_goes_to_a_store`: A workshop pulled down while one of its workers is out with its hand cart: the cart is nobody's own any more and goes into a store, soon (the audit, 2026-11-24: the baker stood with it for most of a day, and then it was gone).
- `wood_left_in_a_barn_is_carried_to_a_store_that_keeps_wood`: What a store holds with no room for it - the wood left over from building a barn - is carried to a store that keeps it (the audit, 2026-11-24: 8 to 60 wood sat in barns and garrisons for good).
- `with_the_stores_empty_people_eat_at_a_market_however_far`: With no food in any store and plenty on a market's stalls, people eat at the market - however far from their homes it stands (the audit, 2026-11-24: out of its 250 px they walked to the hall for supper, found none, were counted fed and a day hungrier, and starved beside 800 meals).
- `one_home_late_still_has_supper`: One kept out past their evening comes home to a full pantry and eats (the audit, 2026-11-24: supper was had in the evening hours only, and a hauler or a hunter far off went to bed unfed beside 23 meals, day after day).
- `a_site_whose_tree_cannot_be_walked_to_is_built`: A site whose tree its builders cannot walk to is built all the same (the audit, 2026-11-24: a second bridge marked out beside a first; its builders set off for a tree at its far end, were stopped where the first bridge claims the ground, and walked back to the hall - four of them, 800 px each way, every day for as long as the game ran).
- `a_hound_in_the_town_roams_from_building_to_building`: A hound in the town with nobody in sight does not stand at one building: it sets nothing alight, so it goes on from one to another (the audit, 2026-11-24: one stood on a fire brigade for nine days, eight villagers hiding inside; two starved).
- `newcomers_on_the_road_do_not_go_hungry`: Newcomers a night on the road are not a day hungry when they walk in: on the way they eat what they brought, and their days without count from the day they arrive (the audit, 2026-11-24: groups two nights out in winter stood in their camp two days without food, 39 samples).
- `those_waiting_to_come_come_whatever_the_stores_hold`: Newcomers waiting to come set out whatever the stores hold (the owner, 2026-11-26: "why is no immigrants joining during the winter?" - from 2026-11-24 they waited while the stores held less than `lean_days` of food a head, and 205 waited out his first winter).
- `immigration_rises_after_the_first_year`: Immigration rises after the first year (the owner, 2026-12-16): the day's newcomers 10% more in Y2's first half, 20% in its second, 30% from Y3 on - each against what came before, the same town on the same day of its season.
- `what_is_made_is_counted_until_its_user_has_it`: THE COUNT (the owner, 2026-11-24, a corner stone of the game): what is made is counted from the moment it is made - on the maker's shelf, in a hauler's hands, in a store - and stays counted until its user has it.
- `a_load_no_store_has_room_for_is_not_lost`: A load no store has room for is not lost: it is carried on to a store that has room, and what none has room for is set down over the room (the owner, 2026-11-24: till then it was gone on arrival - 116 carts in 25 days of one game).
- `a_load_in_hand_is_not_turned_into_another`: One who takes up something else with a load in hand does not turn the load into it, nor lose it: it goes into the stores (2026-11-24: a hunter put to foraging with six of meat in hand had six of forage).
- `a_carriers_load_and_cart_outlive_them`: One who dies with a load in hand and a store's cart behind them takes neither out of the world: both are in the stores after (2026-11-24: a hauler made a soldier, or dead, took cart and load with them).
- `what_spoils_is_counted`: Meat brought to a store with no barrels: a third of the load spoils - and is counted: come in and used, and named as spoiled (the owner, 2026-11-24: it was simply gone).
- `a_bow_companys_reach_is_told`: A company's reach, for the player to see (the owner, 2026-11-24: "the attack range and engage range of bowmen, just to have all the information"): its bowmen shoot BOW_RANGE from where they stand; on guard it goes out over GUARD_REACH round its post, on hold over nothing, on attack anywhere; in its garrison, GUARD_REACH round that.
- `a_gatehouse_is_battered_not_burnt_and_a_breach_is_mended`: A stone wall's gatehouse is stone: one of the dead at it does not set it alight but batters it, as a section going up (the owner, 2026-11-26: "gatehouses of stone" - it burned like a cottage, and the walled towns fell through their gates); and a breach is raised again with the dead near, unless one stands at its very gap ("breaches repaired at once").
- `villagers_near_a_tower_go_up_it_against_flyers`: A crow near a tower: the villagers nearest it fill its places, out of their houses too, and come down once it is gone (the owner, 2026-11-26).
- `from_the_first_winter_villagers_found_a_tower_among_the_houses`: From the first winter the villagers found an arrow tower where the houses stand thickest, not before (the owner, 2026-11-26).
- `no_crows_before_the_third_year`: Nothing flies before the third year: no raid in Y2 brings crows, the first raids of Y3 do (the owner, 2026-11-27; Y2's summer since 2026-11-26).
- `a_sites_tree_falls_and_is_cut_up_where_it_lies`: A tree on a site comes down as a forester fells one: first it lies on the ground, felled, and is cut up where it lies before its wood counts (the owner, 2026-11-26: "any one working on a site will fell the tree the same way as a forester, and then chop up the wood").
- `a_wave_is_never_smaller_than_the_last`: A wave is never smaller than the last, all kinds counted - not when the town shrinks, nor when the field still holds giants (the owner, 2026-11-26: "enemy wave should never decrease in size").
- `a_woodwright_before_the_weaponsmith`: The woodwright opens with a forester and makes the militia's wooden arms; the weaponsmith, the iron arms, waits for a woodwright and a brick kiln (and since 2026-11-29 a smelter built), and it and the smelter take ARMS_BRICKS bricks, the fletcher is the arrowsmith by name (the owner, 2026-11-26).
- `an_alehouse_keeps_its_ground`: An alehouse keeps its drinking yard, before it and down its free side: no house goes up on it, though one may stand just beyond (the owner, 2026-11-20, a tavern's then; the side since 2026-12-02).
- `soldiers_drill_at_a_training_ground_by_day`: The training ground (the owner, 2026-11-27): by day the soldiers of a garrison within a walk of one go out to it and drill there, a day's drill a day of training, and come home at evening - nobody left on it at night.
- `soldiers_have_ale_at_the_alehouse_and_at_their_tower`: Soldiers' ale (the owner, 2026-12-03).
- `an_alehouse_marks_the_garrisons_within_a_walk`: An alehouse within TAVERN_WALK_SECS of a garrison's door marks it, day by day: where its soldiers go (`Game::tend_inns`; the owner, 2026-11-25).
- `an_iron_mine_after_a_coal_mine_and_a_weaver_after_sheep`: An iron mine waits for a coal mine built - its site is not enough (since 2026-11-29, the owner's; it was from 2026-11-27); a spinner for a sheep farm, not a farm (the owner, 2026-11-27, of the weaver then), and a weaver for a spinner (2026-11-29).
- `haulers_bring_stone_to_a_wall_they_do_not_build`: The town's haulers carry stone to a wall going up, though they never build it (the owner, 2026-11-27: "haulers can drag resources to the walls, even if they are not the builders"): the stone in a yard far out, the wall across the way, a logistics center's crew - who only carry - bringing it while others build, and the wall rising.
- `a_walls_star_is_its_whole_lines`: A wall's star is its whole line's (the owner, 2026-11-27: priority on walls while they go up): starring one section stars every piece of that wall still going up - the far one of two walls - and its builders go to it, none to the near one; starring again takes the star off all of it.
- `a_carpenter_keeps_its_first_cart`: A carpenter's first cart, with none of its own, is its own hand cart: it stays at the carpenter's; the next goes to the town (the owner, 2026-11-27).
- `crows_go_for_grouped_soldiers`: Crows gravitate to grouped soldiers (the owner, 2026-11-27: "to make them feel fair" - they fly into the bows): with no one in sight one flies to the company far out, not round the town; in sight, the company 60 px off goes before a lone villager 20 px off.
- `fishers_fish_through_the_ice_in_winter`: In winter the fishers fish through the ice: a catch, but about a quarter of a summer's (the owner, 2026-11-28: nothing in winter before).
- `foresters_clear_the_stones_round_the_hut`: Foresters clear the loose stones round their hut (the owner, 2026-11-29): after every eighth tree felled the next one out mines the nearest stone within FORESTER_STONE_REACH of the hut, till none is left there; one further out is not theirs.
- `a_foresters_stone_waits_at_the_hut_when_the_stores_are_full`: A forester with a stone no store has room for sets it on the hut's pile, for the haulers - still in the count (the owner, 2026-11-29).
- `an_animal_farms_rings_come_true`: An animal farm's rings come true (the owner, 2026-11-29): a fed pig farm's slaughter falls on the night `pig_nights` says, its ring full just before; a sheep farm's cull on the first night of autumn.
- `no_field_is_sown_in_a_pen`: No farm sows on ground an animal farm keeps (the owner, 2026-11-30): a sheep farm's, a pig farm's and a horse farm's pen and the lane to its gate - built, and still sites with no fence up.
- `a_farmer_walks_round_a_house_in_the_field`: A farmer stopped by something in the field other than their own barn - a house, a market, a stable - walks round it (`Game::drift_round`, a way from `Nav::search`), or else works from where they stand: never stands an hour idle against it. (Till 2026-11-30 they stepped to and fro a pixel there all day: the owner's town simulations, `tests/farm_stuck.rs`, a farm's hands stood so a whole spring.)
- `a_villagers_site_not_begun_gives_way_to_the_players`: The villagers' sites do not block the player's (the owner, 2026-11-30: "we dont want auto geneated things to block buildings"): what `settle` marks is known as theirs (`Building::founded`), the player's never; a site of theirs nobody has begun gives way to a building the player places over it - taken away, what was carried to it left there in a stack, the new one marked there - while one with work done on it, and the player's own site, still stand in the way.
- `ctrl_click_stars_every_site_of_a_kind`: Ctrl+click on a site's star stars every site of its kind still going up (`Command::StarKind`, the owner, 2026-11-30), in the order they were marked, after those starred before; again, all starred, it takes their stars away - another kind's site keeps its own.
- `the_town_hall_takes_in_nothing`: The town hall keeps nothing (since 2026-11-29), and nothing is put in it (the owner, 2026-11-30): a yard full of stone pulled down, the other yards full too, its stone goes over their room into the nearest - none into the hall, and none lost.
- `soldiers_let_go_far_out_walk_round_a_mountain`: A company let go far out walks home round a mountain, never over it (the owner, 2026-12-01: "disbanded troops walks over mountins to go hom"): beyond its garrison's field a soldier goes by way of the hall on its map-wide field, as a horse does, not straight to the door.
- `a_bigger_tool_boost_wears_the_tool_out_sooner`: A tool lasts TOOL_LIFE days of a worker's work where it makes the work TOOL_LIFE_BOOST faster, and as much less where it does more - a farm's (50%) 15/50 as long as a forester's (the owner, 2026-12-02).
- `a_horse_farms_card_says_when_the_next_foal_comes`: A horse farm's card shows its next foal as a pig farm's shows its piglets (the owner, 2026-12-02: "you know when the next horse is gonna be produced"): hay > +1, the ring the breeders' work toward the foal, the tip when it comes - or why it does not.
- `the_head_count_tells_free_hands_from_idle_workers`: The head count of the top bar and the people's card (the owner, 2026-12-03): grown-ups in the town, the soldiers among them - no child, and nobody still on the road; the free hands with a hauler's temporary ones; and those whose workplace has nothing for them to do.

- `painted_yard_things_are_left_to_the_window`: Painted, each of nine kinds' things by the door (a woodpile, baskets, a smoking rack, an anvil, log seats, tables, a trough and hay, barrels and crates; a mushroom farm's racks since 2026-12-08) is left for the window to paint (`figure::THING`), and the frame leaves their pixels open; with the painting off it draws them.
- `painted_fires_are_the_pictures_own`: Painted, a fire pit's, a smithy's, a smelter's and a bakery's embers and the ash of its plan are left open for its picture's own fire (its work floor aside); a roof pixel charred to ash stays the frame's; with the painting off the frame draws them all.
- `painted_kilns_are_left_to_the_window`: Painted, at the nearest view, a charcoal kiln's wood stack, its burning mound and its coal heap are each left to the window (`figure::GOOD`) at the kiln's middle, not drawn by the frame; with the painting off the frame draws them.
- `painted_rails_and_work_floors_are_left_to_the_window`: Painted, at the nearest view, a yard's and a large yard's four sides of planks and a smithy's, a weaponsmith's, a smelter's and a carpenter's two sides of split rail are left to the window (`figure::RAIL`), with what stands on the smiths' and the smelter's floors (a trough, a rack of tools, a grindstone, a stand of mail, heaps), and the frame leaves the rails' pixels open; with the painting off it draws them.
- `painted_goods_are_left_to_the_window`: Painted, a storage yard's coal and tools are left for the window to paint (`figure::GOOD`: a loose heap, open crates); the frame is as it is with the yard empty.
- `painted_people_are_left_to_the_window`: Painted, a villager and a plain skeleton at the nearest view are left for the window to paint (`Renderer::figures`, `Painted::people`).
- `painted_quarrymen_swing_a_pick`: Painted, a quarryman cutting at the face is handed to the window with a pick (`figure::Kit::Pick`), not the woodcutter's axe, and a villager carrying stone with the stone's load (`figure::STONE_LOAD`).
- `painted_soldiers_are_left_to_the_window`: Painted, soldiers at the nearest view are left for the window to paint (`Renderer::figures`, `figure::Look::Soldier`), each with its head and armour - a swordsman under an iron cap in mail, a bowman hooded, a militiaman bare-headed in leather; with it off the frame draws them.
- `painted_dead_are_left_to_the_window`: Painted, a plain skeleton, one of the armoured dead and the necromancer at the nearest view are left for the window to paint (`figure::Look`), the necromancer's staff and light too; the frame is as it is without them.
- `painted_beasts_of_the_dead_are_left_to_the_window`: Painted, a hound, one of the bloated dead, a crow and a giant at the nearest view are left for the window to paint (`Renderer::beasts`, `figure::HOUND` on); the frame is as it is without them.
- `painted_boats_are_left_to_the_window`: Painted, a dock's two boats and its nets are left for the window to paint (`figure::BOAT`, `figure::NETS`), the moored boats clear of the fishery's deck; in winter its boats upturned on the shore (`figure::UPTURNED`).
- `painted_carts_are_left_to_the_window`: Painted, a hauler's horse cart and hand cart at the nearest view are left for the window to paint (`Renderer::beasts`, `render::cart`), each with its load - logs, or a heap in the good's colour - and the horse cart's horse.
- `a_yards_edge_is_planks_walked_over`: A yard's edge is planks laid on its earth (the owner, 2026-12-06), two pixels deep and all round, the gate too: walked over as its earth is, so every pixel of a yard, large or small, square or turned, is floor.
- `a_site_is_staked_out_till_it_stands`: A site is staked out (the owner, 2026-12-06: a building going up had no edge to see): a dashed cord round its footprint, a pixel outside it, in both looks - painted, smooth lines and stakes handed to the window (`render::Smooth`, since 2026-12-08), none of it in the frame - and none once it stands.
- `a_painted_site_rises_with_its_work`: Painted, a site going up is its building's picture as far as the work has come (`Placed::built`), over bare earth: the frame leaves the whole site open and marks it bare.
- `painted_crops_near_are_tilled_soil_for_the_window`: Painted, nearer than `FIELD_ZOOM` a crop is marked as tilled earth whatever it is and stubble as stubble, for the window to paint the earth and each plant on it (`painted::field_rows`); from `FIELD_ZOOM` out each crop is marked as its own tiled picture, as before.
- `painted_coal_and_iron_are_left_to_the_window`: Painted, a coal seam and an iron vein are holes in the frame as the rock beside them is, marked for the window to paint as the rock with its veins through it.
- `the_battle_is_its_blows`: The war as the music hears it (`Game::battle`; the owner, 2026-12-05): the dead close to the hall striking no one are a threat; a blow struck makes it a battle; BATTLE_LULL after the last blow, a threat again.
- `the_line_between_two_farms_land_wanders_and_still_splits_it`: The line between two farms' land is no ruler's (the owner, 2026-12-06): it wanders, up to the bend either way - and still splits the land: no pixel two farms', each farm's land in one piece, and the same asked the short way (`owns`) as the long (`owns_bent`).
- `a_farms_two_crops_meet_along_a_line_that_wanders`: A wheat farm's potatoes are sown on one side of its barn, and the line where its two crops meet wanders as the line between two farms' land does (`land::bent`): no ruler's, and never further from it than the bend.

### `tests/audit.rs` (1)

- `audit` (run by hand): The audit (2026-11-24, `dokumentation/audit-2026-11-24.md`): a whole game nobody plays, checked as it runs for what should never be - a villager whose home or job is no such building, counts that do not add up, the town's stock against what the stores hold, jumps, someone deep in water, the dead standing still, sites that do not get on, the hungry beside food.

### `tests/audit_proofs.rs` (4)

- `the_joined_cottages_household_lives_in_the_town_house`: Two cottages joined into a town house: the second's household lives in the town house after. (Fixed 2026-11-24, `content::finish_joins`: till then they kept the cottage that was gone as their home - `join_houses` looked for them in `Game::npcs` while `step_npcs` had taken the villagers out of it.)
- `the_dead_find_their_way_round_a_pond`: One of the dead in the town, a pond between it and the nearest house that would burn: it finds its way round and sets the house alight. (Fixed 2026-11-24, `dead::by_its_way` and `by_a_way_round`: till then it walked straight at the house, `dead::shamble`, and stood at the pond for good - as at a mountain's spur or a building already burning.)
- `no_building_shuts_its_own_door`: No building's own yard - its barrels, racks, benches - stands on the cell its door opens onto: at every heading the cell is open to walking. (Fixed 2026-11-24, `Pose::stamp`: an alehouse's barrels and a forager's racks shut their own doors at some headings.)
- `no_neighbour_shuts_a_door`: No building shuts a neighbour's door, nor has its own shut by a neighbour: a woodbox, a crate, a garden's posts or a pen's fence on the cell a door opens onto is taken up (`Game::clear_doors`), and no door is found on a fence (`Pose::find_door`). (The audit, 2026-11-24: a house founded with its door on a stone quarry's horse pen, a fire brigade's door under a town house's woodbox, a farm's under a crate: built, and nobody could walk in.)

### `tests/blocks.rs` (2)

- `the_villagers_build_their_houses_in_blocks`: Over two towns, seeds 1 and 2, counted together: how one town grows is chance - a tick's difference anywhere (2026-11-24: a mine's work counted as its own, the same stone dug) moved seed 1 from 25 to 21 of 27 in blocks, and seeds 4 and 6 had fewer than half in rows before it.
- `a_storage_yard_the_villagers_mark_stands_against_a_neighbour`: A storage yard the villagers mark stands against a neighbour, as the town's other buildings do (the owner's town, 2026-12-01: his stores 2 px from the next building in the mean, the villagers' 13, some alone in the fields; a yard was left loose till then): by a carpenter's and a weaponsmith's beside the hall, three yards marked one after another, each within 12 px of another building. (Seed 13 since 2026-12-03, 9 before: the two days before it go otherwise now, and the rule holds on few seeds - 13, 14 and 17 of seeds 1 to 24: `snug` can stop a yard short of its neighbour, at a door's lane - an open follow-up, the owner's.)

### `tests/credentials.rs` (1)

- `every_sound_has_its_credentials_beside_it`: The sound's Content Credentials stay with it (ASSETS.md): every `NAME.ogg` under `assets/audio/` has a `NAME.c2pa` beside it holding Stability's own credentials, and says in its own comments that a machine made it. (That each `.c2pa` is right for its Ogg, hash and signatures, is `python3 tools/stability.py check`: it needs c2patool.) A sound from another source needs its own rule here - and terms that let its file lie in the repository.

### `tests/dead_stuck.rs` (3)

- `a_valleys_first_raid_reaches_the_town`: A valley's first raid comes on to the town: none of the dead stands still far out on its way in (on seeds 1 to 3 every one stood for good, 870 to 1,420 px out, before 2026-11-26).
- `a_first_raid_reaches_the_town_over_passes_and_open_land`: The first raid comes on to the town over passes and open land too: none of it stands still on the way (before 2026-11-26, with the slower game's smaller town, on these two maps two stood for good 450 px out on the few open pixels of a cell shut by water, and three in the town, none of their ways leading on from where they stood: `Game::step_back`).
- `look_for_the_stuck` (run by hand): Look for the stuck.

### `tests/debug_tools.rs` (10)

- `instant_build_stands_what_the_player_places_at_once`: Instant build stands what the player places at once.
- `an_arrow_supply_placed_with_instant_build_is_full_of_arrows_and_bolts`: An arrow supply placed with instant build is full of arrows and bolts.
- `the_bolts_in_an_arrow_supply_are_carried_to_the_ballistas`: The bolts in an arrow supply are carried to the ballistas.
- `rebuild_all_puts_right_all_the_dead_broke_and_stands_every_site`: REBUILD ALL (F8): a damaged house mended, a burning one put out, a fallen one raised where it stood (its ruin gone), a breach in a wall and the villagers' own site standing - for no wood or stone, the game marked.
- `instant_garrison_raises_a_company_at_once_from_nobody`: Instant garrison raises a company at once from nobody.
- `a_wave_spawned_by_hand_rises_on_the_side_asked_for`: A wave spawned by hand rises on the side asked for.
- `the_default_waves_are_told_as_they_would_come`: The default waves are told as they would come.
- `a_towers_bowmen_loose_in_a_stream_each_at_their_own`: A tower's ten bowmen loose a stream, not a volley - never two in a tick, each once in SHOOT_TICKS - and each at one of the dead of their own; with fewer of the dead than bowmen, they share them out (the owner, 2026-11-29).
- `a_posted_companys_bowmen_on_a_tower_loose_in_a_stream_each_at_their_own`: The bowmen of a company posted by a tower with no crew, up on it, shoot as its own crew does: a stream, each at one of the dead of their own (the owner, 2026-11-29).
- `opening_the_debug_tools_fills_every_towers_ammunition`: The debug tools opened (F8, the owner, 2026-11-30: "if i press f8 after loading all towers should have full storage of amo"): every built tower's store of what it shoots is full at once - a bow tower's arrows (a few wooden ones in it already, topped up with iron), a ballista's bolts, a cannon tower's fire shells - the town's count up by as much, the game marked; opened again, nothing more is wanted.

### `tests/farm_stuck.rs` (1)

- `farm_stuck` (run by hand): Farmers stuck on buildings while they sow, mow or reap (the owner, 2026-11-30: "run simulations to see if the farmers get stuck on buildings when plowing/planting the fields").

### `tests/field_speed.rs` (2)

- `a_field_is_the_same_as_the_plain_build`: A field is the same, direction for direction, as the plain build: map-wide, and in windows at the edge and in the middle.
- `map_wide_field_speed` (run by hand): How long a map-wide flow field takes on a 4,096-cell grid (the 16,384 px map's) - run by hand: `cargo test --release --test field_speed -- --ignored --nocapture`.

### `tests/fog.rs` (3)

- `newcomers_light_nothing_till_they_reach_the_town_hall`: A newcomer walking in through the dark neither lights nor opens the land round them; at the town hall they are of the village.
- `the_fog_leaves_the_painted_worlds_holes`: Out of sight the frame is fogged, but not its holes onto the painted world: that is fogged as it is painted.
- `the_fog_hides_the_dead_but_marks_the_main_army`: The dead are seen only near the town's own; the main army is marked, a raiding party is not; a lair once seen stays known; and the debug tools' switch shows it all

### `tests/fight.rs` (15)

- `a_company_steps_back_facing_the_dead`: Sent 120 px back with the dead upon it, a company is on its way the next tick and steps back without a stop, still facing them, none of its blades breaking off; there within 200 ticks.
- `a_fall_back_runs_and_turns_to_the_dead_there`: FALL BACK runs: there in under 90% of the ticks a plain move back takes, and facing the dead it fell back from.
- `bowmen_face_the_mass_of_the_dead`: Bowmen face the mass of the dead, not the nearest: one close to the north-west, twenty to the east - they turn east and shoot (they turned west before).

- `soldiers_learn_by_fighting`: Fighting trains, slowly: a company on HOLD that beats 40 of the dead has every swordsman learnt something - those who struck more than the rows behind, who stood near - and none a whole day's drill.
- `a_bowmans_kill_trains_them`: A bowman's arrow that fells one of the dead is a kill to them: an hour's drill (`KILL_TRAIN_TICKS`).
- `a_patrol_goes_round_its_stops`: PATROL turns the way a company is sent on into a round, back by where it stood: it passes its first stop again, and any other order ends it.
- `shift_with_the_right_button_adds_stops_to_the_way`: Shift with the right click adds stops to the picked company's way - a sloppy click too, the mouse moved and Shift let go first: it passes each in turn, and any other order drops them.
- `ctrl_with_the_right_button_sends_a_company_fighting`: Ctrl with the right click, or with the line drawn, sends the picked company on fighting; without it, on past the dead.
- `a_company_still_gathering_forms_up_first`: Called out just now, its soldiers still far from their places, a company forms up before it attacks.
- `a_fight_shows_on_those_struck_and_the_companys_strength`: Those struck show it for a moment, and a company's strength, full before the fight, goes down with the blows and the fallen.
- `a_company_out_attacks_at_once`: Ordered to attack, a company out of doors goes at once, though one of it is away from his place (it formed up first, up to 30 s, till 2026-12-04).
- `a_company_sweeping_fights_on_its_way`: Sent on with Ctrl held a company fights what it meets, then goes on where it was sent; sent plainly it marches past the dead.
- `blades_keep_apart_in_a_fight`: Soldiers in a fight do not stand inside one another: half of them at least 2 px from the nearest (0.2 px before 2026-12-04, all in a heap).
- `a_company_on_hold_keeps_its_line`: On HOLD a company keeps its line: none of its blades goes after the dead (by HOLD_REACH at the most from his place), who are beaten before it.
- `bowmen_stop_to_shoot`: Bowmen stop to shoot (the owner, 2026-12-07: "run stop shot, run stop shoot and so on"): 15 on attack after a giant walking away east, kept from falling, go after it by turns - standing, walking on, standing again - and every arrow is loosed by one standing, none on the move (75 of 450 on the move before).

### `tests/supply.rs` (6)

- `a_cart_takes_arrows_out_to_bowmen_in_the_field`: The way it goes: a hauler takes a horse cart of arrows out to the company, loaded with what fills their quivers (20 sheaves of the 30), waits behind its line while the bowmen fill them, and goes back - one cart at a time, no arrow lost.
- `no_cart_goes_with_the_dead_near`: No cart goes with one of the dead within two bow ranges of where it would stand.
- `a_cart_turns_back_when_its_company_goes_in`: The company called in while its cart is out: the cart turns back and the arrows on it go into a store.
- `a_supply_run_is_saved_and_loaded`: A hauler's supply run is saved and loaded with the game.
- `a_cart_turns_back_from_the_dead`: One of the dead come within a bow's range of a cart standing by its company: it turns back, and its arrows go into a store - and so they do with it come near enough that the hauler runs (FEAR_RADIUS) and hides with them first.
- `a_cart_turned_back_is_not_sent_again_at_once`: One of the dead standing off to the side of the road out, too far from the spot to keep a cart from being sent and too near the road for it to go: a hauler loads, turns back and unloads - and is not sent again and again all day (`SUPPLY_REST`; 30 loads a day before, 4 with it).

### `tests/scouting.rs` (3)

- `a_stop_in_the_dark_on_a_mountain_ends_at_its_foot`: Stops on a mountain not yet seen are taken; once seen, one 200 px into it moves to its foot and the company stands there; one 600 px in, with no ground near, it looks along the mountain while the land unseen may hold a way, and stops at its foot. Seen, a stop on the mountain is refused.
- `a_valley_shut_in_by_mountains_ends_the_way_where_it_fails`: A valley shut in by mountains, sent to in the dark: the company finds no way in and stops at the mountain, its next stop dropped.
- `a_company_on_the_march_fights_back_only_once_struck`: On the march a company turns aside for none of the dead till one of its own is struck; then it fights back, and goes on after.

### `tests/stragglers.rs` (3)

- `the_dead_wander_outside_the_safe_circle_more_by_night`: A day of a new game: wanderers out by day, more by night, never in the safe circle, and no war; the free bands out, none marked as a lair; the home hills' iron unguarded. Every lair cleared, none come anew.
- `wanderers_spare_newcomers`: One of a lair's out wandering goes for a villager near it, never for a newcomer on the way in beside it.
- `a_guard_in_town_stays_on_its_line_while_the_dead_wander`: Militia on guard in a new town stay on the line drawn for them through a day while the lairs' dead wander within the guard's look, never coming (the owner, 2026-12-06).

### `tests/food_balance.rs` (1)

- `food_balance` (run by hand): The food buildings weighed against each other (the owner, 2026-11-27: "run balancing tests, compare hunter vs full pig farm, and test other food producers and see if some building is weaker than another; farm can be stronger, because of its seasons").

### `tests/guard.rs` (3)

- `a_guard_at_a_ford_waits_for_the_dead_to_cross`: A company posted on the near bank where the dead will cross waits for them there: it does not go round by the bridge 700 px up the river to get at them while they are on the far side or in the water, and fights them as they come out of it - or, its bowmen stepping just into reach of them on the bank (since 2026-11-30: `bow_aim`), shoots them all down in the water. (Before: the dead within 500 px of its post as the crow flies, it set off for the bridge, and they crossed where it had stood.)
- `a_guard_cuts_off_the_dead_passing_by`: A company posted on the near bank 290 px to the side of the dead's way - they make for a house by the river where they cross, nearer them than the company's camp - goes to stand on that way before they get there, and meets them as they come out of the river, before the house; it does not go round by the bridge after them. (A company's camp is the town's ground to the dead, as a house is: with nothing nearer, they make for it, and so for the company - which then waits for them where it is.)
- `guard_cost` (run by hand): What guarding costs (not in the suite: `cargo test --release --test guard -- --ignored --nocapture`): eight companies on guard along the near bank, a thousand skeletons over the river coming on, the tick's mean over 3,000 ticks.

### `tests/lairs.rs` (6)

- `lairs_lie_out_by_the_edge_and_off_the_roads`: On every layout and the two smaller sizes: the home hills' sulphur and crystal guarded, their stone, coal and iron free (the iron since 2026-12-05); the rest off the roads and away from the start, the ore's guards and the camps in the band along the edge, small groups of skeletons anywhere; the summoner camps, as many as the map's size calls for (one to ten squares of 1024 px), each with its three necromancers and found from the start; and no war for any of them
- `ten_militia_clear_the_home_lair`: Asleep, a lair neither moves nor counts as war, and holds its ground; ten militia sent to it clear one of eight, and it leaves a stack and lets the ground go.
- `a_lair_with_none_at_home_is_cleared`: A lair with none left at home is cleared, whoever of it still wanders (the owner, 2026-12-06): the stack left, the ground let go, the wanderers a free band from then on, which holds no ground. And a lair never sends its last one out.
- `a_stack_by_the_dead_waits_till_they_are_cleared`: A cleared lair's stack is left on the ground while another lair sleeps 90 px from it - nobody goes out to it in a day - and carried off once that one is cleared too (the owner, 2026-12-08: "let the player clear before looting, always").
- `a_woken_lair_goes_home_and_sleeps`: Woken and the soldiers gone off again, the lair goes home and sleeps: none of it comes on to the town.
- `a_lair_drawn_off_fights_on`: Fighting soldiers off from its ground, none of a lair drops asleep beside them.
- `hunters_and_foragers_keep_off_a_lair`: Hunters and foragers with a lair in their woods work the rest of them: out and back they keep LAIR_SHY off it - one whose hut stands nearer, as far off as the hut.
- `a_summoner_camp_gathers_a_mass_that_marches_on_the_town`: Summoner camps (danger-plan.md, 2026-12-07): nothing summoned before the main army's first wave; then half that wave (10) gathers in three days and marches as a raiding party for the house nearest the camp, which it sets alight, the guard and the necromancers staying home; with its necromancers fallen the camp is cleared and leaves a stack.
- `felling_near_a_lair_riles_it_onto_the_hut`: Noise (danger-plan.md, 2026-12-07): woodcutters felling within NOISE_REACH of a lair wake it within a day, riled at their hut, which it sets alight; a lair 400 px off is never riled; with the hut and its woods in the safe circle, none of it is heard. The lair's giant keeps within LAIR_REST of its middle the while, and the lair is never riled onto what burns or is not built (2026-12-16). (`debug.still_lairs`, the other lair tests' flag, keeps the lairs deaf too.)

### `tests/land.rs` (9)

- `the_land_hangs_together`: On every kind of map, every old road's gate can be walked to from the start (over its old bridges); and were all water crossed, the mountains would cut off under 5 % of the land - they break into ranges with passes.
- `the_fjords_end_away_from_the_start`: The fjord coast (on the kinds of map with a sea): the sea along the south or west edge, its fjords ending in a point well away from the start, and the sea a small part of the map.
- `streams_are_wadeable_only_at_their_thin_tops`: Streams: the thin tops below the mountains can be waded - everyone can walk a stream's shallow stretch - and each wadeable stretch is short (two may meet where streams join, so up to about twice the 150 px cap).
- `walled_maps_keep_their_ways_in`: The walled maps: every way in - each old road's gate, and each of the dead's ways - can be walked to from the start, and the ranges cut off under 5 % of the land.
- `the_start_is_a_steppe`: Round the start a steppe, room for a small town (the owner, 2026-11-26): on open land and in a valley, no tree's crown within 160 px of the start (200 px, its edge ragged by up to 40), and forest again further out.
- `no_quarry_in_the_starting_opening`: No stone node in the opening the first town stands in (the owner, 2026-11-29: the coal and iron outcrops by the start, plain rock where they are no node of their own, had put a quarry's spot in it on 8 maps of 18) - and stone still within the villagers' reach of the start.
- `a_node_cracks_the_ground`: A node shows as cracks in the ground with nothing in hand, the same every time; a building over it hides them.
- `a_valley_has_side_gorges_beside_its_mouth`: A valley's side gorges (dokumentation/valley-ways-plan.md; the owner, 2026-11-30): one or two beside the mouth, on the east edge, the mouth first among the dead's ways; each opening apart from the mouth's, with mountain between them at the edge; each walked to from the start; and each as narrow as a small way (`RAID_SMALL_WAY`).
- `every_ore_on_the_home_hills`: The home hills (the owner, 2026-12-02: one of each mine "closer to the player spawn area, but not directly in his spawn area", and no resources within 100 px of the map's edge): on every layout and map size a node of each of the five ores out of the opening and within the villagers' mine search of the start, a mine of its kind placed on each; and no node within NODE_EDGE of the edge.

### `tests/mason.rs` (4)

- `masons_mend_before_they_build`: The yard fills, and a house knocked to half is whole within a day, before the site marked out at the same time is built.
- `without_a_mason_anyone_mends_before_building`: No mason in the town: a woodcutter's hut knocked to half is mended by the villagers within half a day, its wood carried from the stores, before a site marked out with it is built; its own woodcutters stop work meanwhile (2026-12-16).
- `a_site_is_built_from_the_yard_by_horse_cart`: With the stores empty a site is built from the mason's yard, its materials brought by horse cart, and every cart and horse is home again.
- `masons_build_faster_with_tools`: A mason's work on a site, for each tick of it: 1 with no tools, 1.3 with a tool for each.
- `a_load_too_many_is_carried_back`: What a building is mended with, on its way there when it is whole: taken back to a store, its carrier free again.

### `tests/menus.rs` (22)

- `esc_closes_what_is_open_before_the_game_menu`: Esc puts the tool away, then closes the help, then the build list; only when nothing is left to close does it ask for the game menu.
- `a_rebound_key_is_swapped_and_kept`: Each action has two keys, a main and a second: W and the up arrow move the view up.
- `letters_pick_a_tab_and_digits_a_building`: The build menu by the bottom row (the owner, 2026-11-24): < Z X C V B N M open the tabs as they stand, the same again shuts it; with a list open a digit picks from it, 1 the top, and the list shuts; with none, 1 to 4 are the speeds.
- `the_status_overlay_counts_and_goes_to_trouble`: The status overlay (R held): its strip counts each trouble, and a click on a count takes the view to the next building with it, one after another; a click on a building's sign opens its card.
- `tab_with_r_held_goes_through_the_overlays_layers`: With R held, Tab goes through the overlay's layers (trouble, hauling, work, and round again); without it, Tab opens the town screen as ever.
- `a_click_does_not_turn_the_house`: A house is turned only by Q/E or by a deliberate drag: a click whose mouse slips a few pixels, or the view moved (W held) while the button is down, places it as it was held and leaves the next one so too (2026-11-20: houses turned by a quarter by themselves).
- `the_house_button_shows_the_town_screen`: The house at the top of the left-hand buttons opens the town screen clicked, beside the buttons, not over them - pointed at, nothing (the owner, 2026-11-30: "only opens if clicked not hover"); clicked again, closes it (the owner, 2026-11-29: the hall's card and the town plan till then - the plan is the hall's own, clicked on the map).
- `the_available_workers_open_the_work_order`: The available workers in the top bar, clicked, open the work order's panel (owner, 2026-11-21); clicked again, close it.
- `the_work_order_moves_by_its_arrows`: The work order is a panel of its own (the owner, 2026-11-21), opened from the town screen's line: each trade's down arrow moves it a place down, its up arrow a place up; the top trade has no up arrow.
- `a_pinned_panel_closes_only_by_its_x`: A panel pinned by the pin beside its X (the owner, 2026-11-24) closes only by its X: Esc and its own button leave it open; unpinned, Esc closes it as before.
- `panels_close_on_their_x_and_the_plan_drags`: Every panel has an X at its top right (the owner, 2026-11-22): the town plan's closes it and lets the hall go; the press goes no further.
- `the_build_area_slider_is_clicked_and_dragged`: A town planner's build area, on its panel (the town plan's, under the work, till 2026-11-27, when the hall stopped planning): a click on the build area's slider sets it, and held and dragged the slider follows the mouse (the owner's town planner, 2026-11-23).
- `the_new_game_page_picks_the_map_its_size_and_the_dead`: The new game page opens on a valley of the normal size, the first wave at its default day; each plank and both buttons are found where they are drawn, on a window as small as 1280 x 720; and what is picked is the game it sets up.
- `the_new_game_page_takes_a_map_number`: The map's number on the new game page: digits typed go into it, other keys do not, Backspace takes the last off, and no more than its nine digits are taken; typed, the game is set up on that map, and emptied again on the new map it was given.
- `the_key_list_scrolls_by_its_bar`: The key list in the window as it opens (1280 x 720, 320 x 180 UI pixels) has more rows than room (the owner, 2026-11-23): a scrollbar at their right, its thumb at the top; a press on the thumb moves nothing wherever the list stands, the thumb dragged to the bottom shows the last rows, and a press under it goes a page down. The last rows, the keys that cannot be changed, take no click.
- `the_sound_list_keeps_what_was_heard_and_what_is_locked`: The sound list (the owner, 2026-11-23): the sounds heard in the order they were played, the newest first, one played over and over on one row; a sound locked stays at the top however many are heard after it; a play button asks for its file, and a tune has none; ALL lists every file.
- `the_load_list_offers_the_peaceful_town_when_it_is_there`: The peaceful town (the owner, 2026-11-29): a third row of the load list while its file lies in the save folder, loaded from its own slot; CONTINUE never takes it for the game left off.
- `the_debug_tools_switch_and_spawn`: The debug tools' window (the owner, 2026-11-29; F8): four tabs - STATS the first since 2026-12-06, the one it opens on - and the sound list, AUDIO, still pressed as before.
- `the_wave_timer_counts_days_then_hours`: The wave timer under the clock: whole days rounded up, under a day the hours (amber), and the raid's own moment.
- `one_esc_or_a_right_click_closes_a_building_clicked`: A smithy clicked opens its card and marks its people: one Esc closes both (it took two), and so does a right click on the map - which never asks for the game menu (the owner, 2026-11-26).
- `the_settings_page_has_defaults_beside_back`: The settings page has DEFAULTS beside BACK (the owner, 2026-11-27).
- `a_menu_button_acts_on_letting_go_and_a_held_press_stays_on_its_page`: A menu's button acts when the mouse button is let go, and a page knows only of a press begun on it: SETTINGS pressed and held, the settings page that opens neither drags its slider nor clicks when it is let go (the owner, 2026-11-29).

### `tests/npc_speed.rs` (12)

- `the_plain_way_and_the_fast_way_play_the_same_game`: The plain way and the fast way play the same game: after a morning's work the town stands the same to the pixel, whichever switch is thrown.
- `asking_after_a_kind_of_building_reads_its_list`: What the smiths and carpenters ask each tick - what do the garrisons want, what should I make - reads the lists of buildings by kind: in a town of some hundreds of buildings, at least five times as fast as looking at every building, with the same answers.
- `the_lists_by_kind_follow_what_is_built_and_taken_down`: A building finished, or taken down, in the middle of a tick is on its kind's list, or off it, at once.
- `the_stores_room_is_added_up_over_the_stores`: What the stores have room for is added up over the stores alone, each kind of store's room looked up in a table: the same figures as adding up every building by the rules, at least five times as fast.
- `the_farms_neighbours_are_looked_for_among_the_farms`: Each farm's neighbours, looked for among the farms listed once: the same land for every farm as looking through every building for each, at least three times as fast in a town of some hundreds of buildings.
- `a_stores_room_for_every_good_is_added_up_once`: A store's room for every good at once, what it holds added up once: the same as asking good by good, for every building of the town, and at least half as fast again over a town's stores. (Twice, till 2026-11-23: with 40 goods the compiler no longer put `room_given` inline by itself; made to, asking good by good got a tenth faster too, and the ratio stands at 1.7 to 2.1.)
- `a_good_waiting_where_it_was_made_is_looked_for_among_its_makers`: A good waiting where it was made - at a mine, a kiln, a forester's - is looked for among the workplaces of those kinds, not through every building: the same place found for every good, the nearest source the same for every villager, at least five times as fast.
- `a_spot_is_checked_against_the_few_that_keep_ground`: Whether a building fits a spot asks only the few buildings that keep ground clear before them - alehouses, animal farms, picked out once - whether the spot is theirs, not every building for every pixel of the footprint: the same answer for every spot tried across a town, at least ten times as fast.
- `a_way_is_traced_into_lists_kept_between_ways`: A way is traced into the thread's own lists, kept from one way to the next, and not into lists made anew for each: the same ways, to the pixel, and faster (a twentieth at the least) over a town's errands - everyone's way to a store of theirs and to the hall.
- `a_steps_footsteps_are_laid_as_one`: Off screen a step stands for several ticks, and its footsteps all fall on one spot: laid as one, each pixel underfoot visited once, they leave the ground worn the same to the pixel as laid one by one - fresh ground, where each wears by what the ones before left, and a road - and the walking is at least a fifth faster.
- `walkers_are_moved_ahead_on_all_cores`: The walkers are moved ahead of everyone's turn on all cores at once, and their footsteps put on the ground on all cores, the map in bands: the same ground and the same places whatever the number of cores - one, two, three, four - in a crowd of walkers and in a town's morning; and on four cores or more, the walking at least a quarter faster than each in turn.
- `the_figures` (run by hand): The figures on a town of about 10,000 with work, each switch thrown in turn, over a day - the whole of it, and its hour of mid-morning with everyone at work: by hand, for the record in `dokumentation/performance-plan.md`. (AF_ONLY=16,32 measures those switches alone; AF_VIEW=1 as in play, the screen on the town's middle and those off it stepped every few ticks.)

### `tests/old_roads.rs` (1)

- `old_roads_bridge_seldom_and_short`: On the maps of seeds 1 and 2 the six roads there were bridged 63 times, over 5,177 px of water, up to 293 px at once (before 2026-11-16).

### `tests/painted_plans.rs` (1)

- `a_pictures_plan` (run by hand): A building's plan for its painted picture, at its first pose in a square its picture's side across (a mine or a quarry on a node of its own): what stands up of it in the materials' colours (a stone quarry's pit too) and its mask, 512 px, and the whole of it a world pixel to a pixel (`PLAN_FILE=barn PLAN_OUT=DIR cargo test --release --test painted_plans -- --ignored`; `painted-plan.md`, *Making a picture*).

### `tests/old_saves.rs` (2)

- `every_reference_save_loads_and_runs`: Saves made by older builds still load (the owner, 2026-11-24: old saves load, whatever it costs, `save.rs`).
- `write_reference_save` (run by hand): Writes a reference save of the game as it is now: a village a day old on a small map, as `tests/saves/$AF_NAME.fd`, and what it holds beside it.

### `tests/pathing.rs` (9)

- `soldiers_and_the_dead_cross_every_ground`: Over a mountain ridge by its pass, round a lake, through a stream, a stream's thin top and a stream a pixel across rock (since 2026-12-07: too thin to shut its cells, it stopped the dead on its bank), over a river by its bridge, and all of them at once: a company marches over and back in order - there in time, never strung out, every one by the one way, nobody stuck or on ground nobody crosses; a raid of the dead comes to the town the same way; and soldiers on attack go over to the dead and put them down.
- `the_dead_chase_soldiers_over_a_stream_a_pixel_across`: Swordsmen holding west of a stream a pixel across rock, a giant and six skeletons raised 50 px east of it: they come over to them and strike (till 2026-12-07 the way straight at their prey stopped on its bank - one pixel of water shuts no cell of the walking grid, and the water was waded only in a cell a stream shut; the owner's save, a lair's giants and skeletons in a heap on such a stream, shot at by bowmen they could not reach).
- `soldiers_and_the_dead_wade_a_river_but_not_a_lake`: The dead and soldiers wade a river, but not a lake (the owner, 2026-11-29: "we make the enemy be able to walk rivers, but not lakes, they will just be slow like in the moats"; 2026-12-05: "lets make rivers fordable for soldiers like the enmy can" - "but lakes is not fordable, or passable"). With no bridge over a river 24 px across, a raid of every kind from beyond it comes to the town all the same, and a company marched over wades it in order - none stuck, none on ground they do not cross. A river's cells are theirs to wade and not the villagers'; a lake's are nobody's - its rim and its ends neither.
- `with_no_way_over_a_company_halts_on_its_own_bank`: With no way over a lake, a company sent to the far side halts in order on its own bank - its march over there, under its order again - and so does one on attack against the dead over it (before 2026-11-26 its middle went on over the water, its soldiers left on the bank out of their places).
- `a_company_goes_round_far_in_order`: A long lake down a big map, 60 px across - wider than RIVER_WIDEST, so no river: nobody wades it - with land 400 px deep past its north end: a company sent over goes round it in order, there before dusk (before 2026-11-26 its field did not reach that far round; a river with a far bridge till 2026-12-05, when soldiers began to ford a river).
- `a_company_marches_straight_not_round_by_a_road`: A road from the company's ground round to where it is sent - up 312 px, across and down, about twice the straight way: the company marches straight over the grass, its middle within 60 px of the line and every soldier within 90 - by its field (570 px, a road 8 px wide; before 2026-12-16 it went round by the road, 306 px off) and beyond its field's reach (3,000 px on a 4,096 map, a road 40 px wide).
- `a_crowd_of_the_dead_comes_through_a_pass`: The dead crowd through the ridge's pass - forty, two giants, four hounds and six in armour - and come on to the town, none stuck.
- `a_company_marches_out_in_order_on_every_layout`: A company marches out in order on every layout.
- `marches_on_more_maps` (run by hand): Marches on more maps.

### `tests/raid_march.rs` (13)

- `a_raid_marches_bunched_and_opens_like_a_drop_before_the_town`: A raid marches bunched - a body about as deep as it is broad, a third of its front's breadth - and opens like a drop over the last stretch before the halt, its head before its tail, to a front some 480 px broad and still ranks deep when the horn blows. (Till 2026-11-29 it was that broad from where it rose, and all in one line once it stood.)
- `a_small_raid_is_a_bunch_not_a_long_line`: A small raid is a bunch before a part of the wall, not a line along all of it: 99 dead before a wall 640 px long stand under 200 px broad and ranks deep at the horn (one rank 672 px long, till 2026-11-29), and came there half as broad.
- `a_raid_is_no_broader_than_the_ground_before_the_wall`: Before a wall with rock close on both sides - 400 px of open ground - a raid of a thousand stands as broad as the ground and so much the deeper, not out on the rock: its front made anew for the room there is as soon as that is known, and all of it comes to the wall.
- `a_raid_keeps_to_its_slowest`: A raid keeps to its slowest: with giants in it - half as fast as the skeletons, and 1,700 px to go - the giants walk at its head and all of it comes before the town together: every giant no more than 150 px short of the halt's line as the first of the raid halts, and the horn within 700 ticks of that. (Till 2026-11-29 the skeletons were there 1,500 ticks and more before a giant, waited out their time for it and stormed without it; it came on alone.)
- `the_skeletons_go_in_first`: The skeletons go in first (the owner, 2026-11-29: "high end units should not go first ... make the base skeleton hit the meat grinder first"): of 300 skeletons, 60 armoured and four giants, the skeletons stand nearest the wall as the horn blows, the armoured and the giants behind them (the giants behind the armoured too till 2026-11-30, when they were slower: since then every kind walks at least a skeleton's pace, the owner's); and when the first of the armoured or the giants comes to the wall, four in five of the skeletons have been there already. (Till then the slowest set off first so that all came up together, and a giant walked the 300 px before everyone.)
- `after_the_horn_the_raid_keeps_to_its_giants`: After the horn the raid comes on at the pace of its slowest (the owner, 2026-11-29: "the skeletons can keep the same speed as the giants stay with them while getting closer"): of 300 skeletons and four giants, the first skeleton takes as long from the horn to the wall as a giant would (no less than four fifths of it; at its own pace half that), and as it gets there the giants are close behind - their middle no more than 150 px from the wall - and all of them at it within 900 ticks.
- `a_front_is_deep_before_it_is_broad`: The front a raid is given: deep before broad, in groups, no broader than the breadth it is made for and no fewer abreast than twice the square root of its number.
- `a_raid_passes_a_crag_well_clear_of_its_rock`: The dead keep clear of rock on their way (a play tester, 2026-11-29: "they will no longer hug the walls making them look stupid"; siege-plan.md, R1).
- `a_front_stands_in_packs_with_gaps_between`: From the fourth raid a front stands in packs (the owner, 2026-11-29: "if it is the same valley spreading them out when the pathts are close would look realy good, from wave 4"; the play tester: "many many atack paths maybe 20-30px apart"; siege-plan.md, R3): `Muster::fronted` with dice lays 300 out as six packs of uneven breadth, two files and more each, with five gaps of 24 to 72 px between them - 60 files and the gaps broad; other dice, another layout; where the ground is 400 px broad the gaps are a third of it at the most and the front fits it; without dice, and with too few for packs, the front is as it ever was.
- `from_the_fourth_raid_a_wave_stands_in_packs_before_the_town`: And so they stand before the town: 160 as the fourth raid stand at the horn with ground between their packs - a gap of 28 px and more in the row, north to south - and 40 px and more broader than the third raid's 160, which stand with none; every one of them comes to the wall.
- `packs_between_rock_keep_to_the_ground_there_is`: Packs between rock: with 400 px of open ground before the wall 300 as the fourth raid stand on it - none on the rock - and all come to the wall.
- `a_raid_gathered_is_ragged_not_on_a_ruler`: Ragged, not drilled (siege-plan.md, F): gathered before the town a raid stands in ranks but not on a ruler - of 300 at the horn, the sixty nearest the wall (its first rank) are not all the same distance from it: 1.5 px and more from their own middle, in the mean (0.6 on the ruler it was, measured before).
- `a_raid_keeps_a_wide_berth_from_rock_and_lakes`: On the march the dead keep a wide berth from rock and lakes (the owner, 2026-12-01: "it would be better if they walked in the forest, even if it is slower, keeping away from the mountain should be promoted ... so the army does not scrape the walls"; `nav::wide`): on the S valley (`headless::s_valley_town` - one whole S, two lakes against its north wall and one against its south, an 80 px gorge near the way in) a raid of 300 marches from the east edge to the town, the whole map in sight.

### `tests/raid_ways.rs` (7)

- `a_wave_comes_by_one_way_and_from_two_hundred_by_several`: A wave under 200 comes by one way, whatever the dice; from 200 by two at the most, from 600 three, from 2,000 four - 600 px and more apart, their shares adding up to the wave, the largest first, the same every time it is asked.
- `a_mix_is_dealt_out_to_the_head`: A mix is dealt out to the head: every kind's parts add up to it, by their shares.
- `the_bodies_of_a_wave_storm_on_one_horn`: The bodies of a wave storm on one horn: 300 risen by two ways before a walled town halt each before its own side, wait for one another, and the horn blows for both on the same tick; the first of each body is at the wall within 300 ticks of the other's.
- `a_small_way_rests_two_to_four_waves`: A small way rests after a wave has come by it (the owner, 2026-11-29): on a map of passes, where a pass is under a fifth of the ways together, a raid that comes by a pass leaves it out of the next two raids at the least and four at the most, and comes by it again after.
- `a_valley_wave_comes_by_any_way_and_rises_anywhere_across_it`: A valley's ways in alike, and the dead rising anywhere across one (the owner, 2026-12-01: "make the spawn location random and not fixed on the east side, this will make the enemy attack different parts of the wall" - mouth and gorges equal; a gorge carried a fifth of a wave at the most till then): on two valleys of 4,096 px the first RAIDS_EAST waves come by the mouth; of the next 90 of 199 strong, by one way each, every way leads a sixth at the least - a gorge the whole wave - and the mouth's rise at a dozen spots and more, each in its opening; the same asked twice, and the shares of larger waves the whole wave.
- `on_a_walled_map_each_raid_goes_for_a_stretch_of_its_own`: On a walled map each raid goes for a stretch of the town of its own (the owner, 2026-12-01: "spread them out against the wall, pick parts that is not fastest to walk by, but are possible to attack"; till then a raid met the town where its way did, and every raid by one way struck the same place): on a valley of 4,096 px, four raids of 120 each pick a spot on the halt's line by their dice - 250 px and more between the two furthest apart - and gather there, half of each within 150 px of its spot when the horn blows.
- `a_raiding_party_goes_for_the_least_defended`: Raiding parties (the owner, 2026-12-02): none till the main army's second wave has come, then about every other day; 15% to 30% of the last wave's skeletons, risen with no horn and no muster; they go for the least defended building - a house far out, not the one by the tower - and set it alight.

### `tests/roads.rs` (1)

- `the_first_stone_roads_are_laid_by_midsummer`: Stone roads in a town of the villagers' own (the owner, 2026-11-24: the first by midsummer).

### `tests/save.rs` (7)

- `a_saves_wider_bridge_is_laid_anew_at_its_width`: A save from when bridges were 25 px wide (the afternoon of 2026-12-06) loads with them 17 px wide, the owner's "30% thinner": the old rails and posts past the footprint taken up, the bridge as it is laid now, the rest of the map as it was.
- `a_saves_yard_is_drawn_anew_with_planks`: A save made before a look changed (the owner, 2026-12-06: a yard's edge in planks, a low rail till then) loads with the look of now: a large yard standing in it, its edge the old rail, is drawn anew with planks.
- `a_saved_game_loads_as_it_was`: A village a day old, saved and loaded: everything a save keeps comes back the same (saving it again gives the same bytes), the map's changed chunks are laid back on the map made again from its seed, and the navigation grid is made again as it was.
- `a_mined_stone_stays_gone`: The stone map (since 2026-11-26): made from the seed - some stones under the trees - and a stone mined is still gone once saved and loaded, the others all there.
- `a_save_from_before_saves_carried_over_is_refused`: A save from before saves carried over (bincode, by position) is refused, and its header still reads, so the menus can say why.
- `a_save_from_another_build_loads`: A save as another build of the game would have written it - a field it had not got yet, fields it had that this one has not, a building of a kind this one has not (spearmen's garrisons, taken out 2026-11-23), a good this one has not and one it had not - loads: the rest of the town as it was, that building pulled down, and the game runs on.
- `every_kind_of_tower_loads_as_itself`: Every kind of tower loads as itself (the owner, 2026-11-30: "make sure in a test that cannon towers are not loaded as any other tower"): a bow tower, a ballista and a cannon tower, each standing alone and each set onto a built stone wall, their stores filled (`fill_tower_ammo`), saved and loaded - each comes back the same kind, in the same place, on the wall where it stood on one, with what it had to shoot.

### `tests/search_speed.rs` (3)

- `the_search_finds_what_it_did`: Wherever the search as it was found a way (the cheapest), the search now finds one too, costing no more than a quarter over; where there was none at all, there is none now. (Now it may find a way where the old one gave up: its rough way first keeps it from combing the ground.)
- `search_speed` (run by hand): Search speed.
- `search_speed_on_a_map` (run by hand): The same on a map as the game makes it (4,096 px, seed 3): rivers, lakes, mountains - ways from the middle to anywhere 50 to 400 cells off.

### `tests/siege.rs` (7)

- `ten_skeletons_tear_a_house_down_within_the_hour`: Ten skeletons tear a house down in under a game hour, and it burns as they do; it falls smashed, not burnt, and is marked out again.
- `no_more_than_ten_tear_at_one_building`: Every one of the dead near a building turns to it, but no more than ten have one building: of sixteen round a house ten are on it and six go on.
- `a_giant_fells_a_house_in_one_blow_and_a_garrison_in_eight`: A giant fells a house with one blow; a garrison takes its eight.
- `a_giant_clubs_a_house_and_a_site_as_its_club_comes_down`: A giant's blow lands as its club comes down, the giant standing through the swing; it clubs a house's site down as it does the house - the site leaves no shell, both are marked out again (2026-12-16).
- `the_town_falls_with_its_hall_no_sooner_than_two_hours`: The town hall falls no sooner than two game hours after the first blow on it, however many tear at it - and the town falls with it: the game is over, the hall stands as it fell and takes no more.
- `a_damaged_house_mends`: A damaged building mends by itself with none of the dead near: a house knocked to half is whole again in six days (two till 2026-12-03: a mason mends it sooner, `tests/mason.rs`).
- `hounds_and_crows_harm_no_building`: Hounds and crows harm no building (the play tester: "birds,dogs cant kill the buildings"): beside a house and by the hall all day, neither is the worse for it, nor alight.
- `the_fallen_dead_lie_a_day_and_the_ground_stays_black`: The fallen dead lie a day and are gone by themselves, and the ground they fell on stays black eight days (a play tester, 2026-11-29: "Stop cleaning up enemy skeletons, make them disapear after 24h, make the ground black, darker"; the owner: the mass grave goes - siege-plan.md, C): six skeletons cut down by a house - their bones lie, one stain to a square of ground; the bones are there most of a day and gone after it; the stains after eight days.

### `tests/raiders.rs` (5)

- `raiders_charge_through_the_dead_and_back`: The charge: twenty raiders shoot as the dead come on, then ride straight through them to open ground beyond, wheel about and ride back through, again and again - and fell far more of them than as many swordsmen do.
- `hemmed_in_raiders_fight_with_the_sword`: Hemmed in - the dead with a lake at their backs, no open ground beyond them to charge to - raiders ride in and fight with the sword (and charge once the dead have come on off the shore).
- `raiders_put_on_hold_mid_charge_rein_in`: Put on HOLD mid-charge, raiders rein in where they are.
- `a_raider_needs_a_horse_and_its_hay`: A raider is hired only with a horse at the garrison: the horse farm's beyond its breeding pair are led there for the company, one each, and the farm breeds for them. A rider whose horse had its hay rides at RIDE_PACE; one without hay goes at a soldier's pace.
- `horse_armour_costs_three_mail_and_takes_two_more_blows`: Horse armour: three times mail's iron, coal and leather and its hours, made for raiders whose horses have none; worn, two more blows to fell the rider; taken up at the garrison; handed in when let go.

### `tests/start.rs` (3)

- `a_new_game_starts_with_its_hall_two_militia_and_two_bowmen`: A new game, on open land and in valleys, has its hall, barn and yard standing, two armed militia and two bowmen with full quivers out of doors, and arms for four more of each in store, which the villagers leave be.
- `bowmen_are_hired_at_the_town_hall`: Four bowmen hired at the hall of a new game take the bows in store and their arrows from the yard once out.
- `the_militia_explore_the_land_to_build_on`: Nothing is built on land not explored; the militia's walk opens it, for good, and a save keeps it.

### `tests/tide.rs` (14)

- `a_stone_wall_is_climbed_at_its_foot_and_walked_over`: A stone wall is climbed at its foot (the owner, 2026-11-29: "20s before the first blow, on the wall they will move normal speed again"): each of the dead stands WALL_CLIMB_TICKS before the wall - none is on it sooner, so out of reach of the blades up there as the soldiers are of its own - and is then over it at its walking pace, 16 px in under 80 ticks (some 760 at a crawl, till then). (Five in six up no later than 40 ticks after the climb's time - nine in ten, 57 of the 60, while every rank came to the wall at the same tick: since the skeletons go in rank behind rank, later that day, those coming up behind shove a few of the ones counting at the foot along the wall, and seven of the 60 take 40 to 200 ticks longer.)
- `a_wave_meets_a_sealed_wall_along_its_whole_face_at_once`: A wave meets a sealed wall along its whole face, and all at once: four fifths of the face's stretches with one of the dead at them (a sixth before), nine in ten of the wave at the wall within 250 ticks of the first (483 before) - and every one of them over it, each where it came.
- `a_gatehouse_is_one_more_stretch_of_the_wall`: A gatehouse is one more stretch of the wall (the owner, 2026-11-29): the wave takes the whole face, no more than a quarter of those at the wall before the gatehouse (a third to nearly half before, the rest in a file along the wall to it).
- `a_wall_before_part_of_the_town_is_stormed_by_those_it_faces`: A wall before a part of the town is stormed by those it lies before, and passed by the rest, who have a straight way to the town (the owner, 2026-11-29: "part of the horde yes, but not all"): of a wave some 630 px broad against 320 px of wall, a good share each way - none walks round the wall's end to get in behind it, none along it to climb it.
- `a_breach_draws_those_near_it_and_the_rest_keep_to_the_wall`: A section knocked out as the wave comes to the wall is a hole in the dam: those near it go through, the rest still over the wall where they stand.
- `giants_come_up_with_the_wave_each_to_its_own_stretch`: Giants come up behind the wave, each to its own stretch of the wall (till 2026-11-29 the skeletons of a raid shut out by a wall crowded before the nearest giant): the face is taken as without them, and the four giants come to it far apart - after half the skeletons (the owner, later that day: "high end units should not go first ... make the base skeleton hit the meat grinder first"; till then no later than 300 ticks after them, set off first so as to come up together), and no more than 1,500 ticks behind them.
- `a_moat_is_waded_and_the_wall_beyond_it_stormed`: The dead wade a moat and storm the wall beyond it (the owner, 2026-11-29: "make sure that moat works, that they can traverse them"): with a moat dug along every side of the sealed wall, a wave of 300 and four giants comes to the wall all the same - through the water, many of them in it at once - and the skeletons go over the wall beyond it: into the ring, over the east face or, the moat 15 px across (since 2026-11-30), as many as a third over the north and south faces near their east corners.
- `the_dead_walk_into_stakes_and_are_wounded`: Stakes before a wall: the dead see none of them and come on as without, and each that goes through takes a wound and wears them
- `a_powder_mine_sets_off_those_within_its_blast`: A powder mine going off sets off those within its blast, one after another, and not one further off
- `a_powder_mine_goes_off_under_three_of_the_dead`: A powder mine goes off under three of the dead, not under two; it fells them, and is marked out anew once they have gone
- `worn_stakes_are_raised_again`: Stakes worn through are raised again by the town's people within the day
- `the_dead_are_drawn_a_little_toward_the_soldiers`: The dead are drawn a little toward where the soldiers stand thickest (the owner, 2026-11-29: "aim for large concentrations of military might" - but "just a slight pull"): with forty swordsmen up on one stretch of the wall, more of the wave comes to that stretch than to the one as far the other side of the middle - a tenth more at the least, not half as many again - and the whole face is taken all the same.
- `a_soldier_in_sight_goes_before_a_villager`: A soldier in sight goes before a villager (the owner, 2026-11-29: they go for villagers and buildings "if no real threat to them are close"; till then the nearest of either): one of the dead with a villager a dozen pixels off and swordsmen thirty and more away goes for a soldier.
- `a_tower_before_the_town_is_passed_by`: A tower before the town is passed by (the owner, 2026-11-30: "make sure that skeletons dont attack tower"): with a tower 260 px east of the hall and 120 px aside of the straight way in, a raid of skeletons from the east comes to the hall and leaves the tower whole. (2026-11-29 till then a tower was as good a prize as a house, and set upon first.)
- `bowmen_behind_the_wall_stand_and_shoot`: Three companies of bowmen side by side 30 px behind the east wall, the middle one just inside its gatehouse, and a wave of 300 at the whole face - at 12 and more of its sixteen 40 px stretches at once - (the owner, 2026-11-30: "If bowmen garison is on gueard behind our wall, they will not path threw the gate ... if the enemy is pathing into there range then just hold where they stand ... make sure they dont clump up in on spot, make the enemy attack all the wall and they should stand still and start shooting from there positions"): on guard and again on hold, not one of them goes past the middle of the wall - out by the gatehouse, or to a night watch's post beyond it - each company stands where it was put while the dead are all outside, none drawn to another (none within COMPANY_ROOM of another even after, inside, about those who came over), and every one of them shoots.

### `tests/title_scene.rs` (1)

- `the_title_scene_is_a_quiet_town_at_dusk`: The title screen's scene (the owner, 2026-11-24): a town at dusk behind the menu, built out, its lanes and houses at every angle - not a game; since 2026-11-27 big enough to fill a 3840 x 2160 screen.

### `tests/town.rs` (1)

- `a_town_of_its_own_runs_a_season_without_stalling`: A whole town on a generated map, nobody playing (`dokumentation/testing-plan.md`, phase 5): run for a season, it must not stall.

### `tests/town_food.rs` (1)

- `town_food` (run by hand): A whole town nobody plays, watched for three things (the owner, 2026-11-28: "run simulations, find food industries that are too weak or too strong ... how the game progresses with fewer citizens at the start ... npc stuck on doors during the day"):.

### `tests/wall_path.rs` (14)

- `a_wall_drawn_through_many_points_is_one_wall_with_one_face`: The owner's star of walls: drawn at every strange angle, a wall is one line and shows the dead one face - its battlements on one side from end to end, a turret on each sharp corner - where the same clicks laid length by length turn their faces this way and that.
- `a_wall_chooses_one_side_by_itself`: With no side asked for, a wall faces away from the village along most of its length whichever way it is drawn; one run on from the end of another carries on that wall's face; a ring faces outward wherever it stands.
- `the_plan_is_the_wall_turrets_and_all`: What the tool shows is what is built: the plan's pixels are the wall's, every pixel of a turret among them, and nothing else is laid.
- `a_gatehouse_stands_clear_of_a_turret`: A road crossing the wall at a corner gets its gatehouse beside the turret, not on it.
- `soldiers_walk_the_wall_round_a_corner`: A company sent onto a wall beyond a corner, the only stairs before it, goes up there and walks the walkway round the corner, through its turret: every step a walked one, no longer than their pace. (No wall stairs are set on the corner itself.)
- `the_wall_tool_adds_and_takes_squares_and_flips`: A right click on a length drawn out puts a square there, on the wall, and the wall is shaped by dragging it - far enough, into a corner with its turret; a right click on a square takes it away; FLIP in its window, or F, turns the whole wall to face the other way, and so it is built.
- `an_old_saves_timber_stairs_are_still_climbed`: A save from before 2026-12-07 keeps its timber stairs - those its walls were laid with, straight out from the wall - and they are climbed as they were: up and down by them, over the face nowhere else; Clear takes one alone, and wall stairs keep clear of them.
- `a_saved_wall_keeps_its_turrets_and_its_stairs`: Saved and loaded, a wall keeps its corners and its wall stairs, the turned ones turned.
- `a_tower_goes_exactly_onto_a_turret_and_is_manned`: A tower in hand over a corner's turret goes exactly onto it, its door down the middle of the corner's inside, whether the inside is the narrow side of the corner or the wide one; beside the corner it stands on the wall as ever. Its crew goes in by that door and up, every step a walked one, and so do the bowmen of a company posted by it.
- `walls_joined_end_to_end_at_a_sharp_turn_get_a_turret`: Where a wall is run on from another's end at a sharp turn, a turret rounds the corner; carried straight on, none.
- `a_wall_added_onto_another_gets_a_small_tower_at_each_foot`: A long wall, then a U added onto it: a turret where each foot of the U sits on the long wall, whole - the long wall's stones there laid as the turret's, never taken up: while the U is only marked out the long wall stands unbroken. A tower in hand goes exactly onto such a turret and can be built there. Pulled down again, the U leaves the long wall as it was; the long wall pulled down under a foot leaves the U standing.
- `an_old_saves_joined_walls_get_their_small_towers_on_loading`: A save from before 2026-12-07 has the long wall and its U as lengths laid one by one, joined, with no turret: loaded, each end that sits on another wall gets its turret, and a second load changes nothing. The stairs such a save's walls were laid with keep their stones. Where one length carries straight on from another, none.
- `a_loaded_save_has_its_joined_walls_small_towers`: The same through a real save: the long wall and its U laid length by length, saved, loaded - the turrets stand, the long wall is whole, and saved and loaded once more it is the same.
- `walls_marked_out_together_get_their_small_towers_too`: The long wall and the U marked out together, neither built yet: the joins are joins all the same, and built in either order the turrets stand whole.

### `tests/workplaces.rs` (2)

- `every_workplace_makes_its_goods`: Each workplace, set up on its own, does its work (the owner, 2026-11-24: "test each building, try to make sure it behaves as it should").
- `a_cannon_maker_fills_up_before_it_casts`: A cannon maker between casts is filled by its founders with all it keeps - the iron, wood and coal of CANNON_HELD cannons - before they begin the next, with its cart (the owner, 2026-11-30: it began each with what was there, half or less); and once the town has the cannons it keeps, they fetch nothing.

### `src/audio.rs` (11)

- `a_slider_is_linear_in_level`: A slider is linear in the sound's level: half way, half as loud.
- `every_noise_has_a_sound`: Every sound built in reads as Ogg, and every noise has a take to play.
- `the_town_has_its_sounds`: The town's sounds are built in: the murmur's two beds, and four takes each of a cart, a horse cart and a door.
- `a_crowd_is_where_people_gather_in_sight`: A crowd is counted only by the hall (a market, an alehouse) and only on screen: villagers out in the fields are not one.
- `worksite_and_fire_follow_what_is_seen`: The worksite's bed follows builders at their place on screen, the fire's buildings burning on screen.
- `pigs_horses_and_an_inns_crowd`: Pigs are heard at a pig farm with a flock, horses at a horse farm that keeps some; an inn's crowd is those by the inn, not the hall.
- `buildings_have_their_sounds`: Each building heard at work has a sound built in, and it opens.
- `the_battle_music_ends_with_the_battle`: The day's tunes (four), the night's, the threat's and the battle's (two each) are built in, and open as streams.
- `the_town_has_its_tunes`: The town has its tunes.
- `a_device_plays_or_stays_silent`: The device plays what it is asked - or, with no sound device (the headless runs, a machine that only tests), nothing, and the game goes on. (The master volume at 0: a machine with sound stays quiet too.)
- `sounds_are_heard_where_the_camera_is`: A sound in the middle of the screen is heard at full loudness and centred; one at the right edge quieter and to the right; one off screen not at all; zoomed out, quieter; a horn everywhere, at full loudness.

### `src/lenient.rs` (1)

- `a_changed_struct_reads_what_it_can`: A save of the struct before its fields, variants and arrays changed reads as the struct after: fields added are zero, fields gone passed over, a variant gone the first and noted, an array made up, a number clamped.

### `src/peaks.rs` (1)

- `the_peaks_stand_on_the_mountains_only`: The mountains' height map stands only on the mountains, is the same for the same map, and leaves the ground as it was.

### `src/render/font.rs` (1)

- `sentence_case_keeps_keys_and_figures`: The UI's font: PixelLab's bold 12-pixel font (`font_atlas`, cut from `assets/ui/font/a_bold12.png` by `tools/font_atlas.py`), each letter its own width, drawn in the UI layer's finer pixels at two screen pixels a font pixel.

### `src/render/figure.rs` (1)

- `the_axe_turns_from_behind_the_shoulder_gathering_speed`: The axe turns about the hand through the right side, as long all the way: ahead at the blow, behind the right shoulder at the top, each step of the swing down longer than the last; and the frame's steps (`CHOP`) are that turn to the nearest eighth.

### `src/render/herd.rs` (1)

- `sheep_flock_and_pigs_wander_inside_the_pen_smoothly`: A pen's flock and pigs stay inside its fence, none of them jumps or turns at once from one frame to the next, walking or grazing, and the flock does go about the pen.

### `src/render/mod.rs` (3)

- `a_stone_roads_cobbles_are_tight`: A stone road's cobbles are tight (the owner, 2026-12-06: "tighter ... less dirt"): of 100 x 100 pixels, fewer than a third are joints (the round cobbles had 36%) but more than a fifth, so the stones stay apart.
- `drawn_after_the_fog_is_marked`: While the window fogs the frame (`Renderer::gpu_fog`), what is drawn after the fog - the war map, the bubbles, the interface's marks - is marked, so the window leaves it unfogged; nothing before it is. A blend after it lies over the ground fogged first, as on the processor, so out of sight it does not show the ground unfogged. A whole blend onto a painted hole (a flag, a company's way) is marked too.
- `smoke_on_a_hole_keeps_its_light_and_lets_green_show`: Painted (a hollow frame), smoke blended onto a hole keeps the light there (`Frame::under`), and a selected building's green blended over faint smoke still shows nearly whole (the owner, 2026-12-06).
- `a_puff_at_no_alpha_leaves_a_hole_alone`: a blend at no alpha - a puff of smoke in its last moment - leaves a hole of a hollow frame open, with its light (2026-12-06: it laid its grey as the light, a puff-shaped shadow on the painting).
- `a_views_pieces_cover_it_edge_to_edge_on_the_map` (the window's tests, `painted/woods.rs`): at every step of the zoom ladder a kept piece of the woods is a whole number of world pixels and of texels, a view's pieces cover all of it that is on the map once and none lies off it, and the step out shows as much more round the same middle as its level is coarser.
- `the_hour_turns_the_shadows_not_a_pieces_look`: a kept piece's look is the same at midnight, noon and in the evening of a day in mid-season; shadows none by night, short and straight up the map at noon, longer later.
- `a_pieces_look_steps_with_the_seasons_turn`: over the day round autumn's first moment a kept piece's look changes 64 times at one world pixel to a frame pixel, 32 at two, 16 from afar; not once two days later, nor in the first spring.
- `every_piece_is_looked_over_in_turn`: 14 pieces of 44 rows at 120 rows a frame have all had their trees summed again within six frames (`in_turn`; from every seventh piece each frame, four of each seven never had).
- `a_trees_shadow_is_cast_by_nearly_its_own_radius`: each of the 16 sizes of tree casts its shadow by a radius within 0.6 world pixels of its own, and no shadow falls further than the pieces' shadows are laid beyond their edges.
- `the_dark_beyond_the_map_is_copied_as_it_would_be_lit`: `render::on_map` is the frame's pixels whose middle lies on the map; by night, the dark beyond the map's edge that the light copies in where nothing was drawn (`Beyond`) is the dark it makes pixel by pixel where something was (2026-12-06, `painted-far-plan.md`, phase A).

### `src/render/palette.rs` (2)

- `the_grass_keeps_its_colour_but_in_winter`: The painted grass keeps its colours in summer and spring, and in winter much less of them, as the frame's grass is near grey then.
- `the_lakes_freeze_only_with_the_snow`: No ice on the lakes in autumn, when no snow lies (the owner, 2026-12-16): it comes and goes with the snow, all of it in midwinter.

### `src/sim/dead.rs` (5)

- `a_raid_whose_way_leads_off_by_its_spot_still_gathers_there_and_storms`: A raid sent for a stretch of the town where its own way runs along the line it halts on, not in to it, still comes in to that line by its spot, gathers there and storms (`Game::keeps_rank`: the front at the spot faces straight in).
- `a_raid_set_down_by_its_spot_where_its_way_leads_off_comes_in_to_the_line`: One come to its raid's spot but not yet where it halts, its own way leading off and out of the spot's reach, steps straight in (`Game::aim_step`; the owner's save, 2026-12-02: each went its way out of reach and was brought back, a step each tick, and the raid stood 80 px short of the line for good, never halting).
- `the_hall_holds_twice_as_long_with_a_soldier_by_it`: The town hall under blows (siege-plan.md, B; the play tester, 2026-11-29: "town hall should take minimum of 30s to fall, if defending npc army are close then 60s to fall"): struck as hard as can be every tick it stands HALL_FALL_TICKS from the first blow, and HALL_HELD_TICKS with a soldier within HALL_GUARD of it - one further off does not hold it.
- `the_dead_walk_a_stone_bridge`: A bridge is walked by the dead, of wood or upgraded to stone (whose deck stands as a building's floor: the owner, 2026-12-06).
- `what_is_found_by_square_is_what_a_whole_look_finds`: What the dead find by square is what a look over the whole town finds (2026-11-29, `dokumentation/horde-plan.md`, phase 5): the building at a pixel (`building_by` against `building_at`), whether any of the dead is near a place (`dead_near` with and without `keep_dead_by`), and whom one of them goes for (`nearest_prey` with and without `Living`) - over a town with a wall, houses, villagers and soldiers, and a few hundred of the dead about it.

### `src/sim/nav.rs` (3)

- `a_blocks_costs_are_each_cells`: A block's costs worked out in two passes are those worked out cell by cell: on a grid of every kind of ground, shut cells among them, out to the map's edges.
- `the_dead_pay_for_ground_close_to_rock_and_water`: The dead keep off natural hard ground (siege-plan.md, R1): a cell costs them more the nearer a mountain's rock it lies - one, two, three cells off - and beside water; nothing more beside a house or a wall, which are what they come for, nor on a bridge's deck; a stream's own cells cost what they did.
- `a_narrow_pass_is_still_a_way_for_the_dead`: A pass two cells wide between rock is dear and still a way: the margin shuts nothing.

### `src/sim/plan.rs` (1)

- `people_move_house_nearer_their_work`: People move house nearer their work (the owner, 2026-12-03): into an empty house by it, the children left behind taken in next door; and where it is full, changing homes with one who works elsewhere.

### `src/sim/settle.rs` (2)

- `a_kind_that_found_nowhere_is_left_alone_a_while`: A kind that found nowhere is not looked for again for SEEK_REST ticks, twice as long after each search in a row that found nowhere, doubled SEEK_DOUBLINGS times at most; a second search in the same pass is made; a place found ends the wait.
- `a_block_of_town_houses_has_one_turned_at_its_end`: A block of town houses the villagers found has one turned at its end (the owner, 2026-11-29; `corner_house`): of sixty founded on open ground one in ten at the least stands a quarter turn, a little off, across the end of a row - beyond the row's last house, its front by the row's - and no block has two.

### `src/sim/squares.rs` (1)

- `points_by_square_are_those_a_whole_pass_finds`: Every point is found in its own square, in the order given, and those near a place are those a pass over the whole list finds.

### `src/sim/wall.rs` (7)

- `the_curve_passes_its_points`: The curve passes its points.
- `samples_run_by_length`: Samples run by length.
- `the_band_is_whole`: The band is whole: across it at every step along there are at least WALL_WIDTH - 1 pixels, at every angle and round a bend.
- `a_path_is_whole_round_every_turn`: A wall through three points, at every turn from 10 to 170 degrees either way, on long legs and short: its samples run on without a break, someone on its top moves no further than they walk, and the band is solid, round the outside of a corner too; a turn past 60 degrees is a corner, a gentle one on legs too short to round it a corner again.
- `sections_partition_the_wall`: Sections partition the wall.
- `an_end_seals_against_rock_and_water`: An end seals against rock and water.
- `roads_across_get_a_gatehouse`: Roads across get a gatehouse.

### `src/sim/war.rs` (3)

- `the_man_behind_steps_up`: Ten in three ranks of four: the second of the front rank falls, the man behind him steps up, and the one behind him; nobody else moves.
- `a_soldier_slides_up_beside_a_shut_spot_and_stands`: A soldier before a spot they cannot step onto - an open pixel in a cell the walking grid has shut - slides up beside it and stands: no further along than the spot lies, never past it and back again. (A full step each way took the owner's bowman to and fro before his tent's standing spot at every tick, 1.5 and 1.8 px off, for days.)
- `soldiers_and_the_dead_wade_a_stream_and_a_river`: Soldiers and the dead wade a stream, slowly, and a river (soldiers since 2026-12-05, the owner's); villagers keep to their bridges. Across a stream from the town the dead are not taken for shut out by a wall (the owner, 2026-11-26: a giant stood for good on a stream's far bank).

### `src/ui.rs` (56)

- `every_build_tab_has_a_digit_for_each`: A garrison opens one window (the owner, 2026-11-30: "no building should ever launch 2 windows"): its ARMY tab first, its STORE tab the card in the panel's place; either X lets it go, and opened anew it is on ARMY again.
- `a_site_opens_its_sites_card`: A building under construction opens its site's card - its progress and what it still needs - not its finished panel (the owner, 2026-12-06).
- `a_garrison_opens_one_window_with_tabs`: A garrison opens one window with tabs.
- `the_town_plan_pinned_stays_open`: The town plan has a pin of its own (the owner, 2026-11-24): pinned, it stays open with the hall let go and another building's card open; its X closes it, and it is gone till the hall is clicked again.
- `a_workplace_star_is_its_priority_and_troubles_are_signs`: A pinned workplace's star is its priority: clicked, it is put first (always full), clicked again, back in the work order; it has a tip.
- `a_bridge_is_drafted_bank_to_bank`: A bridge is drafted as a wall is (the owner, 2026-12-06): pressed on one bank and dragged into the water, it is laid from bank to bank, its markers on its ends; its far end's marker dragged far up the far bank, it lands on the bank as before; Enter lays it, and the tool is put away (2026-12-16).
- `a_wall_is_clicked_and_starred_whole`: A wall going up is clicked as any building (the owner, 2026-11-27): its card is its whole line's, with a star; clicked, the star puts every piece of it still going up first, clicked again, none.
- `a_workshop_card_is_a_block_of_ins_and_outs`: A workshop's card shows what it makes as a block: every good that goes in (a tannery's hides and its wood for the bark), each with what a batch takes and what is here of the most kept, > what comes out; those goods leave the grid, which has no PRODUCTION or NEEDS names.
- `a_buildings_health_is_on_its_card_and_damage_is_its_sign`: A building's health shows (siege-plan.md, B: "give helth bar to buildings, when clicked"): HEALTH on its pinned card, in hundredths; and torn at, the damaged sign over it with how much is left - over the town hall too, which has no card to say it.
- `house_and_site_cards_are_pictures`: A house's card: its people as pips, an empty pantry as the no-food sign; pointed at, the pips and the words.
- `the_town_plan_names_its_icons_in_tips`: The town plan's groups are icons with their names in tips, and so are a town planner's zones on its panel.
- `a_click_on_the_crowded_hall_pins_it`: A click on the town hall pins its card though its settlers crowd round it (the nearest of them took the click before).
- `a_middle_click_copies_a_building_with_its_settings`: A click of the middle button - a drag of it moves the view - or Ctrl+C takes a building like the one pointed at in hand, turned the same; the one placed is a site set as the first is (the owner, 2026-12-03).
- `a_click_on_a_manned_tower_pins_it`: A click on a tower is the tower's - its card and its panel - never that of its crew or the villagers up on it (the owner, 2026-11-30).
- `the_hall_opens_its_plan_alone_and_the_house_shows_the_town`: A click on the town hall opens its town plan and nothing else - no card of its own, no town screen - and a second closes it; the house among the left-hand buttons opens the town screen clicked, not pointed at (the owner, 2026-11-29; shown while pointed at till 2026-11-30, the owner: "only opens if clicked not hover").
- `the_people_show_their_card_on_hover`: The people figure at the top bar's left shows its card on hover (the owner, 2026-12-10; on a click till then): kept while the mouse moves onto the card, whose last line clicked takes the view to where the latest loss was; gone once neither is pointed at.
- `a_goods_group_says_how_full_its_stores_are`: The food's, the arms' and the other goods' tables and panels say which stores keep them and how full those are (the owner, 2026-11-30): the food the barns, the arms the armories - the yards while none stands - and the other goods the yards; a good of its own none.
- `a_goods_figure_clicked_opens_its_panel_in_the_tables_place`: The food in the top bar (the owner, 2026-11-29): pointed at, its table; clicked, the table gone and where it is made open under it; clicked again, that shut and the table back as it was.
- `the_statistics_scroll_when_too_tall`: The statistics, taller than the room under them, scroll as a pinned card does (the owner, 2026-11-29: at 1920 x 1080 they ran off the screen): a scrollbar, the wheel over them scrolling them to the end and no further, and not zooming the map.
- `tab_sets_the_figure_and_types_the_next`: Tab in a typed figure (the owner, 2026-12-06): sets it and types the field below, Shift and Tab the one above, round from the last to the first; the statistics scroll to the field; a store's list goes down its left column, then its right.
- `the_long_lists_are_searched`: The search fields (the owner, 2026-12-06): Ctrl+F gives the statistics' the keys, the letters typed leave only the goods whose name holds them - and move no view, pick nothing; Enter leaves the field with the list still searched, Escape clears it. A pinned barn's list has its own, and Ctrl+F goes to it first.
- `the_statistics_take_a_typed_min_target`: A good's minimum target on the statistics (the owner, 2026-12-01): its field clicked takes a typed figure, Enter sets it.
- `a_tower_pointed_at_shows_every_towers_reach`: A tower pointed at shows every tower's reach: its own in gold, the others' paler, so the ground no bow covers shows (the owner, 2026-11-24).
- `rings_show_while_their_kind_is_in_hand`: With a town planner or a tower in hand, every one's ring shows - a planner's site too - wherever the cursor is, off the map as well (the owner, 2026-11-24).
- `a_planners_site_can_be_set_before_it_is_built`: A town planner's site has its panel too: its build area set before it is built, the villagers building there only once it is (the owner, 2026-11-25) - a tab away, the site opening on its card (the owner, 2026-12-06).
- `a_paving_yard_sets_the_road_stone_on_its_panel`: The stone roads' slider is a paving yard's (the owner, 2026-11-27): the town plan has none; a yard's panel has it, 10 stone a day to begin with; clicked at its far end, 100; at its near end, none - and the town's road stone is what its built yards set aside; its card charts the stone used over seven days.
- `only_a_town_planner_builds_of_itself`: The town hall plans nothing (the owner, 2026-11-27: "town hall does not support auto build"): no build area round it, nor its box and sliders on the town plan.
- `a_company_struck_out_of_view_is_told_of`: A company struck out of the view is told of, once while the fight lasts; one struck in view is not; a lair found is not (since 2026-12-08) (the owner, 2026-12-05).
- `a_right_click_while_the_view_pans_sends_and_shift_adds_stops`: While WASD pans the view, a right click sends the company to the point clicked (not a line), and each Shift + right click adds a stop, the way kept (the owner, 2026-12-05).
- `the_dead_notice_closes_after_ten_seconds`: The notice that the dead have come closes by itself after DEAD_NOTE_SECS; one without a timer stays (the owner, 2026-11-26).
- `a_hauler_has_no_ring`: A hauler has no ring; a store and a garrison still do (the owner, 2026-11-26).
- `the_skull_goes_to_each_group_of_the_dead`: The top bar's skull clicked goes to each group of the dead in turn, the biggest first, and round again (the owner, 2026-11-25).
- `every_menu_entry_has_its_own_picture`: Every build menu entry and the town hall's button has its own picture, found by its name (the owner, 2026-11-26: by place, the bridge showed a graveyard and the town planner a fire brigade).
- `a_new_game_starts_with_the_town_hall_in_hand`: A game whose hall is still to be placed starts with the town hall in hand (the owner, 2026-11-26) and the minimap up, a click on it moving the view and placing nothing (2026-12-04); a game loaded starts with nothing in hand.
- `the_top_bars_tips_lie_over_a_pinned_card`: The top bar's tips lie over a pinned card (the owner, 2026-11-26): a good pointed at in the top bar shows its table the same with the barn's card pinned beneath it as with none.
- `a_skull_floats_up_and_fades_where_someone_died`: Where someone dies a small skull floats up and fades out (the owner, 2026-11-29; a skull on a plate for a day till then): there at once, higher and fainter LOSS_MARK_TICKS / 4 * 3 on, gone after LOSS_MARK_TICKS; none for old age, nor for one who moved away.
- `a_skull_marks_where_the_next_wave_rises`: On the war map a skull marks where the next wave rises (the owner, 2026-11-27): the first raids come from the east, so with the view on the town it is not shown (pinned to the view's edge till 2026-11-27); with the view on the spot, it stands on it, and pointed at tells the day and the side; with the war map off, none.
- `the_war_map_button_turns_it_off_and_on`: The war map's button under the gear (the owner, 2026-11-26): clicked, the war map goes off; clicked again, on - as T does.
- `the_necromancers_are_counted_in_the_top_bar`: The necromancers on the map have their own figure in the top bar, their count (the owner, 2026-11-25), none while there are none; a click goes to each in turn.
- `an_order_does_not_shift_the_workshops_card`: A workshop that makes to order keeps its card's layout when an order is given (the owner, 2026-11-29: a woodwright built, an order made, everything shifted down): the band and the chart are there before the first order, so the order rows under them stay where they were.
- `arrows_are_counted_by_the_arrow`: Arrows are shown and typed by the arrow, kept by the sheaf (the owner, 2026-11-24): 45 typed into an arrowsmith's order is three sheaves, shown as 60; a store's three sheaves are 60 in its tip.
- `statistics_name_each_good_in_its_tip`: The statistics are a line a good: its tip names it, with what is in store and what was made.
- `a_foragers_days_end_with_today`: A forager's card charts the food it gathers, today's so far last, and so does the statistics panel (the owner, 2026-11-24: a mine that worked looked idle with only whole days shown).
- `a_mines_horses_are_shown_as_its_tools`: A mine's card shows its horses as its tools: the hay they eat, and +30% while a fed pair walks the gin, nothing without (the owner, 2026-11-24).
- `the_war_panel_marks_have_tips`: The war panel's figures are marks with tips: the first line's first is the soldiers, and the losses' line says what was lost.
- `the_build_menu_says_one_short_line`: What the build menu says of a building is one short line (the owner, 2026-12-04), so its tip keeps beside the list.
- `the_town_screen_buttons_open_their_panels`: The town screen is a card: its WAR button opens the war panel, its WORK ORDER button the work order; its figures have tips.
- `the_town_screen_locks_the_population`: The town screen's population lock: the padlock locks it (the cap the villagers rounded up to 100), + and - move the cap by 100, the figure clicked takes a typed cap, and the padlock opens it again.
- `a_held_card_stays_and_the_next_opens_beside_it`: A building's card pinned is held (the owner, 2026-11-24): pinned by the pin beside its X, the hall's card stays; a store clicked opens its card beside it, the two apart; a good clicked on the held card still sets its flow there; Esc closes the other card, never the held one; the held one's X closes it.
- `windows_open_by_what_opened_them`: Where windows open (the owner, 2026-11-28): the left-hand buttons' in a row from beside them - the town screen, statistics, the war panel, none over another; a garrison's panel where its card would be (one window, 2026-11-30); a picked company's order menu just above the minimap, or clear of a panel already standing there, which is not moved aside for it (2026-11-30); and none of them over the left-hand buttons or the minimap.
- `a_companys_figures_say_their_words_in_tips`: A picked company's figures are pictures with the words in their tips (2026-11-28): its soldiers of its size, and the ground it engages over.
- `a_wall_shows_its_slits_toward_the_dead`: A wall in hand shows its killing slits toward the dead (the owner, 2026-11-24): along a straight 60 px wall a white 2 x 2 dot before each slit - one every BATTLEMENT pixels - all on the dead's side, none on the town's.
- `a_card_tips_what_its_pictures_mean`: A pinned card's goods and picture rows say in a hover tip what the card leaves unsaid: the town hall's goods, each by its name.
- `a_card_taller_than_the_screen_scrolls`: A pinned card taller than the room under it - the town hall's, in the window as it opens (320 x 180 UI pixels) - shows a band of itself with a scrollbar (the owner, 2026-11-23): the wheel over it scrolls it to the end and no further, and leaves the zoom alone; the thumb dragged up scrolls it back; a good scrolled into the band is clicked where it is drawn.
- `the_tabs_stay_clear_of_the_minimap_and_the_side_buttons`: No build menu tab under the minimap or the left-hand buttons, from a 1280-wide window (320 UI pixels) up, the minimap at its smallest, as the game comes and at its largest: the minimap once hid STORAGE.
- `the_minimap_is_sized_by_its_corner`: The minimap's top left corner dragged makes it larger or smaller, its bottom right kept, from MINIMAP_MIN to MINIMAP_MAX - the view not taken anywhere by it (the owner, 2026-12-02).
- `a_burst_of_wheel_events_is_a_step`: The wheel in a browser comes as a burst of events, and a burst is a step (the owner, 2026-11-30: "The scroll in the web version of the game is to sensetive ... cant zoom one step"): one event, one step; a second of events a frame - a trackpad flicked, momentum and all - a step and one each WHEEL_REPEAT after, not sixty; after a pause, or turned the other way, a step at once.
- `a_zoom_key_steps_about_the_middle`: A zoom key (numpad + and -, Page Up and Down: the owner, 2026-11-30) steps the view one step out or in about its middle, wherever the mouse is.

### `src/ui/army.rs` (7)

- `a_companys_place_is_its_bodys`: A company's place is its body's (the owner, 2026-12-06: its strength bar hung far off it): eight together and two 600 px off toward the town, the middle of the eight.
- `a_groups_key_keeps_and_picks_companies`: Ctrl and a group's key keeps the companies picked in it (out of it those no longer picked), the key alone picks them, and again takes the view to them.
- `the_hire_figure_is_what_is_set`: The garrison's panel shows the company's size as set, up to sixty, whatever the garrison has out already (the owner, 2026-11-24: it showed the room left, 49, while + raised a figure behind it to 60, so - took steps to show); + at sixty stays at sixty, and the first - is seen at once.
- `shift_and_ctrl_step_further`: A company's size at a garrison: - and + step five, Shift ten, Ctrl twenty-five, both all the way, five the least; at the town hall one, Ctrl five, Shift ten, one the least (the owner, 2026-12-07).
- `a_companys_eye_shows_it`: The eye at the end of a company's row in its garrison's panel picks it out and takes the view to it, as close as it goes: over its front line out of doors (just hired, where it meets), over its garrison when it is at home.
- `a_towers_crew_slider_sets_its_crew`: A tower's panel has a slider for its crew: pressed two fifths along, a crew of four (the owner, 2026-11-26).
- `a_ballista_shows_its_bolts_and_its_reload`: A ballista's and a cannon tower's panel show their ammunition and their reload as a ring, as a workshop's batch (the owner, 2026-11-30): the bolts or shells in store of the most, and how far wound or loaded - a quarter wound, a quarter of the ring.

### `src/ui/card.rs` (4)

- `a_days_tip_is_the_day_pointed_at`: Pointed at, a chart of the days names that day alone; off its bars, the year (the owner, 2026-11-24).
- `a_workplace_put_first_says_so_pointed_at`: A workplace put first says so when it is only pointed at.
- `a_yards_card_lists_its_goods_with_boxes`: An arrow supply is one box of 600 arrows, iron-headed and wooden sharing it (the owner, 2026-11-26: its card said 60, the sheaves of both kinds added up): its card counts by the arrow.
- `an_arrow_supply_holds_six_hundred_arrows`: An arrow supply holds six hundred arrows.

### `src/ui/menu.rs` (3)

- `the_title_menu_is_stepped_by_keyboard`: The title menu by keyboard (PlayDrop's testers, 2026-12-10): with no save it opens on NEW GAME, Tab and Down go over the live buttons only and round from the end, Up and Shift+Tab back; with a save it opens on CONTINUE.
- `the_new_game_page_is_played_by_keyboard`: The new game page by keyboard: it opens on START and Enter starts; Up goes to the first wave's row, where Left and Right pick (never a plank that cannot be picked); Down from BACK round to the map's row.
- `the_title_menu_shows_the_save_and_the_record`: The title menu (the owner, 2026-11-27): the day and people of the save CONTINUE loads under it, the longest-held town at the foot; with neither, no lines; and its buttons still pressed where they are drawn.

### `src/world.rs` (2)

- `a_river_does_not_deepen_the_lake_it_crosses`: A river laid across a lake leaves the lake's water as it was - no deep channel through its shallows (the owner, 2026-11-24) - and is deep down its middle on the land either side.
- `a_row_of_heights_is_each_points`: A row of heights is `height` at each of its points: on the map and off either edge of it, a pixel at a time and many.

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
