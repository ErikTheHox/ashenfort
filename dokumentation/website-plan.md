# The website, the trailer and the game in a browser (research and plan)

Status: research and plan 2026-11-27, the owner's choices in (end of this file). Phase 1 (the
pictures) built 2026-11-28: `--scenario promo` (`src/promo.rs`), 25 pictures (*Pictures*,
below, as built). Phase 2 (the site) built the same day, **in a repository of its own**,
`ashenfort-site` (the owner: "lets make the website in its own repository, i want to keep it
separate"): *The website*, below, as built. Wherever this plan says `site/`, read that
repository. Phase 3 (the browser demo) built 2026-11-28: *The game in a browser - as built*.
Phase 4 (the trailer) built 2026-11-28: *The trailer*, as built.
**The site is live at https://ashenfort.com since 2026-11-28** (*Where it is served*, as
built); the game's repository is still private and not yet renamed, so the site's links to it
lead nowhere till phase 5.
The site's address is `ashenfort.com` (the owner's, 2026-11-28). The owner's ask: a promotion website
in HTML - pictures, videos, links to GitHub - for a game that is to be "total open source, free
to do whatever you want with"; a video made automatically, as one of the last steps; and the
game built to run in a browser if it can be.

In short:

- **A website:** yes, a plain HTML page in the repository, served free by GitHub Pages once the
  repository is public.
- **Pictures and a trailer made automatically:** yes. The headless scenarios already draw the
  game without a window; a `promo` scenario writes the pictures and a `trailer` scenario writes
  frames that `ffmpeg` turns into a video, with the game's own music. No screen recording.
- **The game in a browser:** yes, as a **demo** - one thread, the small map, at first without
  sound and saves. The real game, which scales to the limit of the machine, stays the download.
- **Open source:** a licence file, and three things to settle before the repository is made
  public (below, *Going open source*).

## What was measured (2026-11-27)

`cargo build --release --target wasm32-unknown-unknown` (the browser's target), on `main` as it
was:

- **The library compiles unchanged** - the sim, the world, the renderer, the interface, saves
  and the headless scenarios (`ashenfort`, everything but `app.rs` and `audio.rs`).
- **One error**, in the window's `audio.rs`: `kira` has no streaming sounds in a browser
  (`kira::sound::streaming` is left out there).
- The window is `macroquad`, which runs in a browser as it is (WebGL through its own small
  loader, `mq_js_bundle.js`).

Nothing has been run in a browser yet. What follows was found by reading the code.

## The game in a browser

### What breaks, and what to do about each

| What | Where | In a browser | What to do |
|---|---|---|---|
| Threads of our own | `app.rs` (`loading`: the world made on a thread behind the loading screen), `save.rs` (the autosave's writing) | `std::thread::spawn` fails | Make the world on the frame's thread, in steps, so the loading screen is drawn between them; no thread for saves |
| `rayon` | terrain, nav, render, light, the villagers' step | Falls back to one thread by itself (its documented behaviour where threads are missing) - but a pool asked for by hand does not: `sim::background()` (`ThreadPoolBuilder`, the fields' threads) would stop the game | In a browser `background()` runs its work on the caller |
| The clock | `Instant::now`, `SystemTime::now` in `app.rs` and `save.rs` | Both stop the game | macroquad's clock (`get_time`, `miniquad::date::now`) |
| Files | saves, `settings.txt`, `scores.txt` (`std::fs`) | No file system; the calls fail quietly | First: no saves (CONTINUE and LOAD greyed), settings last as long as the page. Since 2026-11-29: one save, in the browser's IndexedDB (settings still last as long as the page) |
| Sound | `kira` over `cpal` | No streaming; and `cpal` there needs `wasm-bindgen`, which macroquad's loader does not speak | First: silent. Since 2026-11-29: the page's own Web Audio (`web/ashenfort.js`), the same sound as on Windows - panned, varied, faded, the beds and the tunes |
| Size | 33 MB of the 40 MB exe is sound, built in | A page should not fetch 40 MB | No sound built in (4.8 MB, 1.6 MB gzipped); the sound files beside it, fetched one after another once the game runs: the effects (5.1 MB) from the start, a tune (about 2 MB) when it is to play |
| The map | 16,384 px takes about 1.1 GB and several seconds on many threads | A browser tab has 2 to 4 GB at best, and one thread | The small map only (4,096 px, about 70 MB by the same ratio); 8,192 if it proves quick enough |
| Keys | F8, Esc, Ctrl+W ... | The browser keeps some for itself | Check the bindings; a FULL SCREEN button |

All of it is in `app.rs`, `audio.rs`, `save.rs`, `settings.rs` and one function of the sim -
behind `#[cfg(target_arch = "wasm32")]`, so the Windows and Linux builds do not change.

### What it will be

A **demo**: the same game - the same sim, map maker and pictures - on the small map, on one
thread. The town will stall sooner than on Windows; how soon is the first thing to measure
(frame times in a town of 100, 500, 1,000 on the owner's machine in Edge and Firefox). If a town
of a few hundred cannot be shown at a steady pace, the demo stops at a title scene one can look
at and the page says "download it".

**Real threads in a browser are left out.** They need a nightly compiler, a loader macroquad
does not have, and page headers GitHub Pages cannot send. The rule stays: the game scales to the
limit of the machine - on the machine.

The page says what the demo is: *try it here; download the real thing*.

### As built (2026-11-28)

`tools/build.sh web` builds it; how each thing in the table above was dealt with is in
[architecture.md](architecture.md), *In a browser*. The website's `play/` has it, behind a page
that says what the demo is and a START button (nothing of the game is fetched before).

**It runs,** in Edge and in Firefox: the title menu over its town, a new game (the new game
page with NORMAL and LARGE greyed), the town hall placed and built, 41 settlers arrived and at
work. SAVE, LOAD and QUIT are greyed; there was no sound till 2026-11-29 (below).

**Measured** (Edge, headless, on the owner's ARM64 laptop, a 1920 x 1080 window, speed x1; a
town ready made, `?town=N`; the page's own stopwatch, to the millisecond):

| | |
|---|---|
| The game to fetch | 4.6 MB (1.5 MB gzipped), and a 67 kB loader |
| Before the title shows | the page stands still 2.0 s (the title's town is run in before it is shown) |
| A new world, the small map | the page stands still 3.4 s, the loading screen up |
| A town of 100 houses, 560 people | 59 to 60 frames a second in one run (a frame's work 13 ms: drawing 11, ticks 0.5); 32 to 42 in later runs of the same build (drawing 20 to 26 ms) - the laptop was on battery in the later ones, which may be all the difference: not found out |
| The same in Firefox | 35 to 43 frames a second (drawing 10 to 11 ms) |
| A town of 500 houses, 3,070 people | 21 to 27 frames a second (drawing 25 to 28 ms, ticks 5 to 18) |
| Zoomed out a step, before the frame was held to its size | 948 x 494 px drawn in 87 ms: 10 frames a second - hence `BROWSER_FRAME_PX` |
| Fields all at once, before they were cut up | the page stood still 0.5 to 0.7 s every refresh in the town of 500, and 1.3 s for the map-wide three in any town - none over 0.2 s since |

So: **a town of a few hundred is shown at a steady pace; one of thousands is not.** Drawing is
most of it - one thread drawing what natively every core draws. The demo is the first year or
two of a game; the page says so.

**Sound (2026-11-29).** The demo sounds as the game does: the page plays it with the
browser's Web Audio, from files beside the game that it fetches one after another once the
game runs (the owner: "sounds can be saved in individual files, that are continuesly
downloaded once the egame is started"). How: [architecture.md](architecture.md), *In a
browser*. A browser lets a page sound only after a click or a key in it; the website's page
starts the game on a click, so the title's tune is there from the start. It reaches the
website with the next release (the site's `tools/release.sh` copies `audio/` when the
release has it); the site's page says "no sound yet" till then.

**Saves** (since 2026-11-29, the owner: one slot, in IndexedDB): SAVE keeps one save in the
browser (architecture.md, *In a browser*). **Not done:** the world made in steps, so the loading bar moves
(it stands at "MAKING THE WORLD: A MOMENT" for the 3.4 s); a phone (the page warns); real
threads. The frame times on the owner's main PC and on a slow machine are not measured.

## Pictures and video, made by the game itself

### Pictures

Built 2026-11-28: `ashenfort --headless --scenario promo --out ../ashenfort-site/img` (`src/promo.rs`,
about two minutes; the list in [running.md](running.md), *Headless scenarios*). Nothing is drawn
for them that the game does not draw.

- **One real town.** A town of the villagers' own on a generated map (map 1 at 4,096 px), from
  the town hall alone: the same view on days 2, 5, 10 and 18 (`grow-1` to `grow-4`: 5 houses,
  27, 41, 51), its first days, a farm, the market, a night, autumn, the whole valley.
- **The defence, on a copy of it** (the town kept as a save in memory on its 19th day): a stone
  wall bowed across the east, gatehouses where the roads cross it, two crewed towers, three
  companies up on the walkway (`wall`, `wall-close`); then 150 of the dead and three giants on
  the open ground before it by day (`horde`; the fight at the gate, `gate`) and as many again
  at dusk, houses burning (`night-attack`, `fires`). The dead are put there by the scenario
  (in a game they rise at the map's edge); what they and the soldiers then do is the game's.
- **The town left alone, in snow** (`winter`, `winter-night`).
- **The title's town** at dusk, dry and in its storm (`title`, `title-storm`).
- **A map of each kind,** whole (`map-fjord`, `map-highlands`, `map-lakes`, `map-plains`).
- **The game as the player sees it,** the interface over the town (`play`, 1920 x 1080).
- **The card** shown where the site is linked (`card`, 1200 x 628): the town, darkened, the
  name and the title's line in the game's letters. The favicon is the wave timer's skull
  (`favicon.png`, a copy of `assets/ui/top/skull.png`).

**Small files, enlarged by the page.** All but `play`, `card` and the maps are written at 480
x 270 - the frame of a 1920 x 1080 screen at the default pixel size - for the page to enlarge
with hard edges (`image-rendering: pixelated`), by whole numbers: a third of a megabyte each
where 1920 x 1080 is half a megabyte and no sharper. `AF_FULL=1` writes each at 1920 x 1080 as
well (`full/`, not committed), to post where nothing enlarges them.

**When the game changes** the town grows otherwise, and a view chosen today may show less: run
it again and look the pictures over before committing them.

### The trailer

A `trailer` headless scenario: a scripted camera over the real sim, each frame put together as
the window does it and sent straight to `ffmpeg` (already on every machine, `running.md`) -
`trailer.mp4` (H.264, 1080p, 60 frames a second) and `trailer.webm`. The sim is deterministic,
so the same trailer comes out every time and is made again for each release.

About 40 seconds:

| Seconds | Shown | Words on screen (the game's letters) |
|---|---|---|
| 0-5 | The town at dusk, rain coming | ASHENFORT |
| 5-15 | From a town hall alone to a town, days in seconds, the view drawing back | The town builds itself |
| 15-22 | A wall drawn as a line, going up, a gate, soldiers on the walkway | You hold the wall |
| 22-34 | The dead out of the wood, the giant's club on the wall, a ballista, the fight by night | The dead are coming |
| 34-40 | The morning after, in snow | Free. Open source. (the address) |

**As built (2026-11-28):** `tools/trailer.sh` (the `trailer` scenario, `src/trailer.rs`, then
`ffmpeg`): 41.5 s - the title 5 s, the town growing 10 s (five looks, days 2 to 18), the wall
6.5 s, the dead 14.5 s (ranks, the gate, dusk, the fires), snow and the end card 5.5 s. It uses
the same town and the same defence as the pictures (`promo::town`, `fortify`, `man`, `raise`).
On the website: the trailer under the top, and the dusk attack as a silent loop behind the
top's words. Not done: the sounds of what is shown; loops for each section.

**The pitch, 2026-11-29 (the owner):** "Change the town builds itself, to more when the town
gets too big to handle let the villagers loose to build it self. it is not the promotion you
think it is, its like saying the game plays itself". Since then the site, the trailer and the
README say: build a town, wall it and hold the line; when the town gets too big to handle, let
the villagers loose to build it themselves. The trailer's second caption and the site's first
section are *Let the villagers loose*; "nobody is playing" is gone from the captions. The plans
above keep the words they were written with. (`CLAUDE.md`, *What the game is for*, is the
design and is unchanged.) The same day **the downloads went to a page of their own**
(`download.html` in the site's repository, `ashenfort.com/download`; the owner: "make download
its entire own new page"): the first page's DOWNLOAD buttons lead there, and an old link to
`#download` goes on to it.

**A bar on every page, 2026-11-29 (the owner:** "the sub pages need a way to get back, a top
menu bar would be nice. but the landing page should look like it does now, the menu bar can be
beneath the promotion video, or above the trailer header"): Ashenfort, Trailer, Play, Download,
Source. On the first page it stands under the top and stays at the window's top from there
down; it is the top of the download page and of the demo's page, whose BACK TO THE SITE buttons
it replaced. The same day PLAY IN YOUR BROWSER at the top went onto a line of its own, half as
large again, a play triangle before the words (the owner: "a key feature"); the triangle is
the site's own drawing, the game has none.

- **Music:** the game's own (`title`, then `battle`, then `winter_day`), faded by `ffmpeg`.
- **The sounds of what is shown** (blows, the horn, the wall falling): later. The sim already
  notes them (`Game::sounds`); mixing them without a sound device is a small mixer of its own.
- **Short loops** (6 to 10 s, silent) for the top of the page and beside each feature - the same
  scenario, other cameras. Far lighter than GIFs.

A played video - the owner at the game on Windows, recorded - is a different thing and can come
later; the automatic one needs nobody.

## The website

- **Plain HTML, CSS and a little script; no framework, nothing to build.** In a repository of
  its own, `ashenfort-site` (private, like this one, till the game is public), a folder beside
  the game's: `index.html`, `site.css`, `site.js`, `img/`. One page to begin with.
- **The game's own look:** its palette (`render/palette.rs`), its wooden panels and buttons as
  page frames (the same nine-slice pieces `art::nine` uses), hard pixel edges
  (`image-rendering: pixelated`), the headings set in the game's letters, the running text in
  a plain face one can read. Dark and gritty. As built: the panel, the buttons and the ground
  are cut from the `style` scenario's sheet (the site's `tools/ui.py`), and the letters are the
  game's font itself (`font_atlas.rs`, by the site's `tools/font.py`), drawn by the page's
  script; every picture is enlarged by whole numbers only.
- **Nothing from elsewhere:** no trackers, no cookies, no fonts or scripts fetched from other
  sites.

The page, top to bottom:

1. **Top:** the town at dusk as a silent loop, the name, one line (the title's: *The end of the
   world, and a town*), three buttons - PLAY IN YOUR BROWSER, DOWNLOAD, SOURCE ON GITHUB.
2. **The trailer.**
3. **What it is,** four panels, a loop or picture each: *The town builds itself* · *Walls by
   the mile* · *The dead come in waves* · *A world that lives* (seasons, night, weather;
   nothing teleports).
4. **Pictures,** opening large when clicked.
5. **Play:** on a page of its own (`play/`), fetched only when asked for, with what the
   demo lacks said plainly. On a phone: "needs a keyboard and a mouse".
6. **Download:** the newest release's files (Windows x64, Windows ARM64, Linux), and that
   Windows will warn about a program it does not know (the exe is not signed).
7. **Open source:** the licence in a sentence, the repository, how to build in three lines.
8. **How it was made** (the owner's choice: a section of its own): written with Claude Code,
   every prompt kept in `chat-history.txt`, the count in `token-usage.md`, both linked.
9. **Foot:** licence, GitHub, thanks (PixelLab, ElevenLabs, macroquad, kira).

For those who link it: a title, a description and the card picture (`og:image`).

**As built (2026-11-28),** top to bottom: the top (a night attack behind the name, the line
and four buttons - SEE IT, SOURCE ON GITHUB, and PLAY IN YOUR BROWSER and DOWNLOAD greyed,
"soon"); *The town builds itself* (the same view on days 2, 5, 10 and 18, turning by itself);
*Walls by the mile*; *The dead come in waves*; *A world that lives* (night, winter, the four
kinds of map); the game with its interface; *Free and open source* (how to build, in three
lines); *How it was made* (13 days, 2,377 commits, 79,000 lines of Rust, 10.8 billion tokens,
as of that day); the foot. Every picture opens large. No trailer, loops, demo or downloads
yet: phases 3 to 5. Looked at in Edge 1920, 1366 and 390 px wide (the site's
`tools/shots.sh`).

### Where it is served

**GitHub Pages**, free for a public repository, straight from the site's repository (it needs
no build): `https://erikthehox.github.io/ashenfort-site/`, or a name of its own.
The browser game, when there is one, is built here and copied into the site's `play/`.
Its limits (1 GB a site, 100 MB a file) are far off. A name of its own (about $12 a year) can be
pointed at it any day.

The repository is private today, and Pages on a private repository needs a paid plan. So the
site is built and looked at locally (`python3 -m http.server` in WSL, opened in Windows) and
**goes live the day the repository goes public**.

**As built (2026-11-28): not GitHub Pages but the owner's homelab,** which serves
swetrails.com: the owner bought `ashenfort.com` and pointed it there. An nginx image of the
site's repository is built by GitHub Actions on every push to its `main`, and ArgoCD deploys it
from a Helm chart in that repository into a namespace of its own (`ashenfort-site`), with a
Let's Encrypt certificate for the name and for `www`. Every merge to the site's `main` is live
within minutes. How it works, what it took (a `GITOPS_TOKEN` secret, the image's pull secret,
a read-only deploy key for ArgoCD) and how the first deploy went: `DEPLOY.md` in the site's
repository.

### Downloads

A workflow on a tag (`v0.1.0`): GitHub's machines build Windows and Linux, x64 and ARM64, and
the web build, and attach them to a release. Free for a public repository. Built 2026-11-28:
`.github/workflows/build.yml` ([running.md](running.md), *Release builds*); `tools/build.sh`
makes the same builds on a developer's machine.

**From the release to the site** (built 2026-11-28; [running.md](running.md), *Making a
release*). The page's buttons do not point at GitHub: the repository is private, and a
visitor would get a 404. Instead the tag's workflow writes the tag into the site's `RELEASE`
file (a pull request merged at once), and the site's deploy fetches that release's files into
its image - the four builds under `ashenfort.com/download/`, the web build as the demo. The
site's git holds only the name of the release, and going back is reverting one line. It works
the same once the repository is public. Not on every merge to `main`: there are many a day.

## Going open source

**Where it stands (2026-11-28).** The licence is in (`LICENSE`, MIT; `THIRD-PARTY.md`, the 155
crates it is built from). The whole history has been searched and holds no key. The terms have
been read: ElevenLabs allows its output in the game but not as files anyone can take, so **the
sound was made again** the same day with Stability AI's Stable Audio, whose terms let the files
be given away, each with its Content Credentials beside it (`ASSETS.md`; `audio-plan.md`,
*Sound that can be given away*).

**The history written anew (2026-11-28, the owner's word).** The ElevenLabs files were in the
history still, and GitHub keeps every pull request's commits where a push cannot take them
away. So:

- **What was taken out of every commit** (`git filter-repo`, on a fresh clone): the 110 old
  sound files (every version, 42 MB; found as every sound file in the history that the switch
  to Stable Audio and what came after did not bring), and `target-main/`, a build folder
  committed for a while (963 files, 425 MB, a built game with the old sound in it among them).
  The addresses on the commits (the owner's two) became his GitHub no-reply address.
- **What stayed:** all 2,449 commits in their order, their messages, names and dates, the
  1,139 merges; every file of today byte for byte (the same tree). Every commit has a new id.
  An old commit checked out builds the game as it was, silent.
- **Checked before pushing:** none of the 110 files left, nothing under `target-main/`, every
  sound left is Stable Audio's, the same count of commits and merges, today's tree and the
  v0.1.0 tag's tree the same, `git fsck` clean, `gitleaks` over the new history: nothing.
- **A new repository:** the old one renamed `ashenfort-archive`, private and read-only (it
  keeps the 647 pull requests' pages); a new `ErikTheHox/ashenfort` begun from the new
  history. **Pull requests are numbered from 1 again**: "PR #642" in `chat-history.txt` and in
  the merge messages up to 2026-11-28 is the archive's.
- **Done the same evening:** the owner's GitHub account keeps its address private (a merge
  made on github.com had put the real one on PR #1's merge commit, which was made again);
  `RELEASE_TOKEN` given to the new repository and set in it; the tag `v0.1.0` pushed, its five
  builds made and released again; the trailer made again with the new music and on the site
  with the page's line on what made the sound (`ashenfort-site` PR #9), whose deploy fetched
  the release from the new repository. Looked at on ashenfort.com: the page, the new trailer's
  file, the four downloads and the demo's files are served.
- **Public since 2026-11-28** (the owner: "make the repository public"). One more thing first:
  the merge commit GitHub had made with the real address was off `main`, but its pull request's
  page still led to it, and neither can be deleted. So the repository was begun afresh once
  more from the same clean history - the one in between is the private `ashenfort-tmp`, for
  the owner to delete - with the v0.1.0 release put in from the very files the site serves
  (the same SHA-256, no build run). Its two pull requests (#1, #2) are therefore not this
  repository's either: **here they are numbered from 1 from this one on.** Looked at from
  outside, not signed in: the repository's page, a raw file, the release and a download; the
  old commits' ids and the commit with the address are not found.
- **The names, later the same evening** (the owner: "we dont want to use my real email in any
  commits, and check other things that all is as it should"). The addresses were clean - on
  every commit, on the pull request's commits, in every file of every commit - but 377
  commits carried the owner's full name and 315 his old GitHub login (so did 312 merge
  messages and one line of `chat-history.txt`), from which his address is easily guessed. So
  the history was written anew once more (`git filter-repo` on a fresh clone: both names to
  `Erik`, the old login to `ErikTheHox`): all 2,458 commits, today's tree the same but for
  that one line, neither the surname nor the login left in any object. And the repository
  begun afresh a third time, for the same reason as before (a pull request's page keeps the
  old commits): the public one of those few hours is the private `ashenfort-tmp`, for the
  owner to delete; v0.1.0 put in again from the same files (the same SHA-256, no build run).
  Whoever cloned it in those hours has the names.
- **How the public repository is set** (the same evening): secret scanning with push
  protection, and Dependabot's alerts; a ruleset on `main` - pull requests only, no
  force-push, no deleting; Actions' token read-only, no workflow run by a pull request, so one
  from a fork runs nothing and sees no secret. Only the owner can push, merge and release;
  anyone may fork, open an issue or a pull request, which changes nothing till he merges it.
  The git address for every repository on the ARM64 laptop is the no-reply one.
- **Still the owner's:** clones on other machines made anew, never pushed from; on GitHub,
  Settings > Emails, *Block command line pushes that expose my email* ticked (no agent can
  read that setting); the two clones from before the last rewrite on the ARM64 laptop
  (`~/purge/ashenfort`, `~/purge/fresh`) deleted.
- **Looked over again, 2026-11-29:** every author and committer in every commit is the
  no-reply address (or GitHub's own, on its merges); neither the surname, the real address
  nor anything shaped like a key in any object, binary files too; GitHub holds `main`, the
  tag and this repository's own pull requests, nothing older. `RELEASE_TOKEN` is set and
  `ashenfort-tmp` is gone. Two things were left in the tree and went out of it (they stay in
  the history, and are not worth a fourth rewrite): the name of the owner's PC in `CLAUDE.md`
  and two addresses of his home network in one prompt of `chat-history.txt` - addresses no
  one outside that network can reach.

- **The search** (`gitleaks` 8.30.1 over every commit reachable from `main` and from all 636
  pull requests, 1,285 commits with changes; and a second pass for private keys, GitHub and AWS
  tokens, values given to `PIXELLAB_SECRET`, `ELEVENLABS_API_KEY` and anything named key, token,
  secret or password, and bearer headers): nothing. Nor any address of the owner's, IP address
  or Windows user folder in any file of any commit.
- **What does become public,** which is no key: the names on the commits (`Erik`, `Hox` and
  `Claude Bot` since the names were written anew; the addresses are the no-reply one); every
  prompt (`chat-history.txt`; one of them holds two addresses of the home network, of no use
  from outside it); the owner's user and machine name in `CLAUDE.md` (`erik@DESKTOP-...`);
  that the site is served from the homelab that serves swetrails.com (this file).
- **The art** (PixelLab) goes under MIT with the code: its terms give the user the copyright
  and leave him "free to use, modify, and distribute the outputs ... for any purpose, except
  for training other models".

As planned, before any of that:

Three things to settle before the switch - the owner's, each.

1. **The licence.** For "do whatever you want":
   - **MIT** - anything at all, selling included; the one condition is that the notice stays in
     copies. The one everybody knows; GitHub shows it.
   - **Public domain** (The Unlicense for code, CC0 for art and sound) - no condition at all,
     not even a name.
   - **MIT or Apache-2.0** - what most Rust projects carry; the same freedom, more text.
2. **The art and the sound are generated** (PixelLab, ElevenLabs). Their terms must allow the
   files themselves to be given away under the licence, in a public repository - to be read
   before the switch. If one does not, the code carries the licence and those files a note of
   their own.
3. **What becomes public with the repository:** all 2,295 commits and the two addresses that
   made them, every prompt (`chat-history.txt`), the token count, the notes for Claude. A look
   through today's files found no key; **the whole history has not been searched yet** (a
   scanner, `gitleaks`, before the switch). The other way is a new public repository starting
   at one commit - nothing old shows, but the history and the PR numbers stay behind.

Then: `LICENSE`; a list of what the game is built on and under what (`THIRD-PARTY.md`; all of it
permissive, and one part, `symphonia` under MPL-2.0, asks only that its own source stays
open, which it is); a README for strangers - a picture, what it is, the site, download, build.

## Phases

Each merged on its own.

| # | What | Done when |
|---|---|---|
| 1 | **Pictures:** the `promo` scenario (built 2026-11-28) | The set above, looked at |
| 2 | **The site:** `index.html` in its own repository, its look, the pictures in; download and play buttons waiting (built 2026-11-28) | Read in a browser on a wide screen and a phone |
| 3 | **The browser demo:** the window for `wasm32`, the site's `play/`; size, loading and frame times measured (built 2026-11-28) | A town grows in Edge and Firefox - or the numbers say it cannot, and the owner decides |
| 4 | **The trailer:** the `trailer` scenario, `tools/trailer.sh`, the loops; into the site (built 2026-11-28) | Watched from start to end |
| 5 | **Public:** the terms read, the history searched, `LICENSE`, `THIRD-PARTY.md`, the README (all done 2026-11-28; the sound is in the way: *Going open source*); the owner makes the repository public; the Pages and release workflows; `v0.1.0` (released 2026-11-28, with the repository still private: the downloads are on ashenfort.com, *Downloads*) | The site answers at its address and the downloads start |
| 6 | **Later:** sound and saves in the browser; a name of its own; an itch.io page (free, where players look; it takes the same browser build); a played video | - |

Telling people, once it is up: itch.io, the Rust game development newsletter and its forum,
the city-builder and base-building forums, a "Show HN" (a game written wholly by prompting, the
prompts in the repository, is the story there).

**Cost:** nothing - Pages, the build machines and releases are free for a public repository. A
name of its own, if wanted, about $12 a year.

## The owner's choices

2026-11-27, each the one recommended:

- **Licence:** MIT.
- **The history:** public as it is - every commit, the prompts, the count - after the whole
  history has been searched for keys.
- **The browser game:** a demo - the small map, one thread, no sound or saves at first; sound
  since 2026-11-29, one save (in the browser) since the same day.
- **How it was made:** told on the site, in a section of its own.
