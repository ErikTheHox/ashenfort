# Architecture

One cargo package: a library with everything, and a small binary. Only the binary uses
macroquad (`src/app.rs`; in a browser `src/main.rs` too), so the simulation and the renderer run the same
with or without a window. That is
what makes headless screenshots and tests possible.

miniquad (macroquad's window) is a patched copy in `vendor/miniquad` (`[patch.crates-io]` in
`Cargo.toml`): 0.4.11 stored the window's state for its message handler only on x86 and
x86_64, so on ARM64 Windows every mouse and key message was dropped (the menus could not be
clicked). The two lines now go by pointer width. Drop the copy once a release does the same.

The rules of the game are in [gameplay.md](gameplay.md); this file is about how the code does it.

## The window's screens

`app.rs` shows one of three screens (`Screen`): the title menu, the loading screen, or the game.
NEW GAME opens the new game page (`Page::NewGame`, on the title only; `menu::SetupPage`: three
rows of three planks, its `pick`s kept in `main_loop` from game to game; `SetupPage::setup`
turns them into a `sim::Setup` - `world::LAYOUTS`, `config::MAP_SIZES`, `config::WAVE_LATER` -
on the map number typed (`SetupPage::number`, digits from `Input::typed` by `type_number`, kept
in `main_loop` as the picks are), else a `fresh_seed()`, or the command line's seed when one was
asked for). The game menu shows the game's map as the page would make it again (`menu::map_line`:
`World::layout`, `size`, `map_seed`). START makes the
`Session` (`Session::start`: the world, then the `Game`) on a thread of its own and hands it
back over a channel; until it arrives the loading screen draws `world::PROGRESS`, a share of
the work done and the stage's name, which `World::generate_laid` and `Game::with_world` set as
they go (`world::progress`). Each stage's share is its share of the time on a 16384 px map;
the per-pixel ground loop, about 70% of it, moves the bar row by row. The menus are drawn by
`ui/menu.rs` (`Menu`: a paper panel of plank buttons; `draw_loading`; `draw_backdrop`) into the
UI layer, the same way as the game's panels. **A menu's button acts when the mouse button is
let go on it** (`menu::Clicks`, `Input::left_released`; the owner, 2026-11-29): the window
hands every menu page its input through `Clicks::take` with the page's number, which lets
through a letting-go and a held button only of a press begun while that page was showing - a
press on SETTINGS used to open the page and, still held, drag the volume slider that lay under
the mouse there. Only a scrollbar's thumb is taken hold of on the press. The game's own
panels still act on the press. Loading a save goes the same way: the thread
sends `save::read`'s result, and a refused save puts the title menu back with the reason under
its title.

`Esc` in the game (`Key::Cancel` in `Session::frame`) closes one thing at a time: the help, the
top bar's open card, a watched cart and the white lines (with the card the same click pinned), a picked
company, a pinned card, the war panel, the work order, the town screen, the build list, a wall draft, the
goods overlay, the tool. With nothing left it sets `Session::game_menu`, and
the window opens the game menu (`Screen::Playing`'s `menu`), pausing the game and drawing it
still and dimmed (`menu::dim`) under the menu. The load list, the settings and the key list are
`Page`s the title and the game menu share (`shared_page`).

## Sound (`sim/noise.rs`, `src/audio.rs`)

The sim notes what there is to hear as it happens: `Game::hear(noise, x, y)` or `hear_all`
(a raid's horn, thunder) push a `Heard` onto `Game::sounds` - a blow, a club, a bow loosed, an arrow or a
bolt striking, a ballista, a cannon or a mortar loosed, a shell bursting, a mage tower's lightning, a
crystal mine's blast, a sword on bone, the dead or a giant falling, a soldier
or villager falling, a wall section clubbed down, a building smashed or catching fire, a building
finished, an order given to companies (since 2026-12-04: a sword's take, `ORDER_DB` quieter, heard
everywhere, once however many companies). Not saved; with no window to empty it only the latest 512 are kept. The window
(`app.rs`) hands them to `Audio::hear` after each frame and clears them while a menu is open.

**What is heard, and what plays it** (since 2026-11-29). `src/audio.rs` (the binary's, beside
`app.rs`) decides what is heard - which sound, how loud, panned where, when - the same in
every build, and asks a **device** to play it: `mod device`, one of two files with the same
functions (`ready`, `volumes`, `secs`, `play`, `bed`, `bed_volume`, `tune`, `tune_stop`,
`tune_over`, `audition`, `audition_stop`). `audio_kira.rs` is the Windows and Linux builds':
`kira` over the system's sound, the files built into the program. `audio_web.rs` is the
browser's: the page's own Web Audio (*In a browser*, below). A sound is named to a device by
its place in `SFX` or `MUSIC` (`build.rs`), a loudness in dB, `None` for silence.

`audio.rs` plays them through the device - with `kira`: an `AudioManager` and
three tracks (effects, ambience, music), each as loud as its slider in the settings times the master's
(0 to 10, linear in the sound's level: 0 silence, 5 -6 dB; `slider_db`).
`heard_as` places a sound from the camera: off screen (10% margin) not at all; 4 dB down for each
zoom step out, up to 6 dB toward the screen's edge, panned 0.8 of the way to its side. At most 3
of one noise and 8 in all start in a frame. Each noise plays from `assets/audio/sfx/NAME.ogg` or
its takes `NAME_1.ogg`, `NAME_2.ogg` in turn, its loudness varied by up to 1 dB and its pitch by
4%. `build.rs` lists whatever Ogg files there are (`$OUT_DIR/sounds.rs`, `include_bytes!`), so
the game builds with any or none of them; a test checks each reads and each noise has a take.

**The debug tools** (`ui/tools.rs` and `sim/debug.rs`, F8, 2026-11-29; `Action::Sounds`, its
key "DEBUG TOOLS" in `settings.txt`, the old "SOUND LIST" still read): `Tools` is the window -
its tabs, COMMANDS' switches, ENEMIES' list and fields - owned by the window loop like the
sound list, which it holds as its AUDIO tab (`Tools::sounds`; the list leaves `strip` pixels at
its top for the tabs, and the two share where the window stands). `Tools::take(input, game)`
runs before `Session::frame` and gives back the input for the game: without the press that
landed on the window, and without the keys while a figure is typed. STATS, the tab it opens on
(2026-12-06, the owner: "add the zoom level and other imprtant debug stats to f8 button"), shows
figures only: what the window knows it hands over each frame before `Tools::draw`
(`Tools::figures`, a `Figures`: the zoom as screen pixels to a world pixel, the frame's and the
screen's pixels and DPI, milliseconds a frame on average and the last one's ticks and drawing,
the speed, the view's middle); the rest - the time, the people, the dead, the buildings and
sites, the map's size and seed, the threads - it reads from the game (`Tools::stats`). What the
tools do is the game's: `Game::debug` (`Debug`: `instant_build`, `instant_garrison`, `used`; kept in the save)
and, for the dead on their own, `Game::raids`.
- *Instant build* is in `Game::apply`, the one door every player command comes through: for
  `Place`, `PlaceLine`, `Along`, `CutGate`, `Rampart` and `Upgrade` it notes the sites before, runs
  the command as ever (`Game::act`), and `finish`es every site that is new (`build_at_once`) -
  so what the villagers found, which never comes through `apply`, is untouched. An arrow
  supply so finished is stocked (`stock_supply`: `put` to its room, the bolts `put_over`, both
  tallied as made, so the count holds).
- *Rebuild all* is `rebuild_all()`: fires out (`burning`, `quench` 0; the charred restamped whole),
  `rebuilds` drained through `place_with` with their ruins cleared (as `settle` marks them), the
  hurt given their whole `progress`, then every site - a non-store's build goods there set to 0,
  out of the count already - `finish`ed.
- *Instant garrison* is `fill_now(k)`, called at the end of `hire`, `rehire` and `set_crew`:
  soldiers made from nothing (`Soldier::fresh`, the next villager's id, an age from `grown`)
  in `Duty::Garrison`, enrolled; `call_out` brings them out of the door like any others.
- *A wave by hand* is `spawn_wave(mix, side)`: `raise_bodies`, which raises a `RaidMix` on the edge
  and arrays it (`Muster`), as the raids' own waves do - where the next raid would come, in the
  bodies `wave_bodies` gives; on a side, in one (`raise_wave`) at the spot `raid_from_by(way)`
  finds. `wave_as_due(n)` is `raid_mix` on
  wave n's own day without the last raid's size as a floor (`mix_over`).
- `Debug::used` is set by whatever of this does something; `app.rs` then leaves the town's
  fall out of `save::record`.

**The peaceful town** (`save::Slot::Peaceful`, `peaceful.fd`; `headless::peaceful` makes it):
a third slot the menus read and never write - `menu::Saves` is the three headers, `load_menu`
shows its row only when the file is there, `load_slots` says which slot each row loads, and
`newest` (CONTINUE) looks at the player's two alone.

**The sound list** (`ui/sounds.rs`, F8, 2026-11-23; `Action::Sounds`): a debug window owned by
the window loop, not the session, so it lasts from game to game. `Audio::play_on` notes every
sound it starts in `Audio::notes` (`Played`: the take's file name, effect or town, decibels
before the variation, seconds it lasts); each frame `app.rs` hands them to `SoundList::heard`,
sets `SoundList::playing` from `Audio::playing` (the beds above silence and the tune), plays
what the list asks for (`asks` -> `Audio::audition`: one file at a time on the effects track,
full, centred, unvaried; the same again stops it) and draws it over the UI layer.
`SoundList::take` runs before `Session::frame` (through `Tools::take`): a press on the list is the list's
(a button, or
the window taken hold of) and the game gets the input without it. `Audio::files` lists every
file for the ALL tab. Nothing of it is saved.

**The town's sounds** (2026-11-20, the research's five recommendations; `audio-plan.md`): no
bed of voices or steps. `BEDS` are the forest by day and night, the river, the rain, two
murmurs, `amb_crowd_small` (a few voices) and `amb_crowd` (many), and since 2026-11-23 the
worksite (`amb_worksite`, by `builders_on_screen`) and a fire (`amb_fire`, by
`burning_on_screen`), each at `BED_DB` by its place (birds -6, night -12, river and rain 0,
murmurs -14 and -16: under the music, lower than the old town beds; worksite -12, fire -4).
Builders on sites play no strokes of work. A workshop's hammer or saw plays the saw, at most
every `SAW_GAP`, and a smith's plays the anvil (`audio-plan.md`, the owner's listening pass). `crowd_on_screen` counts villagers out and in sight within `CROWD_REACH` of a market,
alehouse or town hall: the few-voiced bed rises to full at `CROWD_FEW`, the many-voiced one from
there to `CROWD_MANY` - more voices, not a louder one; zoomed out only faintly (1/view, at least
a fifth), at night half, in winter 0.6, in rain down to 0.4. Single sounds of what is seen doing
something: a cart rolling (the moving one with a cart nearest the middle, `horse_cart` for a horse
cart) every `CART_GAP` to twice that, and a door shut as one goes in (`State::Home` since the last
look, `Audio::indoors`) every `DOOR_GAP` to twice that - both zoomed in a little (view 2 at most),
gaps doubled at night, muffled by rain and winter; four takes each, pitch and loudness varied by
`play_on`. The crowd beds were low-passed at 2.2 kHz (twice) after generation, to sound far off.
Since 2026-11-24 two more beds: `amb_tavern` (-12 dB), an inn heard from outside from work's end
(`Clock::schedule().1`) till sunrise, as loud as `inn_crowd_on_screen` (villagers in sight within
`CROWD_REACH` of an alehouse, full at `CROWD_FEW`); and `amb_wind_winter` (-8 dB), as
much as snow lies (`Clock::snow`). Since 2026-11-24 too `amb_campfire` (-12 dB), a fire pit's
crackle, as many fire pits alight (`heat` in them) as are on screen, full at `CAMPFIRE_FULL` -
for now a stand-in, `amb_fire` with its roar filtered out (high-passed at 1 kHz twice, limited),
till 2026-11-28; since then a sound of its own (`tools/sounds.txt`). `Audio::life` takes a tune to
play whatever goes on (the title scene's `tavern`), else the town's own. A company's tramp (`march`, three takes) every `MARCH_GAP`
while `MARCH_FEW` soldiers are seen walking a path, view 2 at most. The animal heard every
`ANIMAL_GAP` is one of those kept on screen, in turn (`animal_at`): a farm's fenced cattle or
sheep, a sheep farm's flock, a pig farm's (`pig`), a horse farm's horses (`horse`).
The tunes when calm: `tavern` of an evening with `CROWD_FEW` by an inn in sight (view 2 at most),
else `winter_day` by day with snow at half or more, else `town_day` or `town_night`. The title
menu's scene is heard as a town is; the loading screen is quiet (`hush`).

**The music follows the war** (2026-11-19). Once a second `Audio::life` asks `Game::battle`
(`sim/dead.rs`; since 2026-12-05, the owner's): `Battle` while a blow has been struck between
the dead and the town in the last `BATTLE_LULL` (5 s of game time) - `Game::last_blow`, the
tick of the last, set where the dead are struck (`strike_dead`: blades, arrows and bolts, shells
and their fire, traps, the thunder) and where one of them strikes (its `wait` begun anew in the dead's step; not a
necromancer's raising), not saved - `Threat` while there are dead on the map, else `Calm`.
(Till then `Game::war(300.0)`: `Battle` while any of the dead stood within about 300 px of a
building or a soldier - a raid mustering before the town too. `Game::war` is still the town's
alarm, with its own reach.) The music rises at once and comes down only after
the war has been easier for `WAR_COOL` (20) seconds. It then plays the set `battle` (`battle`,
`battle_2`), `threat` (`threat`, `threat_2`) or the hour's `town_day` / `town_night`. A battle
tune comes in after a 1.5 s fade-out of what played, fades in over 0.5 s, and the next follows
with no quiet; the threat's leave 3 s between, the town's 8 s (`MUSIC_QUIET`). The battle over (`Game::battle` easier than `Battle` while `Audio::war` is still `Battle`, i.e.
cooling), `war_tunes` wants nothing: the battle's tune fades out over `BATTLE_FADE` (5 s; 8 till 2026-12-05) at
once and none starts after it; the threat's or the town's come once the 20 s are up (since
2026-11-25, the owner's; before, the battle's tunes played on through the 20 s, a new one
starting if one ended, then faded over 6 s). Back in battle meanwhile, its tune comes in at once.
With no sound device (the headless runs, Xvfb) the manager is not made and the game runs silent
(`audio_kira.rs`: every function of the device does nothing then).
The sounds and the music are made with Stability AI's Stable Audio (`tools/stability.py`, the
lists in `tools/sounds.txt` and `tools/music.txt`), each `.ogg` with its Content Credentials
beside it (`.c2pa`; the build takes only the `.ogg`): see [audio-plan.md](audio-plan.md), the
last section. Until 2026-11-28 they were ElevenLabs'.

## In a browser (`wasm32`, since 2026-11-28)

The same game built for `wasm32-unknown-unknown` runs in a browser page as the website's demo
(`tools/build.sh web`; [website-plan.md](website-plan.md), *The game in a browser*). A page
gives a program one thread, no clock of its own, no files and no window to close, so a few
things are done otherwise there - each behind `#[cfg(target_arch = "wasm32")]` or
`config::IN_BROWSER`, the other builds unchanged:

- **The time** (`clock.rs`): `std::time` stops a program in a browser. Everything asks `clock`
  (`unix`, the time of day; `seconds`, a stopwatch): the system's clock - in a browser the
  page's, which the window hands over as it opens (`clock::set`). **New code the window runs
  must not call `std::time::Instant::now` or `SystemTime::now`.**
- **Threads.** `rayon` falls back to the one thread by itself. What asked for threads of its
  own does not:
  - *A session being made* (`app::loading`): there it waits till the loading screen has been
    shown for two frames, and is then made on the frame's thread; the page stands still while it
    is (a new world on the small map: 3.4 s measured at 4096 px, the small map's size till 2026-12-01; 3072 since, not measured).
  - *The flow fields* (`sim::field_in_background`): natively a pool of their own threads. In a
    browser they wait in two lines - the hubs' fields and the map-wide ones - and each tick
    works through so many cells of each (`sim::work_fields`, `FIELD_CELLS_NEAR`,
    `FIELD_CELLS_FAR`). For this a field's work can be stopped and taken up again:
    `nav::FieldWork` (`build_field` is one go of it), the same field however it is cut up
    (`tests/field_speed.rs`). Worked out all at once they held the page still for half a second
    in a large town and 1.3 s for the three map-wide fields. A game that waits for its fields
    (`never_wait` off: the title's scene) works them all out when it asks.
  - *The autosave's writing* (`save::write_behind`) is never asked for: there is no autosave.
- **The save** (since 2026-11-29; none before - the owner: "one slot or one town in the web").
  One, the player's (`Slot::Save`), kept by the page in the browser's **IndexedDB** (not
  localStorage: a few MB of text, where a save is MB of bytes). `save.rs` has a `wasm32` way
  for `put`, `bytes_of` and `peek`, through functions the page adds to the loader
  (`af_save_len`, `af_save_read`, `af_save_put`; `web/ashenfort.js`). The page reads the save
  from IndexedDB **before it starts the game**, so the game has it at once with nothing to
  wait for; SAVE hands the bytes over and the page writes them while the game goes on (and
  says so if the browser refuses them). Its first save asks the browser to keep the site's
  storage (`navigator.storage.persist`). A browser that keeps nothing (some private windows)
  starts the game without a save after at most 3 s, and SAVE says COULD NOT SAVE. No autosave:
  packing it would hold up the one thread each midnight. The menus show the one slot (LOAD:
  "KEPT IN THIS BROWSER ONLY"). The loading code is now in the build (it was dropped while a
  browser could never read a save): 4.8 to 5.4 MB, 1.6 to 1.8 MB gzipped. Measured 2026-11-29
  in headless Chromium (software GL) on a ready-made town of 1,020 people (`?town=150`): SAVE
  113 ms from the click to the page, 3.9 MB; the page reloaded, CONTINUE loaded it.
- **Sound** (since 2026-11-29; silent before) is the page's own: Web Audio, in
  `web/ashenfort.js`, asked by `audio_web.rs` through functions the page adds to the loader
  (`af_sound_*`), as it hands over its arguments. `kira` is not built for `wasm32` at all
  (`Cargo.toml`): it has no streamed sound there, and `cpal` would bring in `wasm-bindgen`,
  which macroquad's loader does not speak. What is heard when is still `audio.rs`, as
  everywhere (*Sound*, above).
  - *The files are not in the program* (37 MB a page should not fetch before it shows
    anything; `build.rs` builds only their names in). They lie beside it - `audio/sfx/NAME.ogg`,
    `audio/music/NAME.ogg`, each with its `.c2pa` - and the page fetches them **one after
    another once the game runs** (the owner, 2026-11-29): the 74 effects from the start, four
    at a time (5.2 MB), a tune when it is to play (1.6 to 2.3 MB each, played as it arrives
    through an `<audio>` element, never unpacked whole). Their addresses carry the build's
    version (`?v=0.4.0`), so a browser may keep them.
  - *Till an effect has come it is not heard:* `Device::secs` says None, and `play_on` takes
    only takes that are there. Effects are unpacked as they arrive (124 s of sound, 47 MB
    unpacked at 48 kHz); the eleven beds only when first to be heard (20 s each, 7.7 MB).
  - *A browser lets a page sound only after a click or a key in it.* Till then - and while
    the page is hidden, when the game stands still - `Device::ready` says no: nothing is
    started, and the tune wanted begins when it can. (The website's page starts the game on
    a click, so there it sounds from the first frame.)
  - *Fades* are as `kira`'s: even in decibels, silence counted as -60 dB (`fade` in the
    script). Panning is the browser's `StereoPannerNode`; the three tracks are three gains.
  - *Checked* in Edge, headless, with the sound's level read off the page: the title's tune
    and beds, a town's tune, strokes and animals, the tune changed on a new game, the three
    sliders, the sound list's buttons, a page not clicked (silent, then sounding on the
    click), a page hidden. A frame's work in a town of 100 houses is the same with it and
    without (2 to 3 ms beside ticks and drawing). **Not heard by ear here** (a headless
    browser), and Firefox and Safari not tried. The sound is Ogg Vorbis: Chrome's, Edge's
    and Firefox's from of old; Safari's support for it is partial, and whether its Web Audio
    unpacks it is not known here. A browser that cannot stays silent, says so in its
    console, and is not made to fetch what it cannot use (no tune is asked for; the effects
    are left once the first has not unpacked).
  - The browser build: 4.8 MB (1.6 MB gzipped), and 37 MB of sound beside it.
- **The painted world's pictures** (since 2026-12-05) are not in the program either: `build.rs`
  writes `$OUT_DIR/painted.rs`, `PAINTED_FILES`, every `assets/painted/` PNG's name (and
  `buildings/NAME`) with its bytes on the desktop and none in a browser. `tools/build.sh web`
  copies them to `painted/` beside the page. At the start (since 2026-12-10; till then
  the first time the painted world was switched on) the window starts `painted::fetch` (a macroquad coroutine: `load_file`, one after another, the
  build's version on each) and keeps them (`FETCHED`); till all 132 (16 MB) have come,
  `painted::ready` says no, `Session::painted` stays off and the frame draws everything. One
  missing, and it never shows (an error in the page's console). Measured 2026-12-05 in headless
  Chromium from a local server: all fetched in 5 s, and none with the painted world off.
  Pictures are looked up by name (`painted::file`; `Picture::file`).
- **Files:** none. `store` is off (no settings, scores or autosave kept; the save is the page's,
  above); QUIT is greyed in the menus (`ui/menu.rs`), and the new game page offers the small map only.
- **Drawing** is most of a frame's work on one thread. The window takes the page's own pixels
  (`high_dpi` off), takes for its nearest step the first of `BROWSER_PIXELS` (4, 5, 6 screen
  pixels to a world pixel) at which the frame has no more than `BROWSER_FRAME_PX` pixels, and its
  frame gets no finer zoomed out till the drawing proves quick (`coarse` begins at that step).
- **The page** (`web/index.html`, `web/ashenfort.js`; miniquad's loader `gl.js`) starts the
  game and hands it its address as the command line (`browser.rs`: `play/?seed=7&map=fjord` is
  `--seed 7 --map fjord`; what cannot be read is left out). What goes wrong is written on the
  page, in a line with a CLOSE button (since 2026-11-29; the next thing to go wrong shows once
  it is closed): "the game has stopped" for an error that ends it (a Rust panic), "something
  went wrong" for a promise of the page's that nobody caught, which need not have stopped
  anything.
- **Fullscreen** is the page's to give (since 2026-11-29). `ashenfort.js` puts its own switch
  in the place of the loader's: it asks for nothing that is already so, and lets a refusal be
  (a browser lets a page take the screen only just after a click or a key). The loader's own
  asked to leave a fullscreen the page was not in - DEFAULTS in the settings did - and the
  browser's refusal showed as "the game has stopped". And the setting follows the page
  (`browser::fullscreen`, looked at each frame): left by the browser's own Esc, the box is
  unticked at once; asked for and not given, after a second.


The wheel: miniquad's page script hands every `wheel` event to the game as it comes, and a page
gets a notch, or a trackpad's flick with its momentum, as a stream of small events over many
frames; `app::read_input` takes a step a frame, which took the whole zoom ladder at one flick. In
a browser it goes by `ui::WheelBurst` instead (since 2026-11-30): a burst of events is one step,
another every `WHEEL_REPEAT` while it goes on, a pause of `WHEEL_QUIET` or a turn the other way a
new burst. Desktop wheels send an event a notch and keep a step a frame.
## Settings and key bindings (`settings.rs`)

`Settings`: fullscreen, the autosave (the painted world's switch too from 2026-12-05 till 2026-12-10, when the world was painted always: *The painted world* under *Renderer*), the four volumes (master, effects, ambience,
music), the minimap's side, and every rebindable action (`Action`: a game `Key`, or one the window
reads - fullscreen, the debug tools, the status signs, moving the view, the zoom, turning) with the
names of its two keys, main and second (`SLOTS`; "" for none; "H", "F4", "SPACE", "PERIOD",
"DELETE", "UP"). The window turns names into key codes (`app.rs` `KEY_NAMES`) and reads the
input by them - either key of an action (`keys_of`); a name may begin with a key held (`HELD`:
"CTRL+C", "SHIFT+HOME", "ALT+K"). Keys that cannot be bound are listed dim under the others
(`fixed_keys`; `KeyList::fixed` is their first row). `rebind(row, slot,
name)` swaps keys so none does two things; `clear` empties a slot (a right click in the key
list, `menu::KeyList`, `KeyHit::Slot`). The key list shows as many rows as the screen has room
for; when not all fit, `ui/scroll.rs` (`Bar`) draws a scrollbar at their right, its thumb as long
as the share in view, and says what the mouse is on (`Hit::Thumb`, so far below its top, or
`Hit::Page` above or below it); `app.rs` keeps the thumb held in `Page::Keys` and moves the list
by `Bar::dragged` (unmoved while the thumb has not moved) and `Bar::paged`. A pinned card taller
than the room under its top (`ui.rs` `card_bar`) shows a band of itself: drawn `first` pixels up
inside `Frame::clipped` (a clip box `Frame::each` and `paint_fine` keep to), the frame's ring
drawn again round the band, its X at the band's top and the bar in its right margin. Its parts
are hit where they are drawn, the mouse counted only inside the band and off the bar; the wheel
over it scrolls it instead of zooming (`Session::card_scroll`: whose card, how far, the thumb held). `settings.txt` holds `name = value` lines (`to_text`,
`from_text`): a key line is `X, DELETE`, NONE for an empty slot, and is read only from a file of
this build's key layout (`KEY_LAYOUT`); a line with one key sets the main and keeps the game's second, so
an emptied second is written out where
the game has one. What it does not say, or says wrongly, stays as the game comes. The build menu shows
the bound keys (`Session::keys`).

## Saves (`save.rs`)

One save and one autosave (`Slot`), each a file: `FDSAVE\0\2` and a short CBOR `Header`
("Y1 SUMMER 4, 42 PEOPLE", when written, the map maker's turn, the build) that the menus read
alone (`peek`), then the body deflated (fast level): the map kind's key, the camera, the changed
chunks, and the whole `Game` as CBOR (`ciborium`) - every struct a map of its fields by name,
every enum by its variant's name. Nearly every sim type derives serde's `Serialize` and
`Deserialize`; the arrays indexed by good (a building's goods, policy and flow, the town's
flows and their days, the store room, a workshop's goods switched off, a farm's yard) are kept by
each good's name (`save::by_good`, `days_by_good`, `good_bits`, `by_yard`). The large blocks of bytes - a flow field's
directions (`nav::Field::dir`) and a changed chunk's pixels (`save::Chunk`) - go through
`save::bytes` (`#[serde(with = ...)]`): a count and the bytes, as serde's own way writes a
`Vec<u8>`, but handed over whole and not a byte at a time.

- **The map** is up to 8192 x 8192 in four pixel layers (ground, cover, wear, canopy, 268 MB),
  and most of it never changes. `Game::new` notes each 64 px chunk's hash in each layer as made
  (`World::made`, after `find_nodes`); a save keeps the chunks whose hash differs
  (`chunk_bytes`). Loading makes the map again from `World::map_seed` and its kind, runs
  `find_nodes` as `Game::new` did, and lays the saved chunks back on (`put_chunk_bytes`). A
  building is drawn as it was when stamped, so a look changed since stays on those standing:
  the kinds whose look changed on 2026-12-06 (the yards, the carpenter, the woodwright, the
  barn, the forester) are drawn anew once laid back (`restamp`), but one a fire has charred,
  which keeps its ash. The world's small parts (ruts, relief, nodes, the chunk flags) are saved whole. Trees fall and
  saplings grow all over the map, so a long game's save holds more and more canopy chunks.
- **Left out and made again:** `Game::nav` (`Nav::new` over the loaded world: whole, so a little
  fresher than the running game's patched grid) and the flow fields being worked out on other
  threads (`refresh`, `far_refresh`: the next refresh starts when due). The flow fields already
  installed are saved.
- **Another build's save** (since 2026-11-24, the owner's: "sacrifices like non-fitting
  buildings and a lot of compromises for being able to load old files are warranted"; before,
  `build.rs` hashed the saved types and any change refused every save). The body is read whole
  into a CBOR `Value` and the game's types are made from it by `lenient::Lenient`, a
  deserializer that never refuses: a field the save has not got is zero (0, false, empty, None,
  an enum's first variant), a field the game no longer has is passed over, an unknown variant is
  the enum's first and noted (`lenient::Report`), an array of another length is cut or made up
  with zeros, a number is clamped into the field's type. A building whose kind is gone is noted
  as it is read and taken away once loaded (`Game::after_load`, `pull_down` not whole: its
  ground and the stock left as they are), and the player told in a notice. `after_load` also
  puts every trade in the work order once and sizes the searches by kind.
- **The map maker's turn** (`save::MAP_TURN`, 9 since 2026-12-03): a save keeps its map as a seed, so a change to
  what a seed makes (the mountains of 2026-11-23) raises it by hand. A save of an older turn
  loads on the map made anew from its seed: its changed chunks and tree edits are not laid back,
  the buildings that no longer fit (`Pose::can_place` on the bare map) are pulled down and the
  rest stamped on it again.
- **Keeping old saves loading:** a field whose meaning changes gets a new name (the old one is
  then passed over, the new one zero) - a field kept under its name with another meaning is
  read as the old. A new field whose zero would be wrong for a town under way is set right in
  `after_load`. Saves from before 2026-11-24 (bincode, `FDSAVE\0\1`) cannot be read: the
  menus show them as TOO OLD TO LOAD. `tests/save.rs` writes a save as another build would have
  (fields missing and extra, a kind and a good gone, the map maker changed) and loads it.
- **Reference saves** (`tests/saves/`, `tests/old_saves.rs`): a save written by the game as it
  stood on the date in its name (a village a day old on a 1,024 px map, about 330 KB), never
  changed or taken away, and a line beside it of its buildings and people. Every one must load
  with the build under test - at least 80% of its buildings standing, all its people - and run
  half a day. A change that fails it breaks old saves: read more leniently or mend in
  `after_load`. After a large change to what a save holds, add one:
  `AF_NAME=YYYY-MM-DD cargo test --release --test old_saves -- --ignored`.
- **Writing:** to `*.part` beside the save, then renamed over it, so a save cut short never
  spoils the one before. Encoding goes into memory first (writing into the deflater is slower),
  then through the deflater. In a town of 562 people (2026-11-24): taking it 5 ms (2 as
  bincode), packing 23 ms, loading 344 ms (298), 2.1 MB (2.07).
- **The autosave** (`app.rs`): written when the day number changes, at midnight; not in a
  selftest. Since 2026-11-24 only taking it holds up the frame (`save::take`: the chunks'
  hashes, the changed chunks and the game as CBOR - in a town of 500 on a 4,096 px map
  16 ms on the owner's machine, 45 the first time in a session: 26 of its 40 MB are the flow
  fields, written as blocks, and the buffer it is taken into is kept for the next,
  `save::SPARE`, fresh memory costing more than the writing); packing it and writing the file
  (`Taken::pack`, 150 ms) are done on a thread of its own (`save::write_behind`). A game quit in that moment keeps the autosave
  from the day before.

## World

A square pixel map (a new game's is 3072, 4096 or 8192 a side, `MAP_SIZES`; the command line's 16384
unless `--size` says otherwise) stored as four byte layers:

| Layer | Holds |
|---|---|
| `ground` | grass, dry grass, bare earth, rock, coal, iron, sand, gravel, water, deep water, old road (packed for good: since 2026-11-18 no longer laid by the map, whose old roads are worn paths - `lay_road` adds full wear; kept for tests and scenarios), mountain, sea, a stream's thin top (waded slowly), stone road |
| `cover` | crops (which crop and how far grown), stubble, fences, gardens, loose stones, bridges, porches, and building materials |
| `wear` | how trodden each pixel is, 0–255; under a building, its warmth instead |
| `canopy` | tree crowns: species and shade |

Nothing follows a tile grid. A building's footprint is a few rectangles and discs in its own
rotated coordinates (`Kind::parts`), rasterised into `cover`; a house placed on a field simply
overwrites the crop. Each roof pixel's material encodes one of five shades, chosen by how
squarely that face of the roof looks toward the world's one light, so shading stays consistent
whatever way a building is turned. On every building, now drawn at twice the scale,
a roof is textured by nudging that shade a step, in the building's
own coordinates so the pattern turns with it: thatch in streaks down the slope, wood shingles in
staggered rows, tiles in ribs, planks down the slope with the odd paler board, weathered patches on
the faces turned from the light, soot round a house's chimney. Stonework (the town hall's walls, ovens, forges,
shaft houses, fire pits) is laid in blocks with lines of mortar. Windows are a material of their own that glows at night, like doors.
A building's yard things (`Pose::yard`: benches, barrels, crates, hay bales, a washing line, an
alehouse's tables (`Pose::alehouse_yard`), sacks, firewood, an anvil and troughs, ore carts and pit props, logs round a fire
pit, a mine's horse gin and pen, a horse farm's pen - their fences are `C_FENCE`, walls to walkers) are stamped with it when it is finished and cleared with it. Cast shadows are added by the renderer. Seasons never rewrite the world: they only change
the palette the renderer uses.

The map is cut into 64×64 chunks carrying three flags: *worn* (wear decay only visits these),
*dirty* (navigation costs need recomputing) and *crop* (growth only visits these).

## Simulation

Fixed step, 20 ticks per second of game time; the speed setting runs more ticks per frame.
The simulation is single-threaded and deterministic: the same seed and the same player actions
give the same world (`Game::checksum`, tested). Player actions are applied between ticks, so
building works while paused.

A day is 7,200 ticks (6 minutes at ×1), a season 8 days, a year 32 days. Rates of work are
set per tick so that a day's work is the same whatever the day's length. Once a day, at midnight,
`Game::new_day` does the slow things: old age and cold, coming of age, births, fuel, forest
regrowth, game breeding.

## Roads

Each footstep adds wear to the two-by-two pixels under the foot and a little to the ring round
them; villagers walk 1.4 pixels a tick, so at twice the scale a road wears as fast per pixel as it
did before, only twice as wide. Wear decays
*proportionally*, so it settles at a level that reflects traffic: a faint trace for one walker,
packed dirt for a main street. Wear kills crops and, at high levels, tree canopy — so forest
trails become visible.

**People keep to the roads there are** (since 2026-11-20, the owner: roads straightened
themselves toward ruler lines over a long game). Off the roads - ground under `WEAR_DIRT` that is
not an old road - a step wears only 1/`OFF_ROAD_WEAR` (a quarter) as much (`World::add_wear`), so
a new road needs lasting traffic and a few cutting a corner leave nothing. Packed road
(`WEAR_PACKED` and up) decays one point a turn instead of a 32nd of its wear, two from
`WEAR_FAST_DECAY` (192) up (`decay_wear`): it stays while walked at all, and a road worn as far as
it goes stops being a road after some 10 days unwalked (a season and a quarter; 13-14 days before
2026-11-29) and is gone after some 18. Worn ground is five
times as cheap as grass (`COST_ROAD` 4 against `COST_GRASS` 20), and a cell's own wear counts in
full in its cost (`nav::cell_cost`: the blur no longer drowns a narrow road's wear in the grass
round it, which made a road barely cheaper than the corner beside it).

Worn ground is cheaper to walk, which is the feedback loop that turns traffic into roads. Four
measures keep it from degenerating into grid staircases or a star of separate lines:

- Wear is blurred over the cells four either way before it becomes a cost, so trails running
  close together merge into one - a cell's own wear counting in full beside it.
- Worn ground is at most five times as cheap as grass: people go round by road unless the way
  round is five times as long.
- A bridge costs as a road (`COST_BRIDGE`, since 2026-12-06; ten times ordinary ground before,
  so people crossed one only when they must).
- Grid paths are replaced by straight chords wherever the chord costs at most 5% more (string pulling),
  and each walker strays up to three pixels (`STRAY`, passed to `Nav::route`), so busy roads
  widen to some ten pixels instead of becoming a thin line. A hauler with a cart strays one
  (`CART_STRAY`, in `Game::route_hub`), so carts keep to the same ruts.

**Wheel ruts** are a separate, sparse layer (`World::ruts`): one 64×64 byte chunk, allocated the
first time a cart crosses it, so a town's roads cost a megabyte or two where a full layer would
cost 67 MB on the largest map. `Game::walk` stamps both wheel tracks (`HAND_CART_GAUGE`, `WAGON_GAUGE`
either side of
the way) with `World::rut`; `World::fill_ruts` fills them in each day and lets empty chunks go. The
two ruts of packed-for-good road (`G_ROAD`, no longer laid by the map) are not stored:
`render::rut_depth` finds the second pixel in from either edge of the road. Ruts feed nothing back: walking and sowing go by `wear`.

Walking speed also rises with wear (`ROAD_PACE`). What keeps the network from being a star
around the town hall is where people walk *between*: they eat at the nearest store, each
neighbourhood has its own fire pit, and in the evening they stroll from one gathering place to a
neighbouring one (`Game::neighbour`), as do the guards on their rounds (`Game::rounds`: towers when there are any; else stores, markets and fire pits by day, alehouses and fire pits by night).
Newcomers come in by the old roads' gates at the map's edges (`World::gate`, `World::roads`: one per side, but none on the sea's), or, failing that, from anywhere along the edge. The old roads' bridges are listed in `World::old_bridges` (bank to bank), for the `old_roads` test and the `map` scenario's close-ups.

## The land's height

`World::generate` works out the land's height first, on the 16-px relief grid
(`terrain::Grid`, read smoothly between squares' middles), and reads everything else from it:

1. `hilliness` (warped noise) and `land_height`: hills on broad swells, rising by the map kind's `tilt` over
   `TILT_SPAN` in from the map's edges, and the mountain ranges on top (`range_lift`, below).
2. `terrain::erode`, an erosion filter after runevision's *Fast and Gorgeous Erosion Filter*:
   per octave, stripes running down the slope, blended from a 4x4 neighbourhood of randomly
   placed points, brought back to full strength, weighted by how steep the land is; each octave
   half the size and following the slope the last one left.
3. `terrain::drain`: Priority-Flood (Barnes et al.) from the sea squares and the grid's edge,
   lowest first, with a tiny rise across filled hollows; each square drains into the one it was
   reached from, and rain is added up from the last reached to the first. The drainage runs on
   the height plus a rise round the start (`START_DRY`) and a little noise, so water runs round
   the start and wanders. `Drainage::level` is the brim of each hollow.
4. `lake_grid`: hollows as deep and as many squares across as the kind's `lake`, wholly
   clear of the start and the old roads' lines and below `LAKE_HIGH` (a breadth-first fill per
   hollow).
5. `terrain::rivers` and `river_courses`: squares with at least `TRICKLE_SHARE` of the kind's `river_flow` running through,
   kept only for chains whose last square (their join or mouth) carries `river_flow`; a chain from
   each source runs on while it is the larger stream at each join, so every square is in one
   chain and joins are on both. A chain whose source lies within `CREEP_WALK` squares below a
   mountain is lengthened up the way the most water comes down until a few squares onto it. Each
   chain is smoothed (`terrain::smooth`, Catmull-Rom through every third square and every join)
   and wiggled by the same noise for all, so joins still meet. Its half width runs from
   `STREAM_HW` (trickle to brook) up to `river_flow`, then from `RIVER_HW_LEAST` growing with
   the root of the flow. `World::lay_river` stamps it after the per-pixel pass, never over
   water already there - the sea, a lake, a river laid before (since 2026-11-24, the owner's:
   a river laid deep down its middle across a lake's shallows drew a deep channel through the
   lake; what a river lays is now worked out against the ground as it stood before it, then
   laid, so it never deepens water it crosses): from the mouth up it allows a trickle (`TRICKLE_HW`) `MOUNT_CREEP` px onto a mountain,
   as water, and nothing above; below the mountain or from the source, the first `FORD_LEN` px
   no wider than `FORD_HW` is `G_DITCH` (passable, slow), the rest water. Only river-wide points
   stamp the bank grid, so only the land along rivers is moister. The renderer draws water between mountain
   pixels as white water and leaves out the mountain's cliff line beside it.

Per pixel: peaks above `MOUNT_T` (with a ragged foot); then lakes (the lake grid plus ragged
noise), then ground from height, steepness (`ROCK_STEEP`), distance to a river's bank (a grid
stamped from the courses) and moisture. There is no marsh (taken out 2026-11-23, with polder,
dike and the drain mill; the ground types were renumbered, 15 now). `World::relief` is the height, which the
renderer shades (`world_pixel`) and `forest_chance` reads for the treeline; the mountains are drawn
from a height map of their own (`World::peaks`, `mountain_pixel`).

## Homes and bonuses

`sim/homes.rs` (contentment, `content.rs`, till 2026-12-03). `Game::tend_inns` runs once a day: each
lived-in home gets `Building::inn`, the nearest alehouse (`Kind::is_inn`) within `TAVERN_WALK_SECS`
of its door - timed by `Game::walk_secs` along the inn's flow field at each pixel's `pace_at`; an
inn's field reaches `INN_RADIUS` cells - with seats left (`Pose::seats`) for its drinkers, houses
taken in turn; NONE for none. Its drinkers are the third of its grown-ups whose turn it is
(`Npc::inn_turn`, by id and day; `Game::inn_goer` goes by `evening_day`, as an evening runs past
midnight). A garrison gets the nearest of any: where its soldiers go (`Duty::Ale`, `military.md`).
`Game::hit(points, more)` takes the whole of n x more and one point more with the chance of the
fraction left, `more` being `Game::fights_harder`: the soldier's ale and their training
(`Soldier::drill`).

A `Bonus` is how many times as fast, and what for. `Game::work_bonuses` (ale: `Npc::had_ale`; the
pantry's kinds; `ROOF_PACE`; hunger) multiply to `work_pace`; `pace_of` is that times the workplace's
`Building::tool_pace`, and at a forester's `FORESTER_PACE` (0.7 since 2026-11-25), and sets the pace
at the felling (`fell_ticks`: at `FORESTER_PACE` for everyone else with an axe too since 2026-11-27 -
site clearers, charcoal burners, free hands; not a farmer on the farm's land), bucking, digging and
farm work; `process` divides a workshop's batch by `work_pace`, and `fish`, `mow` and `forage` go by
it too. `Npc::walk_bonuses` (the coat in winter; `Npc::fire_day`, set in `decide` of an evening by a
fire pit) times the step in `walk_on`. `Game::explain` gives each one in effect as a line of the
villager's window. Pantries: `food_for` (the kind held least of) and `eat_at_home` (most of).

Tiers: a home's `style` (its roof: 0 thatch, 1 shingles, 2 tiles) is `tier - 1`, 0 when placed;
the town house's roof follows `style` too. Daily, `Game::plan_roofs` sets `roofing` (and adds to
`Game::roofs`) as many lived-in homes as the stores' stone and bricks go round over
`Game::still_wanted` (what sites and roofing homes have yet to be brought) and `ROOF_STONE_KEPT` /
`TILES_KEEP`; `homes::next_roof` is the price. A damaged one's is called off (`hurt`) till it is mended. `haul::supplies` asks for it; `claim_errand` sends one
free villager to a roofing house with it all in (as to a site, `ToBuild`); `build` hands over to
`roof`, which counts `roof_work` to `ROOF_WORK` and calls `Game::roofed`: the goods used, the tier
up, the house restamped, a cheer (`cheers`).
`plan_hauls` keeps a
roofing house's supply full rather than topping it up at half. `Game::tiles_wanted` (`still_wanted`,
recounted every 20 ticks) is what roofing houses and sites still lack; a `TileKiln` (recipe 2 `Clay` -> 2
`RoofTiles`, `TILE_TICKS`, a unit of coal in `extras`, hauled by `supplies`) works while there are
fewer than `tiles_wanted + TILES_KEEP`, than `MIN_STOCK` by the people or than `BRICKS_LEAST` (80, since
2026-12-01), whichever is most - `Game::stock_aim`. A `ClayPit` (recipe 0 -> `CLAY_BATCH` `Clay` in
`CLAY_BATCH` x
`CLAY_TICKS`, five at a time since 2026-11-26) digs while `clay < CLAY_KEEP`; `Pose::can_place` refuses one with no water within
`CLAY_WATER` of its footprint. `settle` founds a pit (first, since the kiln is locked
till one stands) and then kilns - `BRICK_KILNS` from the first day of summer, one before once
there is an iron mine or a home of tier 2 - ahead of the open-sites limit, with
`found_clay_pit`: shore pixels inside every planner's build area (`plan_reach`), one to each
`CLAY_SHORE_CELL` square, the `CLAY_SHORE_TRIES` nearest the hall tried, the pit's middle
`CLAY_INLAND` (30, then 36) px inland of one, turned to the water - its dug end reaches 27 px
behind its middle (24 px, as for the round pit before 2026-11-20, left it over the water nearly
everywhere; the fallback by the town hid that from 2026-11-26 till 2026-11-30); none fits, no pit (since 2026-11-30: no fallback by the town). While one
is being placed `Ui::draw_clay_ground` dots the whole view every `CLAY_DOTS` frame pixels (on the
map's grid): the distance to water for every frame pixel of the view and a margin, by a two-pass
chamfer (3 straight, 4 aslant) on one ground sample a pixel, then green where the ground can
build and water is within `CLAY_WATER` + 2.5 (the pit's middle to its nearest side), faint red
on other land. About 1.3 ms a frame at 480x270 (the ring of samples round each dot it
replaced took 5-7 ms). (Pottery (5b) was taken out on 2026-12-02,
the owner's; a save's pottery and potter are passed over and pulled down on loading.)

`Npc::guest` is set nowhere since 2026-12-03: those of an unhappy household who were leaving in a
save walk out by the hall (`decide_guest`).

## Clothing

`Npc::worn_out` is the day a villager's coat wears out (0: none); `Npc::dressed(day)` is true before
it, `Npc::coat` a warm one. `Cargo::Clothes` is shown as coats and `Cargo::Coats` as warm coats (since
2026-12-03; a save's goods are named as before). `add_settlers` and `spawn_immigrant` set it
`CLOTHES_DAYS` ahead; a child is born without. Every 20 ticks `Game::undressed` counts the villagers
whose coat wears out before `Clock::next_spring`, `Game::uncoated` those with no warm one by then. The
weaver (`Kind::Weaver`) has work while the stores hold fewer coats of both kinds than the first and
`CLOTHES_KEEP` more, or `MIN_STOCK` (`stock_aim(Clothes)`, `stocked_up`), or while there are warm ones
to weave (`warm_coats_wanted`: the uncoated less the warm coats in store, as many as there is leather
for); its `recipe_of` (`weave`) gives warm coats first - 2 yarn, and a unit of leather as an `extras`
brought by `supplies` - else plain ones (2 yarn in `WEAVE_TICKS`); what is on its shelf is finished
first, its kind in `making` (`output_of`). Villagers found one (`settle.rs`) at `WEAVER_YARN` yarn in
store with someone uncoated. `coat_errand` sends a villager in autumn or winter, of an evening, to the
nearest store with a coat (`Need::Clothes`), or - dressed, in a plain one, and more warm coats in store
than undressed - with a warm one (`Need::WarmCoat`), put on there. `COLD_PACE` and `COAT_PACE` slow
them in the cold (`walk_bonuses`, by `Clock::cold`); the nightly cold adds `COLD_UNDRESSED` with no coat and takes
`COAT_WARMTH` off in a warm one.

The sheep farm (`Kind::SheepFarm`) keeps its flock in `Building::flock` (`FLOCK_START` when
placed). Its shepherds clear the pen (`yard_clear`, `tree_in_gin`, `SHEEP_PEN_BOX`) and then walk
`SHEEP_SPOTS` (`shepherd`). A sheep, pig or horse farm's pen is a `PenBox` (since 2026-11-22; a
circle before) in the farm's own terms: across `u`, from its far end to its near side against the
buildings' backs along `v`, the far corners rounded `PEN_CORNER` (`PenBox::holds`, plain
arithmetic), the gate in the low-u side between `gate`, and the lane beside it (`PenBox::lane`,
`PEN_LANE` wide, up to `lane_to` before the door). `PenBox::fence` stamps it with the yard things;
`Pose::pen_box`, `pen_spot` (where the renderer puts the animals), `pen_gap` (how far a point is
from the farm, its pen and lane as one box), `pen_grass` and `tree_in_gin` read it. The pen and
the lane are kept ground (`Pose::owns`, `keeps_ground`) from the day the site is marked out. `Game::tend_flocks` (daily, at farms with a shepherd and the pen
clear) adds a lamb for every three head in spring up to `FLOCK_SIZE`; all year shears
`WOOL_PER_HEAD` off each sheep whose day it is (`wool_due`: `WOOL_SHEARS` times in `WOOL_ROUND` days)
into `stored` as room allows; on the first day of autumn culls to `FLOCK_KEEP`, meat and hides into
`yard[0]` and `yard[1]`. The haulers fetch them as any workplace's (`waiting`, `pickups`). The
spinner (`Kind::Spinner`, since 2026-11-29; a farm in winter until then) spins wool while the town
holds any, else hemp (`recipe_of`; `recipe` gives wool, for the card), one of
the `FETCHERS`, while `count(Yarn)` is under `stock_aim(Yarn)`: 2 for each coat
short of their aim, and `WEAVER_YARN` more, so a weaver can be founded (`stocked_up`).
Farms no longer choose sheep. Villagers found a sheep farm with `found_lodge`, scoring open
ground instead of forest.

The mushroom farm (`Kind::MushroomFarm`, 2026-12-02) is a plain workshop: `npc::recipe` gives
`MUSHROOM_WOOD` wood -> `MUSHROOM_FOOD` food over `MUSHROOM_TICKS`, worked out in `config.rs`
from `MUSHROOM_GROWERS`, `WORK_SHARE` and `MUSHROOM_BATCHES`, so the card's estimate is the batches
a day asked for. It is one of the `FETCHERS`, its output `Cargo::Food` (forage); `stocked_up`
holds it while the town is not `short_of(Aim::Food)` and not under the player's target of food,
for `work_wanted` and `process` alike, as a forager is held - nothing in it looks at the season.
Its yard (part 1, `floor_part`) is pixels only - the racks of logs and their caps in
`Pose::material` - and `MUSHROOM_PILES` draws the wood on hand (`Count::Input`) and the forage
made (`Count::Stored`). `settle` founds one in `Quarter::Food` with `found_in_town`.

## Forestry

Each morning `Game::plan_forestry` sets `Building::planting` on every forester's hut: true one
day in `FELL_DAYS + 1` (`(day + serial)` decides, so huts are staggered), or while the stores -
all of them, or those within `STORE_REACH` of the hut - are full of wood, or the town has all the wood
it aims for; never while the town
holds under half its wood aim, or the hut's `trail` (its last `TRAIL_LENGTH` spots felled, noted
by `chop`) is empty. On a planting day `start_work` sends the forester to `plant_spot`, the
trail spot nearest, and `chop` hands over to `plant`: after `PLANT_TICKS` it sets
`PLANT_CLUSTER` saplings within 7 px (`plant_sapling`: no canopy or cover, wear under
`WEAR_TRAMPLED`), takes the spot off the trail, and walks on to the next within `PLANT_HOP`, or
goes by the hut; with the trail empty `plant` clears `planting`, and the hut fells again (2026-11-28). `has_work` counts a planting day as work. `fell` sets no sapling; saplings die
in `grow_saplings` once their pixel's wear passes `WEAR_DIRT`, and one felled does not come up again.

A sapling is marked as growing in the tree map (`Tree::growing`) till it is `TREE_GROW_DAYS` old, and
`find_tree`, `tree_near` and `chop` pass it over (`World::growing_at`, 2026-12-04): it is felled only to
clear ground - a site, a farm's land, a camp.

A hut set to CLEAR CUT (`Building::clear_cut`, `Command::ClearCut`, the card's `Row::Choice`;
2026-11-30) never gets `planting` from `plan_forestry`, and the command clears it at once; `chop`
still notes the trail, so set back to CUT & PLANT the hut plants its last `TRAIL_LENGTH` spots.
The flag is saved; an older save reads it as false, CUT & PLANT.

## Clearance

A site keeps its trees and loose stones when it is marked (`Pose::clear_ground` only wears the way in,
and not under a tree: the wear would take its crown; a wall's `Piece::stamp` and `Pose::stamp` leave the
canopy and `C_STONES`). `Building::trees` says some are still there, worked out at placement by
`Game::to_clear`: the nearest tree on its ground, or with none, the nearest stone. Its ground is
`Building::ground`, one place for both since 2026-12-04: the footprint and SITE_MARGIN round it, a home's
wood box and garden, the things of its yard, a farm's hives, an alehouse's drinking yard, a pen with the
lane to its gate, a mine's horse gin, and `DOORWAY` px round its door (a wall's own
pixels). Builders choose such a site as any other (`b.trees || can_build`); `build` sends them to
`clear_site` (state `Chop`) while a tree or stone is there: each walks to the nearest crown - across its own
site's ground, which `building_at` lets it on - and after `fell_ticks` brings it down (`fell_to_ground`), then
cuts it up where it lies, as long again, the wood going to `Building::felled` (or into a site that
keeps stock: `site_wood`). With no tree left, `trees` goes false and
they build; so too when the straight way to the nearest crown is shut (not `open_px`, nor their own site by `building_at` - which gives the first building whose box holds the pixel, so ground an older building's box also covers is not theirs): the tree is given up (2026-11-24; till then `rethink`, and they came back for it every day). `settle::found_bridge` wants its far end on a cell with a walking cost, not only out of `far`'s reach. Of an evening the site waits. A stone takes as long as a tree (`fell_ticks`) and is mined by `mine_at`: into the
site's goods as far as the building wants it, the rest into `Building::stone_pile`, for the haulers. What is
left as a building is finished (it could not be got to, or the building was put up whole), upgraded or
joined to another is felled and mined then, its wood and stone kept (`clear_rest`; till 2026-12-04 the
crowns were only rubbed out). `after_load` marks an older save's sites and mines the stones at its
buildings. Builders clearing are not counted among `fellers`.

## Giants

`Skeleton::giant` (`sim/dead.rs`): one of the dead, so whatever finds and hurts the dead finds
and hurts it. `Game::giants_in(wave)` gives a raid's giants by hash of the map's seed and the
raid - from Y2 on, as many as the field is short of the year's number (`giants_wanted`). A giant
moves as a skeleton does, at its pace (`GIANT_SPEED`), and `blocked` adds wall pixels to
what stops it. Each tick `building_beside` probes eight ways at 3 px and at its reach for a
building it can break - a wall section or gatehouse with progress left, or what `tears` says: anything that
burns, the
town hall, a stone tower - and while there is one it stands and clubs it (`batter`): `progress` falls by
GIANT_BLOW of
`build_work` a blow, and by all of it where the building is no wall work, no soldiers' building (`stout`)
and not the town hall. Another building at none is bulldozed to a ruin (but the town hall, which
stands as it fell, and the town falls with it). A wall section or
gatehouse stays standing while it has any progress left, then falls all at once: `built` false,
`broken` true, stamped at its progress (all trench), pushed onto `sites`, the nav grid rebuilt
around it, and anyone up on its walkway set down. `finish` clears `broken`; builders count a
broken site as 32 times nearer (any other wall, gate or moat site eight times), and `safe_to_build` keeps
everyone off a site with the dead
within REPAIR_SAFE - a broken laid piece within BREACH_SAFE only, and `fear_of` gives those whose
`site` or `drop` it is BREACH_SAFE too (2026-11-26). `burns` leaves out `Kind::Gate`; a skeleton's
`building_beside` takes a finished gatehouse and `batter`s it. The trench (`M_TRENCH`, which `Piece::stamp` and a laid kind's
`Pose::stamp` lay where nothing stands yet) stands up for the living, as a site does, but the
dead walk through it (`walled`), and the nav grid marks a cell shut only by it as climbable for
them (`scan_cell`'s `climb`).

## Ballistas and bolts

`Kind::Ballista` is a garrison holding BALLISTA_CREW and one of `Game::towers`, but the guards
leave it alone (`npc.rs` `rounds` takes only towers). Soldiers work it, as they man a tower:
its own crew (`crew_post`: hired like a tower's, never called out; recruited with no kit or
quiver; they eat from its store, which keeps two days' meals, as a tower's does for its crew)
stand at their places beside the stock (`BALLISTA_PLACES`, `work_ballista`), and a
company posted within TOWER_NEAR of one with no crew sends its first two bowmen - or front-line
men, with no bowmen - there (`tower_post`); at it they neither shoot nor strike (`fight`
returns), turned to its aim (`ballista_aim`: the nearest giant within BALLISTA_RANGE, else the
nearest of the dead). `man_towers` counts the soldiers standing at it and
`loose_bolt` winds it a step for each of them a tick (`Building::winding`); wound, with a bolt in its store, it looses one - an `Arrow`
with `bolt` set, which `fly_arrows` lands for BOLT_HIT within BOLT_REACH. Its store keeps
BALLISTA_BOLTS of `Cargo::Bolts`, pulled by default; the arrowsmith makes them (`arm_wants`:
twice what the built ballistas hold) from a unit of wood brought and one of iron from the stores.
`render::ballistas_pass` draws the machine turned to `ballista_aim`; soldiers at it are drawn
winding (`Act::Crank`, no bow) while it has an aim.

## Walls as lines

**Drawing one out** (`ui::Draft`: its points, and its side once FLIP or F has said): the wall drawn so far is planned as one line (`plan_path`; kept from frame to frame, `Session::drawn_plan`, till its points or side change or the game has run a quarter of a second on - a ring round a town, 2 700 px, is 6 ms to plan on a 4-core VM), and each frame the wall as the next click would make it, fainter under it; with the cursor within half the line's width of one of its samples, or on a marker, no next length is planned and a click ends none (`on_drawn`; `Session::wall_offered` says whether one was offered, for the tests). A press on a diamond inserts its place as a point and takes hold of it; `Draft::right_click` (from `move_camera`'s click that did not drag) takes the point under the cursor away or puts one on the line's nearest sample. `Session::wall_hover` is the marker drawn thick; the squares' beat is `clock::seconds`. BUILD sends `Command::PlaceWall(kind, points, side)`, the side that was shown.

**Only stone since 2026-11-23** (the owner took the wooden wall out): `Kind::StoneWall` is the wall.
The dead climb a wall's timber - its stairs - at `WALL_CLIMB_PACE` (`climb_pace`). The stone stops
them as a building does (`walled`), but a skeleton or an armoured one whose way leads over it goes
over it where it stands (since 2026-11-29; the end of `step_skeleton`): `WALL_CLIMB_TICKS` (20 s) at
its foot, then on at its walking pace. A giant, a hound and the bloated never step on a wall (`blocked`).
The living on the other side of the town's works are not chased, but by a hound (`Tide::side`); where
no tide is made, a skeleton or an armoured one the hall's `wade_far` field does not reach is shut out
(`cut_off`) and chases only prey shut out too. A skeleton's blow on a wall's section going up or a
gatehouse is `batter` with `SKELETON_BLOW`; `breach` is the fall to a site. A gatehouse does not burn
(`burns`); `Game::after_load` stamps every standing one again, for those a fire shut for good in a
save from before 2026-11-24.
A gatehouse site stamps its passage `C_PORCH` till it rises (`Pose::stamp`). `Game::standing`
gives what of a line stands; `trim_line` (after `Command::Bulldoze`) forgets an empty line and
moves `wall_nodes`; `snap_end` and `ui::draw_wall_sides` (a 2 x 2 dot before each killing slit
toward the dead, every `wall::BATTLEMENT` px past `MERLON`; a bar at each way in) go by
`standing`.

(The traps, `src/sim/trap.rs`, since 2026-12-04: stakes are a line too, with the moat's
width. Their ground - `world::is_trap` - is a floor to the living and plain ground to the dead,
`nav::COST_TRAP`; a section's `progress` is what is left of it, and `breach` makes it a site again. A
powder mine is a building whose one good is a barrel of powder: gone off, it joins `Game::rebuilds`.)

`src/sim/wall.rs`. A wall or a moat is a line: a quadratic curve through its two ends and the
point it was bent by (`Curve::through`), sampled every half pixel by length (`samples`). Along
it a band `WALL_WIDTH` (16) or `MOAT_DEPTH` (15; 10 until 2026-11-30) across is laid pixel by pixel (`raster`), each
pixel keeping how far along (s) and across (d) it lies; `stone_material` gives the battlements on the
outer face, the walkway's flagstones and the inner face's masonry. `Game::plan_line` does all the work
once - snaps an end onto a
line of its kind within `WALL_SNAP`, else carries it into rock or water (`seal`, and a spur
toward the nearest within reach when it meets the face at a slant), finds road crossings
(`crossings`) and stands a gatehouse (`Kind::Gate`) on each, cuts the band into sections of
about `WALL_SECTION` and checks every rule - and returns a `Plan`; the ghost draws the plan's
pixels and `place_line` builds exactly them, all or nothing. Each section is a building of its
own (`Kind::StoneWall` or `Kind::Moat`) whose `Building::line` (`Piece`) holds its own pixels, sorted:
stamping, building up along s, unstamping, burning and `building_at` go by that list instead of
the pose's rectangle, which stays only for coarse things. `Game::lines` keeps each line (its
samples, ends, gatehouses and sections) for joins, a moat dug along it (`plan_along`, the
centre line offset outward, gaps before its gatehouses) and gatehouses cut in by hand
(`cut_gate`). In the cost grid a cell with any wall pixel is shut once wall and rock or water
together fill it (`nav::scan_cell`), so an end against a mountain leaves no gap; soldiers no
longer step over walls (`war.rs` `step_to`). A cell shut only by a wall's timber or a
trench, or by stone, is marked in its wear (`CLIMB_MARK`, `STONE_MARK`; unread otherwise):
`Nav::dead_costs` gives such cells `COST_CLIMB` (a moat's too) and `COST_STONE`, and the
dead go by their own map-wide field to the hall built over those costs (`Game::dead_far`,
refreshed with `far`), wading a moat at `MOAT_WADE_PACE` (`dead.rs` `climb_pace`); a gatehouse still stops
them, and they strike it. The rest is planned in
[walls-plan.md](walls-plan.md).

**One wall through many points (2026-12-07, `wall::path`).** A wall drawn through several
points is one `Line`: `path` makes its samples - straight between the points, each point
between the ends rounded by a quadratic bend from up to `WALL_ROUND` before it to as far after,
the point its control; or, at a corner (`turn`: sharper than `WALL_TURRET_COS`, or the rounding
tighter than `WALL_MIN_RADIUS`), run straight to the point and turned on the spot - samples that
stay at the point while their tangent swings round, by way of the direction halfway, half the
wall's width of `s` to each unit turned. So the band has no wedge missing on the outside of a
corner, and (s, d) on the walkway moves no further than `s` does: a soldier walks round it. Each
corner is a `Corner` (`Line::corners`, `Plan::corners`: place, `s`, and `swing`, half the
length the turn takes); `plan_samples` lays `turret_material` over every pixel within `TURRET_R`
of it, the turret's pixels joining the section at the corner's `s`, moves a gatehouse off a
corner (`Corner::reach`) and sets no stair there. `Game::plan_path` snaps the two ends as
`plan_line` does - and an end that sits on another wall (`Game::joined`: along its length,
at any angle, or run on from its end at a turn sharper than `WALL_TURRET_COS`; not carried
straight on) is a `Corner` too, `swing` 0, on the wall that ends there. Its turret is made
whole by `raise_turret` (`place_line` calls it for every corner): a pixel of the turret
that another wall's section holds stays that section's - a standing wall is never opened,
since `Piece::stamp` digs a trench for whatever is not yet up - and only its material in the
section's `px` (and the cover, where stone stands) becomes the turret's; stairs are left;
what the turret took in is kept in `Line::taken` with what it was. A pixel no section holds,
on open ground, goes to the nearest section of the wall the corner is on (`px` kept in
`(y, x)` order for `Piece::holds`). The plan lists the standing stones a turret will take
(`Plan::taken`), which the ghost draws with the rest. `lower_turrets` (from `pull_down`, a
wall section gone): a join's corner with none of its own wall's stones left by it goes, and
`taken` is laid back as it was. `raise_join_turrets` (`after_load`) gives a save's joined
ends their corners and turrets: where `End::Line` still names a wall standing at that end,
no turret stands within `TURRET_R` already, no gatehouse or tower is over it and the wall
under the end stands or is going up (a turret fills no breach); a second
load finds nothing to do. `fit_tower` sets a tower in hand whose place on the wall is
within `TURRET_R` of a corner (any wall's) exactly on it, facing down the middle of the
corner's inside (the two normals either side of the turn, added); at a join's corner, the
inside of the wall joined onto - or, the wall that ends there standing on that inside, down
the middle of the wider corner beside it. The door is `find_door`'s as ever, up to 16 px out: posted bowmen
walk from it straight in toward the tower's middle and, once on it, to their corners
(`war::to_place`: till 2026-12-07 only from within 7 px of the door, which a door far out in
a corner is not). `plan_line` (one length, the older command) makes no corners; a path closed on itself starts and ends halfway along its first length, so
its first point is turned as the others. One `outside` for the whole line: the side given
(`Command::PlaceWall`), or `path_side` - the facing of a line an end runs on from, a ring's
outward, else the side away from `centre()` for most of the samples. `raster` keeps its grid in
32 px tiles, only those the band touches: a wall round a town is long, not wide.
`plan_line` and `Command::PlaceLine` stay for the tests and scenarios.

**Stairs pulled down alone (2026-11-30).** Wall stairs are a building of their own
(`Kind::Rampart`); an older save's own stairs are pixels of its wall's sections (laid with
it till 2026-12-07); both are in `Line::stairs`.
`Game::stairs_at` finds the stair with a step at a point (`stair_pixels` at each `st`, its place
as a rampart's pose, `stair_pose`), and `Command::Bulldoze` asks it first:
`pull_down_stairs` salvages wall stairs, or takes an old wall's own steps out of their section's
`Piece` and unstamps them, drops `st` from `stairs` and rebuilds the nav round them. The
Clear tool's hover marks the stair, not the wall. The gatehouse's corner stones are four more
parts of `GATEHOUSE` (`GATE_CORNER`).

**Moats waded by the living (2026-11-30).** A cell shut by a moat alone - its water (`M_MOAT`)
and its banks' earth (`M_SITE`), no wall or trench in it, too little else to shut it - is open
in `scan_cell` at base `COST_MOAT` (66: grass is 20, and wading is 0.3 of the pace), its wear 0;
`blurred_cost` gives it no road's discount. So villagers' fields (`cost`), their carts, and
soldiers' (`wade`, the rough grid, a company's field) lead across it where the way round is
dearer. `dead_cost` tells the cell by that base (no other ground's base is 66: a const check)
and gives it `COST_CLIMB`, as before. On the pixels, `World::pace_at` gives a moat's water
`MOAT_WADE_PACE` (villagers, carts, `walk_secs`); `Game::wades` opens a moat's water and banks
(`World::moat_bank`, also the dead's `Lay::blocked`) to a soldier's `step_to`, and `in_water`
counts a moat, so soldiers and a company's anchor wade it at `MOAT_WADE_PACE`. Formation places
(`open_to_soldiers`) still keep out of it; a villager's idle steps (`open_px`) too.

**Streams waded (2026-11-26).** A cell shut by water alone, none of it deep, the sea or a
mountain, where the water is narrow (`nav::narrow`: the shortest run of water through the cell's
water pixel nearest its middle, along a row, a column or a diagonal - 1.4 px a step - no more
than `WADE_WIDEST`, with water two pixels on either way square to it - a stream's course, which
a line along a lake's curved shore through its outermost pixel is not: since 2026-11-26, before
which such a shore was a stream, and the dead waded into the lake there and stood in it) is
marked `WADE_MARK` in its wear. `Nav::wade` is `cost` with such a cell at
`COST_WADE`, kept by `reblock_cells`; the rough grid's blocks, `Nav::search` (only soldiers and
the dead search) and a company's field (`advance`) go by it, and `dead_costs` gives the cell
`COST_WADE` too. Villagers' fields still go by `cost`. On the pixels, `Game::wades` (shallow water
in a stream's cell or beside one, or in a cell left open - a stream too thin to shut it, a pixel
or two across rock, since 2026-12-07: the grid led the dead over one and the pixels stopped them
on its bank) opens water to a soldier's `step_to` and `open_line` and to
the dead's `barred`; `off_the_way` goes by `wade_at`. In water (`in_water`, not under a bridge)
soldiers (`pace_here`, a company's anchor) and the dead (`climb_pace`) go at `MOAT_WADE_PACE`.
Formation places (`near_side`, `open_ground`) and `standable` still go by `cost`: nobody is set
to stand in a stream. The hall's third map-wide field, `Game::wade_far` (over `Nav::wade`,
refreshed with `far` and `dead_far`), is what `cut_off` asks: a skeleton across a stream from
the town is not taken for shut out by a wall.

**Rivers waded by the dead (2026-11-29;** the owner: "we make the enemy be able to walk
rivers, but not lakes, they will just be slow like in the moats. walls needs to be build over
the rivers now"**).** A cell shut by water alone - shallow or deep, but no sea and no mountain
in it - where the water is no wider across than `RIVER_WIDEST` (48 px: the same `nav::narrow`,
with its width and deep water let in; the broadest river a map makes is 40) is marked
`RIVER_MARK` in its wear. It stays shut in `cost`: villagers do not cross it. In `wade` it
costs `COST_RIVER` since 2026-12-05 (the owner: "lets make rivers fordable for soldiers like the
enmy can" - "but lakes is not fordable, or passable"): soldiers' searches and fields lead
through it, and `Game::wades` takes its water for theirs as for the dead's - one rule for both,
`nav::wades`. `Nav::stream_at` still names a stream's cells alone. A villager's way round
(`way_round`, over the same grid) is turned down if it goes through a river's cell. `dead_cost` gives it `COST_RIVER` (68: as much dearer than open ground as it is
slower), so the dead's map-wide field and the tide lead through it - a raid no longer files
over a bridge, it comes through the river as broad as it is; `Nav::river_at` says which cells
they are and `dead_at` which cells are open to the dead on foot (`off_the_way`). On the pixels
`Game::wades` takes a river's water, shallow or deep, as it takes a stream's, and `climb_pace`
slows them to `MOAT_WADE_PACE` in it (in a river's own cell, or an open cell beside one: not
in a shut cell beside it, which at a river's mouth is the lake's) - but a giant, which strides through a river or a stream
at `GIANT_WADE_PACE` (0.78 of its pace: the owner, "giants can keep there speed threw rivers,
or just like 20-25% slower"; `Game::pace`). A lake is no river, nor is its rim: a river is a **channel** - `RIVER_COURSE` (12) px of
water on along its course either way from the middle of the run across it. (By the stream's
rule - two pixels on either way from the pixel itself - a run through a lake's rim, cutting
the shore's curve, passed for a river 48 px broad: the whole rim of every lake was waded, the
dead stood in it where no way led on, were taken for arrived (`reached`, by a cell with no
way) and went on into the town alone - a tenth of a raid of a thousand in the owner's town,
the raid trials.) A wall crosses water up to
`WALL_WATER_SPAN` (60 px), standing in it, and its cells there are stone to the dead as
anywhere (`scan_cell` counts what stands on a pixel before the water under it): every river
can be walled. What still goes by `wade`: the dead's own search for a way inside a town
(`Nav::search`, a hound's) and `wade_far`.

**A sulphur quarry on its pit** (2026-11-30). `Game::fit_pit` (the build ghost's, like `fit_tower`)
sets a sulphur quarry in hand onto the nearest sulphur pit within `PIT_SNAP`, its pose's middle on
the node, keeping its turn; `check_place` refuses one whose middle is off its pit's. Its footprint
(`building::SULPHUR_QUARRY`) is the pit as part 0, a disc of radius `SULPHUR_PIT` - drawn by
`Pose::pit` in the `M_PIT` materials, which throw no shadow (`world::is_pit`) - and the yard, hut
and tool shed round it; `Kind::gin` and `Kind::track` give its gin and track their places
(`SULPHUR_GIN`, `SULPHUR_TRACK`), and `SULPHUR_SPOTS` its miners' round.

**A stone quarry's pit** (2026-12-06). The stone quarry keeps the mines' footprint (`MINE`,
`MINE_UPGRADED`), its parts drawn its own way: part 0 the pit (`Pose::quarry`), part 2 the
derrick's ground (`Pose::derrick`), the boom over both (`Pose::boom`, `DERRICK_MAST`,
`DERRICK_TIP`, `DERRICK_LEGS`), all in the `M_QUARRY` materials but the mast and legs: no
outline, a floor (`world::floor`, by way of `world::is_quarry`), so walked and without a
shadow - and painted, unlike a floor (`render` `hollow`; `tests/painted_plans.rs` puts them in the
plan). Its yard's dressed stone is `M_CUT_STONE`. It has no track (`yards_pass`). Its workers
keep one spot each (`Kind::fixed_places`): `walk_spots` takes the spot of their rank
(`QUARRY_SPOTS`, eight for the upgraded quarry's crew) instead of going round, with no round to
fall back along when the walk there is blocked. It is not a `pit_quarry`: its gin, its node and
the save's mined-stone check stay the mines'.

**Towers on walls.** `Game::fit_tower` (the build ghost's) sets a tower near
a wall onto its centre line, facing in. `can_place` lets a tower stand on wall pixels, and
`place_with` cuts them away first (`wall_under`, `cut_wall` - shared with `cut_gate`, a stair
reaching under it going too) and records the tower in `Line::towers`; `walkway::on_wall` counts a
built tower of the line as walkway.

**Tower crews** (`war.rs`). A tower is a garrison (`is_garrison`) holding `TOWER_ARCHERS`
bowmen (`holds`); its company is never called out (`hire`), `step_companies` passes it by, and
orders to it are refused (`CREW_STAYS`). Its soldiers at home man it (`man_tower`): each at their place
(`TOWER_PLACES`, one per bowman: the platform's corners, then the bastions and boxes round it,
none on the door's side, where they would block the way up), in sight (`drilling`), shooting with `loose` at `BOW_RANGE * TOWER_REACH`.
**A tower shoots a stream, at many** (the owner, 2026-11-29; its crew and the guards and
villagers up on it alike): each place looses once in `SHOOT_TICKS` on a beat of its own
(`tower_turn`, `TOWER_BEAT`: ten up, an arrow every 5 ticks; fewer up, theirs still spread over
the 50), from where its bowman stands, and at one of the dead of its own - `tower_marks` takes
the ten nearest the tower within its reach (one pass over the dead for a tower's guards,
where each looked for the nearest before), `tower_mark` gives place `k` the `k`th of them, round
again when they are fewer than the bowmen. Before, a crew loosed all ten at once
(`Soldier::cool`, which a tower no longer asks) and everyone at the nearest. The bowmen of a
company posted by a tower with no crew, once up on it, shoot the same way (`fight`:
`tower_under` finds the tower they stand on, their place among the company's bowmen is their
place on it). With no crew
(`crewed`), `tower_post` sends the first bowmen of a company posted within `TOWER_NEAR` - of the nearest
such tower or machine, `posted_at` - in by
the door and up to those places. `manned_by_soldiers` keeps the town guards' rounds (`npc.rs`
`rounds`) off a tower soldiers man; `man_towers` gives the places a crew of its own leaves open to the
villagers hiding in it, then to guards.
**The first arrow at once** (the owner, 2026-11-30): `tower_turn` keeps on the tower
(`Building::aimed`) the last tick one of its bowmen had a mark and the tick the fight began - a
mark after more than `SHOOT_TICKS` with none; on that tick every bowman up on it looses, beat or
not, then each goes back to their beat. **A tower's training** (the owner, 2026-11-30):
`man_towers` calls `drill_tower` with each tower's own crew (its company's members) every tick:
crew fewer than last tick (`Building::crew_was`) cut `Building::drilled` by new / old, then it
gains a tick in every `TOWER_ARCHERS` for each of them (`tick % 10 < crew`), never past
`TOWER_TRAIN_TICKS` x crew / 10 - each of the crew a tenth, an empty tower none (the owner,
2026-12-01; till then a tick for every tower with anyone up on it, kept); `tower_drill` is
`TRAIN_MOST` x its share of a year, the `Arrow::more` of the guards' arrows from it, and in `loose` a soldier on a
tower (`tower_under`) gets `fights_harder` plus whatever the tower's is above their own `drill`.

**The walkway** (`src/sim/walkway.rs`). A wall is laid with no stairs (since 2026-12-07, the
owner's: `plan_samples` set them till then, `stair_spots`): `Line::stairs` keeps where each
stands along it, and every one is **wall stairs** (`Kind::Rampart`, ramparts from 2026-11-29
till then) the player sets. `Game::rampart_at(x, y, rise)` finds
the wall's section within the flight's depth of the point, the sample of its line nearest it, and
answers the line, how far along, the pose, the foot (the door) and the pixels (`flight_pixels`
less the wall's own, each with how far up the flight it is - the order they go up in) or
why not (by the flight's span: the wall's ends, its corners' `reach`, the other stairs, a
gatehouse or tower at its foot, middle or head, a bend that squeezes it, the steps, the foot,
the ground from the foot in to the wall, and the foot's cell of the walking grid, which must be
open); `add_rampart` (`Command::Rampart(x, y, back)`) places them with `place_with` as a building with a
`Piece` of its own, as a wall's section is, and writes the stair into `Line::stairs`,
`Line::flights` (stair, which way it rises: ±1) and `Line::ramparts` (building, stair).
**A stair's shape** is asked of the line, one way for both kinds: `Line::rise(st)` (±1 a
flight lying along the wall; 0 - no entry in `flights` - a timber stair of an older save,
straight out from the wall), `lane(st)` (how far across the steps are walked), `foot(st)` (s
and d of the foot on the ground: `STAIR_FOOT` out from the face, and for a flight
`FLIGHT_FOOT` before its lowest step - not against the face, where the wall and the first
step together shut the walking grid's cell and no soldier could step in), `head(st)` (where
it meets the walkway) and `stair_by(s)` (the stair whose steps or foot are at `s`). An old
stair is the case foot s = head s = `st`. `stair_open` asks for wall
cover on the steps (`M_STEP`, `is_wall` but not `is_stone_wall`: to the nav and the dead what
the timber stairs were, and left to the frame by the painted window), so the stair counts
once they are built. `Game::stairs_along(line, every)` sets built ones along a wall for the
scenes, scenarios and tests. `pull_down` takes the stair out
of the line with the building, and with a wall's section the wall stairs whose middle or head
that section held; `cut_wall` those whose stair it cut. The kind is not `laid` (it has a door,
the foot, that others keep clear, and a card of its own) and does not burn. A soldier up on a wall
is `Soldier::up = Some(Up { line, s, d })`: their x and y are always `Line::point(s, d)`
(`wall::at_s` interpolates the samples by length), and `Game::step_up` moves s or d by at most
their pace (half on a stair; along a bend the step is scaled so the outer side is no faster) -
from a flight's foot in to its lane, up the lane to its head (s moves, d stays), across the
face onto the walkway, along it, across to the place. `come_down` is the same way back, and
ends a tick after the step that reaches the foot, so no step across the ground follows it
in the same tick. One on a flight's steps has their way along the wall measured from the
flight's head (`war::to_place`): the foot lies before the wall the flight leads up, which
may be down there. Only standing wall is walked
(`walkable`: the centre pixel is a wall pixel, or inside a built gatehouse of the line);
`stretch` is the unbroken run round a point. A company moved onto a wall (`move_company`,
`wall_at`) gets `Company::wall = Some(WallPost)`: its post is the foot of the stair nearest the
clicked point on its stretch. `keep_to_wall` keeps the post and stair up to date each tick and
marches the company's anchor to the foot; there `to_place` sends each soldier to the foot, puts
them up (`up` set where they stand) and walks them to `wall_place` - files `WALL_FILE` apart,
front line on the outer half. A soldier up who is not wanted there (`wanted_up`) is brought down
by `come_down` before their duty is stepped; `fall_off` puts one on the ground when the wall
under them no longer stands - on the walkway, the wall at its middle where they are
(`walkable`, as for every step along it); on a stair, the pixel under them. (Till 2026-11-29
it was the pixel under them on the walkway too. At a tower's side a box of logs lies on the
walkway, drawn with an edge that is neither wall nor inside the tower: a soldier whose place
was on it or beyond it fell off at that step, walked back to the stair and went up again, for
ever - three bowmen of sixty in the owner's town.) The dead pick and strike a soldier up only while `climbing` (on a
wall pixel themselves); bowmen up shoot at `BOW_RANGE * WALL_REACH`.

## Camps

`src/sim/camp.rs`. `Game::war_camps` holds each company's camp (`Camp`: its company, centre, the
day pitched, its pieces, the watch's posts, whether it is being struck, the night its fires were
last lit, the day it was left). Every 100 ticks, from the evening, `plan_camps` plans one for
each company that may camp (`may_camp`: out, at its post, done mustering, none of the dead in
reach) and has none: `plan_camp` tries centres 40 to 90 px behind the line in five directions,
none across a wall from the post (`wall_between`: a wall or gate met on the straight line once
off any the post stands on), and with none of those the other eleven of `ROUND` (since
2026-12-01: a company left facing into a walled town after a fight there camped beyond the wall),
`lay_camp` lays the kitchen tent (`Kind::FieldCamp`) and wood pile beyond the fires, the fires in
a honeycomb (`hive`: its middle cell, then ring after ring round it, in axial cells; as few as
hold the tents with the hollows, `hive_gaps`), a ring of tents round each facing in at
`WAR_RING_R` (`HEX`, six fixed directions thirty degrees off the ways to the neighbours - no sin
or cos), a tent in each hollow amid three rings first, looking out between two, and the rest
shared evenly over the rings, and
checks each footprint (`can_place`, no old road, no overlap, none on kept ground - an animal
farm's pen is) and refuses one whose ring comes within an animal farm's ground (`Pose::pen_gap`:
a horse, sheep or pig farm, its pen and lane, built or a site); the fewest tree pixels round it,
then the nearest, wins. The pieces (`Pitch`) are not buildings till pitched. A company grown past its camp's tents
strikes it in the evening (`plan_camps`) and plans a bigger one. The wood pile keeps
`CARRY_MAX`: haulers do not bring less than a load to a store with less room. In `war.rs` `fight`
a soldier of a company with a camp first does camp work (`camp_work`: `camp_job` picks strike,
pitch or fetch firewood, a piece held by `taken` for two ticks at a time): walk to the piece,
fell the trees on its footprint (`fell`), then `place_built` it; then at night either stand at
their watch post (`night_place`) or walk to their tent's door and turn in (`Duty::Asleep`,
not drawn). `wakes` brings them out at dawn, on an alarm or when the camp comes down.
`advance` (the only thing that moves a company's anchor), `call_home` and standing down all go
through `strike_camp`: with tents or fires standing the camp is marked striking and the company
waits. So a tent that cannot be struck holds its company at its post for good: a soldier works
on a piece from its standing spot, or from as near as they get - no nearer for a step and
within 16 px of the piece, or, striking, with no way there found (`Soldier::lost`) - and once at work
stays at it (2026-11-24: the owner's bowmen were held for days by their last tent, a soldier
1.5 and 1.8 px from its spot by turns, moving at every tick and never beginning). `keep_camps` lights the fires from the wood pile at night (`set_heat`, so the embers
glow), and handles camps left behind (`leave_camp`: their stores' policies set to `Keep`, which
`haul.rs` never sends off for being nearly full; `keep_camps` turns them to `Empty` once
another company's camp has a kitchen tent or after `CAMP_ROT_DAYS`, and the emptying in
`plan_hauls` sends a camp store's goods to the nearest pulling camp store first - to the last
unit - taking the pieces down when empty or once it has rotted, `CAMP_ROT_DAYS`: what they still hold then is set down in the stores, `pull_down`; the soldiers' meal top-up in
`plan_hauls` brings a meal only where the store's flow for it is `Pull`, a pulling town store
draws on a camp's stores only once they empty, and neither an emptying store nor a nearly full
keeping one sends to a camp store that keeps - so a camp left behind and kept holds what it
held; till 2026-12-06 a barn drew the meals from an old kitchen tent and the top-up brought
them back, to and fro for good). A left
camp is remembered while `rot < 1`; `plan_camps` asks `camp_to_reuse` (no company, within
`CAMP_REACH` of the post, tents enough) before `plan_camp`, and `reuse_camp` gives it to the
company: unbuilt pieces' `done` cleared to be pitched again, the standing ones' policies back
to `Auto`, `rot` back to 0. What grows round a camp that stays - its fence,
watchtowers and clutter - is only drawn: `keep_camps` sets `Camp::fence`, `towers` and `clutter`
by the days since it was pitched, while its company has `CAMP_SMALL` soldiers or more (since
2026-12-06; a smaller company's camp grows nothing), and once it is left raises `rot` from 0 to 1 over
`CAMP_ROT_DAYS`; `render::life::war_camp_pass` draws them round `Camp::centre` at `ring` (a gap
toward `gap`), each piece gone once `rot` passes its own hash. Nothing of it is in the world's
layers, so it stops nobody. `Game::camping` turns it all off for tests of other things.

## Map layouts

`world::Layout` (`Valley`, `Passes`, `Open`; kept in `World::layout`, so in a save) says how the
mountains stand round the map; `World::generate_laid(size, seed, kind, layout)` makes it, and
`generate_as` is the same on open land. `Layout::ways` gives a walled map's ways in, the
eastmost first: each a `Way` - its side of the map, where along it, its half width, whether an
old road comes in by it and whether the dead do. The valley has two (the whole west side, a
road; a gap in the east range, the dead - who come by its side gorges too, below); the passes three or
four (a side open `WAY_WIDE` of its length either way of its middle, two or three passes `WAY_PASS`
either way, a road and the dead by each). What the ways change
in `generate_laid`:

- no sea (`sea` only on open land);
- `World::gates` are the road ways and `World::raid_ways` the dead's (both saved);
- the lines kept clear of ranges, lakes and fjords (`roads`) are every way's line to the start
  (`Layout::start`, `World::start`: the middle of the map, but in a valley `VALLEY_START` of
  the side in from the west - the camera opens there, the old roads meet there, the home hills
  lie round it);
- `land_height` adds `wall_lift` (taking the higher of it and `range_lift`): a band along each
  walled side (`Layout::walled`), `WALL_DEEP` of the side deep - swinging slowly along its
  length, `WALL_RAGGED` of spurs and bays on that - cut within a way's half width of its line
  to the start (the cut's sides wander by `WAY_RAGGED`), under the ranges' own crest noise.
  A valley is walled along the east only (`Layout::walled`), its way there `WAY_VALLEY` of
  the side either way of a spot along it; its north and south ranges are whatever is not its
  floor. `valley_floor(x)` gives the floor's middle and half breadth at `x`: straight and
  `VALLEY_HOME` broad from the road's gate to the start, then wandering (`VALLEY_WANDER`,
  settling toward the start and the east gap) and `VALLEY_WIDE` broad by a slow noise, with one
  neck (`VALLEY_NECK`) at a spot the seed picks. `wall_lift` lifts the land from the floor's
  edge - ragged by a noise `VALLEY_BAY` across, `VALLEY_RAGGED` deep, never nearer the middle
  than `VALLEY_CORE` - to full over `VALLEY_FOOT`, and along the north and south edges at
  least `VALLEY_RIM` deep. The line kept clear east of the start is the floor's middle in 24
  pieces, and `lay_old_roads` lays a road along it to the gap, bridges and all, so no river
  cuts the valley in two;
- a valley's side gorges (since 2026-11-30, [valley-ways-plan.md](valley-ways-plan.md)):
  `valley_gorges` lays one or two (`Gorge`, a line of points and a half breadth `GORGE_HALF`
  of the side, never under `GORGE_HALF_LEAST` px), north or south of the mouth where there is
  room. The opening lies `GORGE_SPUR` of rock beyond where the east range stands full (lift
  0.98, measured 40 px in from the edge) and at least `GORGE_EDGE` off the map's north and
  south edges. The line runs straight in through the east range, then on the straight way
  to a point 3% of the side into the floor `GORGE_EXIT` east of the start, wandering 4% of
  the side either way, kept a spur and its own breadth from the floor's edge (the first
  rock, 16 px at a time, from the floor's middle). `wall_lift` cuts every gorge out of the
  lift last (the rim too), the cut's sides wandering by 30% of its half breadth; the line
  joins the `roads`, so no lake lies in it and no general mountain across it. The gorges'
  openings follow the mouth in `World::raid_ways`, their breadths in `raid_sizes`, and
  `World::raid_gorge` marks them (taken from the map as made when a save loads). A stream
  often runs down a gorge and out by its opening: the dead wade it, the living need a
  bridge. The last gorge (since 2026-12-03) opens through the north or the south edge, by the
  seed, `GORGE_FAR` of the side in from the west, winding `GORGE_WIND`, and ends 3% of the side
  into the floor or in the side gorge it meets;
- the land's `tilt` rises away from the ways' mouths (`Way::away`) instead of from every edge,
  so the water runs out by them and none is caught behind the walls.

All of these figures are shares of the map's side. The river cache (`RIVERS`) is keyed by the
layout too. `Game::lead_way` gives the one of `raid_ways` a raid comes by first, when there are any
(the first while `wave < RAIDS_EAST`, the second until `RAIDS_SIDES`, then one by the raid's hash);
`wave_bodies` adds more ways to a large one, and each body rises somewhere across its way's opening
(`raid_from_in`). `sim::Setup { layout, size, seed, wave_later }` is what a
new game is made as (`Setup::plain(size, seed)` is open land, the first wave on its day; `wave_later`, the
days the dead come
later, since 2026-11-28, kept as `Game::wave_later`): `Game::start`, `Session::start`; `Game::new(size, seed)` is plain.

## Map kinds

`world::MapKind` holds the settings a kind of map changes; `MAP_KINDS` lists the four (Fjord coast,
Highlands, Lake land, River plains). `MapKind::of(seed)` picks one by a hash of the seed, and
`World::generate` makes that kind; `World::generate_as` makes a given kind (the tests, which run
over every kind). `--map KEY` in `main.rs` searches up from the seed for one of that kind
(`MapKind::named`), so a seed alone always says which map it is. The settings: `fjords` (the sea
and how many fjords, or none), `uplift` and `crest_band` (how much of the map rises to ranges,
and how broad their crests), `far_uplift` (more uplift across from the sea), `lake` (how deep
and wide a hollow must be to hold a lake), `tilt` (how much the land rises from
the edges; less, and more water stands in hollows), and `river_flow`, `river_widest`,
`river_wiggle` (where rivers begin, their widest, their meanders). `land_height`, `range_lift`,
`Coast::new`, `lake_grid`, `river_courses` and the per-pixel pass read them.

## Mountain ranges

`range_lift` (in `world.rs`) is how far the ranges lift the land at a point, 0..1, times
`RANGE_LIFT` in `land_height`:
- **uplift:** a slow noise (`UPLIFT_SCALE`), warped by two octaves of noise up to 700 px either way,
  through a smoothstep between the map kind's `uplift`, so ranges stand in patches;
- **ridge:** where a second warped noise (`RANGE_SCALE`) is within the kind's `crest_band` of its
  middle, a crest line along that noise's contour;
- **crests:** ridged noise 300 px across for peaks and spurs;
- **saddles:** a third noise (`RANGE_SADDLE_SCALE`) that lowers the crest to under half where it
  is below `RANGE_SADDLE`, cutting passes so no range closes into a ring;
- **a map of passes** takes `PASSES_UPLIFT` and `PASSES_BAND` in place of its kind's `uplift`
  and `crest_band`, so every kind has the same thick ranges inside its walls;
- **clear ground:** zero within `START_CLEAR` of the start (full from 1.5 times that; on a walled
  map no more than `START_CLEAR_MOST` of half the side, `PASSES_CLEAR` times that on a map of
  passes), and within `PASS_CLEAR` of each old road's straight line from its gate to the start -
  on a walled map every way in's - (full from `PASS_FADE`), so every road has its pass. The road's
  course choice (`lay_old_roads`) counts a mountain pixel as far worse than any water.

### The mountains' own height map

Since 2026-11-27 a range is drawn from a height map of its own, `World::peaks` (`src/peaks.rs`),
that the game never reads: the ground layer says where a mountain is, as before. It is made at
the end of `generate_laid` from the finished ground (`peaks::build`, a read-only world), is not
saved (`#[serde(skip)]`; a loaded save takes it from the map made again), and a blank world has
none (`Peaks::at` then gives level rock).

`peaks::build`, on `PEAK_CELL` (8 px) squares:
1. **rock:** a square is mountain where most of its pixels are `G_MOUNTAIN`;
2. **inward:** each square's distance from the foot (`sweep`, two passes over the grid; no foot
   at the map's edge);
3. **the land before the water:** rising from the foot over about three times `RISE`, in broad
   swells of warped noise, highest where the land's own height has its massifs;
4. **water:** `terrain::drain` over it, rain on the rock only, the foot its outlet; a square with
   `STREAM_LEAST` squares' rain is a stream, its bed cut down by up to `CUT` of the land's
   height where `FLOW_FULL` run together;
5. **slopes:** every square is as high as the lowest of stream bed (or foot) plus the way from
   it at `SLOPE` a pixel (`sweep` again): valleys with ridges between them, the deeper the more
   water;
6. **gullies:** `terrain::erode`, `GULLY_WAVE` apart;
   **tarns:** one stream square in 1 / `TARN_CHANCE` of those with `TARN_FLOW` squares' rain
   over `TARN_HIGH`: the squares `TARN_WIDE` round it cut level, their water kept as 1;
7. **the figures kept** (`lit`), four `u16` a square: the height (times `STRETCH`), the light on
   its face (60% from the north-west, 20% each from the north and the west, half way up the
   sky; `FLAT` on level ground), how steep, how much water (running water up to `STREAM`, a
   tarn 1). `Peaks::far` is the same from the
   means of 4 x 4 squares, for zoom 16 and beyond.

`render::mountain_pixel` reads the four figures smoothly between squares (`Peaks::at`). The
light comes in `PEAK_STEPS` steps, a little dithered (by the frame's pixels); at zoom 1 and 2
half of it is the rise of the rock over 6 px (sharp faces) and ledges are drawn along the
contours (`PEAK_LEDGES`); to zoom 4 the renderer's noise adds outcrops. Zones by height: scree
and heath under `PEAK_LOW` where it is not steep, pale rock over `PEAK_PALE`, snow over
`PEAK_SNOW` (all year, and lower while snow lies) on faces under `SNOW_STEEP`; the far faces
are tinted blue, the near ones warm; valleys darker by their water, ice in them over
`PEAK_ICE` (the glaciers), and where the water is over `peaks::TARN` a tarn, its shore ragged
(the ground's water colour, so ice in winter). The land's own slope shading (`world_pixel`) is
not laid on a mountain pixel - and since the same day it too is lit from the north-west (the
rise from 12 px north-west to 12 px south-east; it was the fall, a light in the south-east,
against its comment, the trees, the stones and the roofs). Cost: a frame of nothing but
mountain takes as long as before from zoom 4 out, about 0.8 ms more at zoom 1 and 2 (three more
heights a pixel, `Peaks::high`). Pictures: [mountains/](mountains/README.md).

**The fjord coast** (`world::Coast`, on open land whose half is at least `COAST_MIN`, of a map kind with
`fjords`) works in its own terms: how far in from the sea's map edge (`a`) and how far along it (`b`);
the seed picks the south or west edge. `Coast::shore` is the shore's distance in, per pixel along. Each
fjord is a line (`Coast::line`) of points `FJORD_STEP` apart from the edge inward at a slant, wandering
by two octaves of noise faded in from the mouth, cut short where it would come within `FJORD_CLEAR` of
the start or `FJORD_ROAD` (plus its width) of an old road's line; its half width narrows from
`FJORD_HALF` to nothing, so it ends in a point. A long one may get an arm. `Coast::near` is a relief
grid of each square's distance from the fjords' water (stamped from the points); `land_height` is below
0 where `Coast::depth` says sea, sinks the lowland toward the shore and tilts the land up from the sea,
and `range_lift` takes `Coast::flank` (a bump peaking `FJORD_FLANK` out) as a crest line, with the same
saddles. Per pixel, the open sea and its beach come from `Coast::strip`; after the pixel pass
`Coast::lay` stamps the fjords' water, discs along each line, sea in the middle and a shallow band at
the ragged edge. `World::gates` holds the three gates (`land_gates`) and `World::fjord_heads` the heads,
for the tests and the `map` scenario's close-ups.

`passable` (not water, not mountain) is what the cost grid, `open_px`, the dead's moves and placement go
by. `Game::raid_from_by` picks, of the spots round the whole edge (`RAID_EDGE` in from it, every
`RAID_EDGE` along), the open one nearest the raid's bearing that the dead's field reaches, else the open
one nearest it - never inside the map (2026-11-25; before, failing the edge, nearer the town, down to
15% of `RAID_DISTANCE`); `edge_place` spreads the raid along that edge, its depth in from it a third of
the spread's; `Game::raid_starts` gives those points, one for each way the raid comes by, for the UI's
route (`Session::draw_dead_route`), which so runs from the edge to the hall. In `step_skeleton` the dead
`far_off` - beyond `RAID_DISTANCE` of the hall and of every building (`Game::town_near`, squares of
`TOWN_SQUARE` within `RAID_DISTANCE` of one, from a two-sweep distance over the squares in
`keep_town_reach`, kept every 20 ticks while the dead are about; since 2026-11-25) and outside
`Game::view` (while `lod`: in a test or headless run nothing is seen) - take their ordinary step at
`DEAD_FAR_PACE` (3) times their pace (since 2026-11-30, the owner: "a gentler speed-up"; till then they
followed `dead_far` `DEAD_FAR_CELLS` (8) cells a tick, cell centre to cell centre - some ninety times
their pace, so a wave rising at a far edge seemed to come out of nowhere half way in). Far off they
neither keep rank nor spread (`spread`).

**The wide berth (2026-12-01, [horde-plan.md](horde-plan.md), section 13).** The margin above
is 12 px; a marching column is 336 px broad for a thousand and wider than a valley for three
thousand, so its flank still ground along the rock. Beside it `Nav` keeps two more bytes a
cell, worked out with the grid and again only where rock, a lake or a river changed (`reroom`:
a chamfer pass down and back up, then the most along rows and columns, `window_max`):
`room`, how many cells off the nearest rock or water nobody wades (`land_shut`), up to
`ROOM_MOST`; and `ridge`, the most room within `RIDGE` cells, measured from water the dead
wade as well - about how far the middle of the valley or pass a cell lies in is from its
sides. `nav::wide` costs the dead more by it: `WIDE_PEAK` beside rock, nothing `WIDE_CELLS`
(128 px) off, as the square of how near - but never more than the ridge, so the middle line
of a narrow pass costs what it did and the way they take through the land is as it was; only
where in a valley they walk is not. The map-wide field (`dead_costs`) has it whole; the tide
(`TideAsk::make`) fades it out by the town, from `WIDE_FADE_OUT` px of its works and doors to
`WIDE_FADE_IN`, so there they go for the stretch of wall they come to. On the march, beyond
`WIDE_FADE_OUT` of the works, `keeps_rank` keeps the flank off too: no push across to its
place nearer than its berth (`Game::berth`: `WIDE_KEEP` cells, at most `WIDE_BERTH` of the
ridge), and one inside it steps up the room at up to `WIDE_REPEL` px a tick, the nearer the
harder - the column narrows and runs deeper.

**Clear of rock and water (2026-11-29, [siege-plan.md](siege-plan.md), R1).** Every open cell
alike made each of the dead's ways a taut string round every corner of rock and shore, and
close to what is shut `smooth_way` and the straight charge give up, so a walker there traced
the contour cell by cell: they hugged mountains and rivers. Now `Nav` keeps a margin
(`Nav::clear`, a byte a cell, `nav::clearance`): what a cell costs the dead more for natural
hard ground close by - `CLEAR_ROCK` (120, 60, 30) one, two and three cells off a mountain's
rock, `CLEAR_BANK` (60) beside water, a shore's or a stream's. `scan_cell` marks a cell shut
by the land itself (`ROCK_MARK`, `SHORE_MARK`, as it marks walls and streams), since rock and
a house looked alike to the grid; the margin is worked out with the grid (`rebuild`), again
where a chunk's hard ground changed (`refresh`: a bridge laid) and round what is built
(`rebuild_rect`). **Dear, not shut:** a pass two cells wide is still a way, and one pushed
into the margin has a way out of it. Nothing for what is built - a wall is what they come
for - nothing on a bridge's deck (they would leave it to wade beside it), and a stream's own
cells pay for rock alone, so a crossing costs what it did but for its two banks. (A river the
dead wade - `RIVER_MARK`, the same day - is a stream to the margin: its banks dear, its own
cells for rock alone. `SHORE_MARK` is water nobody wades: a lake, the sea, a river too
broad.) No cost may
come to a wall's (`COST_CLIMB`, `COST_STONE`): the tide tells walls by those (a const
assertion). `dead_costs` and `dead_costs_in` both add it, so the far way and the tide keep
clear alike. Two things in `dead.rs` stop at the margin too: the push across a front
(`keeps_rank`) never takes a walker into a dearer cell - a column narrows in a tight place -
and the halt's room (`room_before`) is the line clear of the margin, unless the raid's way
meets it inside one (a pass narrower than its margins). Measured (`tests/raid_march.rs`, a
crag across the straight way): of twelve dead the middle one passed 5.4 px off the rock and
the nearest on it; now 20 px and 9.8. What it does not do: a column is 108 to 127 px broad,
and the margin moves its middle - in narrow ground its flanks still meet the rock. Cost, on
the 8,192 px valley (4 threads): the grid made 161 ms (152 before), `dead_costs` 1.5 ms (1.0).
The stuck look (`tests/dead_stuck.rs`, three days of a first raid) on seeds 1 to 8 of each
layout: none stood for good.

**Spread and trampling (2026-11-23).** `Nav::dead_costs` gives every open cell `COST_GRASS` (and since 2026-11-29 the margin above): the
dead keep to no road and go round no wood. On open ground the ordinary step goes along
`smooth_way`, the ways of the 5×5 cells about added up (else, near anything in the way, cell by
cell as before), so a crowd keeps its width. `step_dead` takes a `Crowd` - the dead by
`DEAD_SPREAD` (8 px since 2026-11-24, 12 before) square as the tick began - and after each one's step `spread` pushes it from those
within `DEAD_SPREAD` (twice that about a giant), weighed against where it stood at the tick's
start, by at most `DEAD_PUSH`: along its way a third, across it in full, one pressed only from
before or behind stepping out to its own side by its id; never onto what it may not step on (it
slides along that), never far off or in the air. `trample` lays a footstep of `DEAD_WEAR` on each
new pixel (a footstep a cell along a far-off hop), and for a giant `flatten`: every tree of the
map still upright whose crown comes within `GIANT_TRAMPLE` is felled to lie the way it went
(`World::fell_tree` with a fall), and canopy within `GIANT_TRAMPLE` of its feet is cleared.

**A raid arrayed** (since 2026-11-25; `dead::Muster`, kept in `Game::musters`): `raise_body`
gives all it raises but hounds and crows a slot (`Muster::fronted`, since 2026-11-29: bands of
25 side by side till then) - an offset across the way it goes and a rank: its place in **the
front it has before the town**, at most as broad as the town seen from where the raid rises
(`Game::breadth_from`: its buildings' middles across the straight line to the hall). Deep
before broad (since later on 2026-11-29, [horde-plan.md](horde-plan.md) section 11: till then
as many abreast as the breadth held, one every 16 px at the thinnest - 99 dead one rank
1,552 px long): the skeletons in ranks `RAID_RANK` apart, `RAID_FILE` apart in each,
`RAID_DEEP` ranks at the least, no fewer files than twice the square root of their number, a
gap of `RAID_GROUP_GAP` after every group of files, a last rank not full in its middle; then a
rank each of the giants, the bloated and the necromancers, spread evenly over the front's width.

*The march* (`dead::Fold`, made each tick from the slots). The raid marches as a **column** -
as many abreast as the square root of its number, no deeper than `RAID_COLUMN_DEEP` ranks -
which is the front folded: cut into that many slices side by side, each slice's files one
behind another in the column's file, so that opening every walker steps out sideways from
behind its neighbour and none crosses another's way. `Fold::place` gives a walker's place
(across, rank) for how far **open** it is, from 0, the column's, to 1, the front's; `Fold::open`
makes that of how far the walker itself has to go to where it halts (`Tide::far_from`, which
answers beyond the tide's window too): open at the halt, and from `fan` px before it - `RAID_FAN`
px for each px the outermost has to step aside, `RAID_FAN_MAX` at the most. The head of the
column is nearer and so opens before its tail: the drop. `keep_musters` hands each walker that
place for the tick (`Arrays::slots`), with the rank its place in the front has, by which it
halts (`mustered`: `RAID_MUSTER` out and its rank more, so the ranks halt one behind another;
a giant on the first rank's line).

*The ground* (`Game::room_before`, every `RAID_ROOM_TICKS` till the horn). From the front's
middle down the dead's way to the halt's line; then out along that line both ways, cell by
cell (a band of it 28 px across, the cells the dead can stand on outside the works), as far as
it goes unbroken and no further than half the broadest front there could be. The front is made
anew (`fronted`'s `room`) when that is a good deal other than it was made for - narrower and
deeper before a wall between a mountain and a lake - and `Muster::room` keeps how far **aside**
the raid has to move to stand clear: nothing with room for its half each way, else over by what
is short on the one side, added to every walker's place as it opens. (A front's places are
across from the middle of its own walkers, so a push that all of them share moves the raid
itself over, till its way meets the line where it fits.)

*It keeps to its slowest* (since 2026-11-29, the raid trials: `running.md`, `raidtrials`).
Where some of a raid are slower than the rest by a twentieth and more - its giants, till
2026-11-30 at half a skeleton's pace; none is slower since, and it stands idle - `Front::slow` is
the middle and mean rank of those, and `keeps_rank` holds
each walker by them, not by the middle of all: nobody gets further ahead of the giants than
its place is ahead of theirs. And on the march a giant's place is `RAID_VAN` (4) ranks behind
the column's head - skeletons before it, but not the column's depth behind, where `Fold`
would fold it; as the raid opens it drops back to its place in the front, behind the ranks.
Till then each held only to the middle of them all, which a few giants hardly moved: the
skeletons were at the halt 1,500 ticks before a giant that had 1,700 px to walk, waited out
`RAID_MUSTER_TICKS` and stormed without it, and it came on alone. Now the first halts with its
giants close behind and the horn blows a few hundred ticks later. A raid just risen has its
giants in its midst: while they are two ranks and more behind their place (`Front::hurry`)
they go as fast as its fastest (`Game::hurry`), where else the whole raid stood where it rose
till they had walked there. And any of it more than two ranks behind its place before the horn
goes `DEAD_CATCH_UP` (1.2) times its pace at the least (since 2026-12-02, the owner: "give the
slower skeleton a speed boost to catch up"): every kind walks at a skeleton's pace since
2026-11-30, so `Front::hurry` - the slowest at the fastest's pace - no longer came into it, and a
tail left at a ford or a bridge never closed up.

*The skeletons go in first* (since 2026-11-29, the owner: "high end units should not go
first ... make the base skeleton hit the meat grinder first"). In the front `fronted` puts
the skeletons in the first ranks and the armoured in those behind (they rise the other way
round), the giants, the bloated and the necromancers in their ranks behind those; each halts
by its own rank. (Till then the slowest set off first, so that all came
to the walls at once: a giant walked the 300 px ahead of everyone, into every bow and
ballista.) `tests/raid_march.rs`: of 300 skeletons, 60 armoured and four giants, 240 and more
of the skeletons are at the wall before any of the rest.

*After the horn it comes on at the pace of its slowest* (since later on 2026-11-29, the owner:
"the skeletons can keep the same speed as the giants stay with them while getting closer").
All of a body's skeletons set off at the one tick - the horn's, or for a wave in several bodies
as much later as brings them all to the works at once (*One horn*, below) - and the rest of it
`RAID_AFTER` ticks after them (since 2026-12-02: with every kind at a skeleton's pace since
2026-11-30 none was slower, the hold below never came into it, and a giant came to the works
with the first skeleton). `Game::hurry` - the factor on a walker's pace in
`step_skeleton` - is then, for one faster than the raid's slowest still on the way
(`Front::storm`: their own pace, and how far from the town's works they are in the mean, by
`Tide::near_at`), `least / own`: no faster than they. That holds while the walker is as far
ahead of the slowest as its place in the front is (`by - rank`, the slowest's mean rank less
its own) or further, measured by the tide - so round a bend of the wall as well - and for a
skeleton `RAID_AFTER` (100; 200 till 2026-12-02) ticks' walk at that pace more: the skeletons open that much
ground before the rest and keep it, and are at the works first by it. One behind its place
goes at its own pace and comes up. Not capped: one more than `RAID_APART` (200 px) ahead of
its place (the slowest held up far behind: nobody to stay with), one within two ranks of the
works, one wading or climbing (`climb_pace` < 1), one inside the works or on them
(`Tide::side`), and anyone with no tide. The march's own hurry (`Front::hurry`) is not asked
after the horn: a giant keeps its pace. (For a few hours that day each of the rest was given
a tick to set off instead, so as to come `RAID_AFTER` behind the skeletons at its own pace: a
giant, half as fast, went at once and came a thousand ticks after them.)
`tests/raid_march.rs`, `after_the_horn_the_raid_keeps_to_its_giants`.

*The step aside* toward a walker's place is not made while it wades or climbs, nor straight
back against its own way (more than some 140 degrees from it): a giant in a river, its way out
along the stream and the front's across it, went two steps on and was pushed three back, tick
after tick, and its raid, keeping to its slowest, stood behind it for good - 13,000 ticks in
a raid trial. (Aslant of its way the push is left whole: the field's ways are eight, and on a
column's flank the cells lead in at a slant; with those pushes cut too the column closed up
to a third of its breadth.)

*A moat's bank is no wall.* `walled` (what stands in the dead's way, to the pixel) takes
everything from `C_BUILDING` up but a wall's timber, a moat's water and a trench - and, since
2026-11-29, a moat's bank: a pixel of site's earth (`M_SITE`, which the bank is drawn in:
`wall.rs`) with the moat's water within two pixels of it (`moat_bank`). Till then the bank
stopped them: the cells were theirs to wade (`CLIMB_MARK`), the pixels at the water's edge
were not, and of 300 before a moated wall some 250 stood on the outer bank
(`tests/tide.rs`, `a_moat_is_waded_and_the_wall_beyond_it_stormed`).

*The horn does not wait for a giant nearly there:* it counts as up from `RAID_GIANT_NEAR`
(100 px) short of where it halts. (It sets off with the horn as the rest do, and falls behind
them from there; one bound for the far wing of a broad front, walking aslant, kept a thousand
at the halt their whole 1,500 ticks.)

*Halted, nobody is pushed inside the line.* The step aside toward a walker's place is across a
straight line, and the halt's line bends with the wall: before the horn `keeps_rank` refuses a
push that would take a walker nearer the town than where it halts (`RAID_MUSTER` and its rank
out) - along the line, or back out to it, only. And one that the press behind has pushed in
6 px and more steps back out, straight away from the town, at its pace: up the tide's own
measure of how far the town is (`Tide::near_at` in the cells either side of it), and never
into a cell nearer than its own. (Against `Tide::aim_at`, for some hours: but that is the way
to the work a cell's *way* leads to, and where that is not the nearest of the town the step
"back" led further in - 65 of a thousand before the owner's peaceful town, one after another
through the same spot.) (Of a thousand halted before a round town
seventy had been slid 40 px and more inside it, into bowshot: the raid trials.)

Each tick `keep_musters` (before the dead
step) forgets a raid with none left, works out each one's **front** - the middle of its walkers
in sight and not at the town yet, the way the dead's field leads there (`heading`: `smooth_way`,
else the cell's own way, else straight for the town - the cell's way since 2026-11-26) and their
mean rank, leaving out any **stuck** behind its rank: by `RAID_RANK` where it cannot march at all
(no way on from its cell; till 2026-11-29 also one shut out of `wade_far` by a wall - but it
climbs the wall now, and counted so every skeleton before a sealed wall fell out of its front, the
front's middle became that of the few left, and the lane push carried the whole raid 340 px
along the wall while it gathered), by `DEAD_STUCK_BEHIND` ranks once it stood
still last tick on the march (`DEAD_STILL`; not while gathering or storming, when those waiting
stand still) - since 2026-11-26, when two skeletons in a lake's corner held the rest of their raid
a whole day - and keeps its **muster**: the tick the first
of it came within `RAID_MUSTER` of the town (`mustered`: by the tide's `near_at`, to the cell,
of the nearest standing work or building's door; with no tide made, by `Game::muster_reach`,
squares of `TOWN_SQUARE` worked out with `town_reach` in `keep_town_reach` - of the works,
`Kind::work`, or of every building if the town has none), and the horn
once `RAID_MUSTER_SHARE` of it and all its giants are there, `RAID_MUSTER_TICKS` after the first
halted, or `RAID_MUSTER_LOSS` of it lost since. At the horn every skeleton's tick to set off
is the horn's, the rest's `RAID_AFTER` later (each had its own till 2026-11-29: *After the horn it
comes on at the pace of its slowest*, above). In `step_skeleton`, an arrayed walker on the march in
sight and not yet at the town takes a step of at most `RAID_LANE_PUSH` (5/7 of `SKELETON_SPEED`,
since 2026-12-02: a fixed 0.25 left the column on the march one file broad at a pace of 0.5) across toward its place
(`keeps_rank`) - only while its own way (`heading` at itself) is within sixty degrees of the
front's: since 2026-11-26, when a giant whose way led round a stream, the raid beyond it, was
pushed back as far as it walked and stood for good - and stands this tick if it is ahead of its rank by `RAID_RANK` (only
till the first of the raid has halted: then each closes up to where it halts itself), in the muster
before the horn, or after it before its tick. Once its tick has come it keeps no rank and is
pushed to no lane (`keeps_rank` is false at once): it goes down the tide by itself. A raid whose front's middle falls where none of it
can go (`barred` for a skeleton, or a cell `dead_far` does not reach) - split round a lake or a
mountain - has no front that tick (`keep_musters`): each walker goes its own way till the middle
is on open ground again (since 2026-11-26: kept to a front out on a lake, both halves were held
at its ends and pushed to its shores, a raid standing a day and more; `tests/pathing.rs`). A raid's prey (the living within sight) it goes
for as before. Hounds and crows have no slot; crows fly free. A raid's hounds are listed on its
`Muster::hounds` (since 2026-12-01; `raise_body`, `array_raid`): `keep_musters` puts each with
its raid's middle - the mean of its walkers standing - in `Arrays::packs`, and `step_skeleton`
leashes such a hound's prey to HOUND_LEASH of that middle and, with none, sends it about it
(`hunt_about`: a spot HOUND_RING out, by its id and the hour); its raid gone (the muster is
dropped with its last walker) or HOUND_LOST away, it runs free as before. A save from before has
no musters, and its dead march as they did.

**A wave in several bodies (2026-11-29, [siege-plan.md](siege-plan.md), R2).** `Game::wave_bodies(wave,
strength)` is a wave's plan: a `dead::Body` for each way it comes by - where it rises
(`raid_from_by`), its share, whether its way is a small one - the largest first. One way till
`RAID_WAYS_FROM` (200, 600, 2,000 for two, three, four), as `raid_bearing` ever gave it. On a
walled map the ways are `World::raid_ways`, taken round from the one the bearing rule picks,
each sized by its mouth's breadth (`World::raid_sizes`, `Way::half` twice, kept by the
generator and laid back from the map made anew on a load - empty in an old save's world till
then, all alike); on open land more sides are drawn by the wave's dice (`hash01` pairs
rejected to the unit disc: no angles), each `RAID_WAYS_APART` from those taken. A share is
size times `RAID_SHARE_MOST` times a roll, made parts of one; bodies under `RAID_BODY_LEAST`
walkers fold into the largest. All of it stateless but for the rests: a small way
(`RAID_SMALL_WAY` of the sizes together) used by a raid is written into `Game::path_rests`
(spot, the first raid that may use it again: `RAID_WAY_RESTS` raids on, by the dice) and
passed over till then - not during the first `RAIDS_SIDES` raids. On a walled map (since
2026-12-01, the owner's "mouth and gorges equal") `Game::lead_way` picks the way that leads:
the first (a valley's mouth) for the first `RAIDS_EAST` raids, the second (a valley's first
gorge) till `RAIDS_SIDES`, then any by the wave's dice, each as likely; the leading way's share is rolled from the widest way's size, so it takes the
main body whatever its breadth. Each body rises at `raid_from_in`: an open edge spot the dead's
field reaches anywhere in the way's opening (`in_way`: within half its `raid_sizes` breadth of
its middle, and `RAID_EDGE`), by the wave's dice for that way - else, with none, `raid_from_by`
as before. A rest is matched to a way by its opening (`in_way`), not by the spot. A valley's
side gorges (`World::raid_gorge`, `Body::gorge`; 2026-11-30) came after its mouth and were cut
to a fifth of a wave (`RAID_GORGE_SHARE_MOST`) till 2026-12-01. **A raid's own stretch**
(since 2026-12-01, walled maps only): `Muster::aim` (`dead::Aim`, not saved) is made by
`Game::make_aim` when the raid's open ground is looked at (`keep_musters`) and again with each
new tide (`Tide::mark`), keeping its spot while the band still holds it or a cell within four of
it - and the aim it had when none can be made (2026-12-02: the town grown out past its spot, the
raid already on the line, it was dropped and the raid stormed with none). The band is the cells
outside the works (`Tide::side`) from 12 px inside the halt's line to `RAID_AIM_BAND` beyond it,
standable and with a way down the tide; it is walked out (8 neighbours, a count a cell) from
where the raid's way meets the line, a line cell within `RAID_AIM_REACH` is picked by the dice
(one off `nav::clearance`'s margin while there are such), and the band counted again from it
over a window `RAID_AIM_REACH + RAID_AIM_BAND` round it. `Game::aim_step`, before `keeps_rank`:
one on the band further than the front's half breadth (`RAID_AIM_NEAR` at the least) from the
spot steps across the tide's slope on the side the counts fall (keeping its distance out),
else down the counts. Come to it, `keeps_rank` keeps it to a front anchored at the spot, facing
straight in there (`Game::inward`: down the slope of `Tide::near_at`; the dead's own way there
till 2026-12-02 - by rock the wide berth led it off along the line, and all come up from that
side stood as ahead of the front, 80 px short of the line). Come to it but not yet where it
halts (`mustered`), one whose own way leads off more than 60° from straight in still steps in,
by `aim_step` (2026-12-02: in the owner's save, by a spur of rock, the way led away from the
spot; each went its way out of the spot's reach and was brought back, a step each tick, and
the raid stood for good, never halting). Only those come to it count as gathered. The open
ground is looked at from the spot (`room_before`). `raise_dead` asks for the plan, notes the rests and hands it to `raise_bodies`: the horn
once, `waves_risen` up by one, `raid_from` (the largest body's spot) and `raid_spots` (all of
them) set, the mix dealt out by `RaidMix::split` (largest remainder: to the head), each body
raised by `raise_body` as a `Muster` carrying the wave's number and its `part`. `raise_wave`
is a wave of one body (a hand-spawned wave from a named side; from where the next would rise,
`debug::spawn_wave` asks for the plan as a raid does). `next_bodies` is the next raid's plan by
the town as it is (`next_wave_spots`, `next_raid` - "SEVERAL SIDES" - and `raid_starts`, the
routes the war map draws, read it). **One horn:** `keep_musters` no longer decides body by
body. It notes for each whether it is gathered or shot, then decides by wave (`Muster::wave`;
nought, a save from before, is a wave of its own): every body gathered, or one shot, or
`RAID_MUSTER_TICKS` after the last came to its halt, or `RAID_WAVE_TICKS` after the first
(with one body: exactly what it was). All its bodies get the same `storm` tick; each body
then sets off as one (*After the horn it comes on at the pace of its slowest*, above), the
body with the longest walk - its nearest walker's, at the pace of its slowest kind - at the
horn and the others as much later, so the bodies come to the works together (till later that
day the slowest gathered walker of the whole wave set every walker's own start). Measured
(`tests/raid_ways.rs`): 300 by two ways before a town walled 640 px a side - the horn 4,957
ticks after they rose, the first of each body at the wall 824 and 844 ticks after it (874 and
889 while each walker had its own start).

**Ragged ranks (2026-11-29, [siege-plan.md](siege-plan.md), F).** A raid's places were a
ruler's: files 8 px apart, ranks 7. `dead::ragged(id, tick)` puts each walker a little off its
place - up to `RAID_RAGGED` (3 px) across and along, by a hash of its id - and sways it
`RAID_SWAY` (2 px) across and back every `RAID_SWAY_TICKS`, each in its own time (a folded
sawtooth: no sines). `keep_musters` adds it to the place it hands each walker and to where
it halts; the push across the front (`keeps_rank`) does the rest. Measured
(`tests/raid_march.rs`): of 300 at the horn the first rank is 1.84 px uneven in the mean
(0.61), the raid as broad as before (472 px). **Not built of what the plan had under F:** each
group its own lag and pace at the horn - the same day's ruling for main was the other way,
"the skeletons can keep the same speed as the giants stay with them", and the raid now comes
on as one; and a push along the wall's face - the push apart (`spread`) slides those pressed
at a wall along it already, and a wave takes 88% and more of a sealed wall's face
(horde-plan.md, section 11), so there was nothing to add that could be told from it.

**Health, tearing down, the hall (2026-11-29, [siege-plan.md](siege-plan.md), B).** A
building's health is `Building::progress` out of its kind's `build_work()` - what a giant's
blows already took off; no new field. `step_skeleton`: a skeleton or an armoured one with a
finished building beside it (`building_beside`, which now answers for what the dead tear at -
`tears`: built, something of it left, burnable or the town hall - alight or not) takes it as
its own if there is room (`tearing_room`: fewer than `TEAR_CROWD` on it, `TEAR_CROWD_HALL` on
the hall, by `Game::swarm`, counted from `Skeleton::lured` as each tick begins), stands, and
every `STRIKE_TICKS` sets it alight and batters it (`SKELETON_BLOW`; `TEAR_TOUGH` of that on
a garrison). Never one of the towers, a ballista among them (`skeleton_proof`, since 2026-11-30):
those only a giant harms. A wall's section going up
and a gatehouse it batters in passing, as before. A giant's blow is whole (1.0) on what is
neither laid, stout nor the hall. `to_lured` is the pull: every ten ticks one with no
building looks for the nearest within `DEAD_LURE` it can tear at with room (`lure`, over the
buildings' squares, `keep_built`) and steps straight for it while it stands, is no more than
twice `DEAD_LURE` off and the step is not barred - called where a walker is free to go (after
`keeps_rank`, at `pace` times `hurry`: the raid comes on as one) and in the town (`reached`).
`batter` on the town hall: what the blows may take grows by the tick from the first of them
(`Game::hall_siege`: the last blow's tick and what is left to take; a rate of the whole in
`HALL_FALL_TICKS`, in `HALL_HELD_TICKS` while a soldier is within `HALL_GUARD`; begun anew
after `HALL_FALL_TICKS` without a blow), so it stands that long from the first blow however
many are at it; at nought `Game::over` and `hall_fell` are set and the hall stands as it
fell (`pull_down` refuses it, and nothing tears at what has nothing left). The page
(`ui::menu::Board::hall`) says THE TOWN HALL FELL. A building smashed is pushed to `rebuilds`
as one burnt out is. `mend` (by the game hour, from `tick`): a built building with health
missing, not on fire and with none of the dead within `FEAR_RADIUS`, gains a
`MEND_DAYS * 24`th of its whole. `BURN_TICKS` is 4,200 (7,200). The card (`ui/card.rs`): a
`Row::Bar` HEALTH in hundredths on the pinned card; and `status::trouble` gives a damaged
building the `Sign::Damaged` with what is left (after fire and a breach) - the sign over it in
the world, the town hall's too, which has no card since the same day. The raid trials
(`headless::follow_raid`) count a walker as come to the works when it has covered what it
had to go when the horn blew: measured to the works of the moment the raids looked strung
out, the town's edge drawing back before those behind as the first tear it down.
Measured (`tests/siege.rs`): ten skeletons round a house have it down in 224 ticks; forty at
the hall, twenty of them on it, in 601 from the first blow.

**Packs (2026-11-29, [siege-plan.md](siege-plan.md), R3; the owner: "if it is the same valley
spreading them out when the pathts are close would look realy good, from wave 4").** From raid
`RAID_PACKS_FROM` (`raids_sent` as the wave rises) a body's front stands in packs. It is one
`Muster` still - it marches, keeps to its slowest, halts and storms as one - and only
`Muster::fronted` is other: given `dice` (`Muster::dice`, a hash of the map's seed, the wave
and the body's part, nought before the fourth raid and in an old save) it lays the files out
as packs in place of the groups of `RAID_GROUP_GAP`: one to every `RAID_PACK` on foot,
`RAID_PACKS_MOST` at the most, each so many files abreast as its roll gives it (a half to
one and a half shares), and between two of them a gap of `RAID_PACK_GAP` to three times that
by another roll - the gaps together a third of the ground at the most, so on narrow ground
they are drawn in. Too few for two files to a pack: the groups as ever. The dice are kept
with the muster, so a front made anew for other ground (`keep_musters`) has the same packs.
300 are 60 files in six packs with five gaps: 698 px broad (544 in its groups, as before).
**What was tried first and taken out** (the same day): packs as bodies of their own, each
walking to a point of its own on the halt's line. Far out that cannot be done - every way of
`dead_far` leads to the hall's one door, in eight directions that run together into a line,
and a pack walked aside (by the push across a front, by a straight step, or risen in line
with its stretch) was led back onto it; near the town it worked, a pack going straight for
its point once on the tide. But a body in packs of their own does not keep to its slowest:
packs without a giant were at the halt a thousand ticks and more before the rest and
waited there. One body with gaps in its front does all of it with the code there was.
Measured: 160 before the walled town (`tests/raid_march.rs`) stand at the horn 332 px broad
with a gap of 53 px showing north to south, the third raid's 160 278 px with none. The raid
trials (`raidtrials` with `AF_RAID=4`, which now follow every body of a wave) on the peaceful
town (valley, 8,192, seed 1): 300 and 1,000 from each of the four sides, eight raids, none
with a fault, the horn 480 to 1,000 ticks after the first halted, as for raids not in packs.

**The tide** (`sim/tide.rs`, since 2026-11-29; the owner's "swarm the walls like a flow of
water", [horde-plan.md](horde-plan.md)): while the dead are about, `Game::tide` holds the land's
*height* to them over a window round the town (its buildings within `TIDE_REACH` of the hall,
and `TIDE_MARGIN` more), on the 4 px walking grid. `Game::keep_tide` (first thing in
`step_dead`) takes a mark of every building's place, kind and standing (`tide_mark`) every ten
ticks, and when it is no longer the tide's own hands what the tide is made from (`tide_ask`: the
window's dead costs, `Nav::dead_costs_in`, and the cells of the walls and gatehouses, of the
standing works and of the buildings' doors) to the fields' threads, no oftener than every
`TIDE_EVERY` ticks; `TideAsk::make` makes it there and it is put in force `TIDE_INSTALL` ticks
on (a test waits for it; the window takes it when it is ready; a browser makes it on its one
thread, and far less often). It is dropped when the last of the dead is gone and not saved.
`make`, in order:

1. **Sides** (`Tide::side`): the cells walls and gatehouses lie on, standing or not, are
   `ON_WORKS`; what can be walked to from the window's edge without crossing one (a flood by
   steps straight, never aslant) is `OUTSIDE`; the open ground that cannot is `INSIDE` - the
   ground behind the works - and so are shut cells beside it (a house's edge).
2. **Over the walls** (a first field, `FieldWork::seeded`): over the standing works alone, the
   way to the nearest ground behind them. A standing wall with such ground within `TIDE_THICK`
   through it *shuts the town off*.
3. **The town**: the ground behind the works, and outside them the open cells within
   `TIDE_TOWN` of a door or of the straight line between two doors no more than `TIDE_CLOSE`
   apart (`nearest`, below).
4. **The height** (the second field): from the town over the dead's costs - walls that shut
   the town off *shut*, any other standing wall `TIDE_FREE` a cell (hardly more than open
   ground), a section down or going up open where it is open. Worked till every cell nearer
   than `TIDE_WALL` has its way (`FieldWork::work_to`); then each open cell at the foot of a
   wall that shuts the town off is made a goal at that height, its way into the wall
   (`goal_from_here`), and the work goes on. So before such a wall every way leads straight to
   the nearest of its face, unless a way through a hole in it is shorter than climbing. On the
   wall's own cells the first field's way is put in: on over it.
5. **The straight way** (`Tide::aim_at`): for each cell the step to the nearest of the town's
   ground and the walls' feet as the crow flies (`nearest`: the nearest handed on from
   neighbour to neighbour, down the grid and up again, in whole numbers), kept as a unit step.
   The field's own ways are steps from cell to cell, eight of them, and run together into
   lines before every corner and bump of the town's edge; in the first cut a raid came on in
   as many files as the town had houses.
6. **How near** (`Tide::near_at`): pixels to the nearest standing work or door, the same way.

In `step_skeleton` one of the dead in the window goes by the tide's field, not the hall's (`way_field`,
`way_at`): on open ground straight along `aim_at` where the field's way agrees with it within some fifty
degrees, else by the field as on the way to the hall (`smooth_way`, then cell by cell); at a stone wall
its way leads into, a skeleton or one of the armoured climbs it: `WALL_CLIMB_TICKS` at its foot, counted
in `Skeleton::climb` each tick its next step is the wall, then onto it and over at its walking pace, the
count run down as it crosses (not dropped at once: pushed back off the edge by its neighbours, it
climbed the wall all again) (`climb_pace` is 1 on stone; till 2026-11-29 a crawl all the way,
`WALL_CLIMB_PACE`, which a wall's stairs, of timber, still are) - anywhere, not only shut out with no
giant about. Whom it goes for must be on its side of the works (`Tide::side`, in `step_skeleton` for the
living and in `pulled_to`, `nearest_tinder` and `roam_to` for buildings, `within_works`); the pull to a
garrison from afar is off while it is on the tide. In `spread` a giant gives way to giants alone, one of
the others pushed by a walking giant steps aside from the line it walks (the `Crowd` keeps each one's
last step), and nobody is pushed off ground its way leads over onto ground with no way on (at a pond's
edge four of a broad front pushed one another off a stream's cell into the pond's, stepped back, and
stood there for good). `tests/tide.rs` holds the measured figures; the `wave` headless scenario sends a
wave at a saved town.

**Whom the dead go for** (since 2026-11-29): `nearest_prey` takes the nearest soldier in sight,
and a villager only with none. A standing tower or ballista is one of the works a raid halts short
of, and no door of the town's (`tide_ask`): the tide leads to none. And `Game::might`
(`tide::Might`, made every `MIGHT_TICKS` in `keep_tide` while a tide is in force): the soldiers
out of doors or up on the works, and the villagers up on the towers (`tower_up`), counted by
squares of `MIGHT_SQUARE` over the tide's window and smoothed four times over their
neighbours; `Might::pull_at` gives the way toward more of them and how hard it draws (half with
`MIGHT_HALF` more a square that way), and a charging walker's straight step is bent by
`DEAD_DRAWN` times that (`step_skeleton`; not a necromancer's).

**The dead by the thousand** (since 2026-11-29; [horde-plan.md](horde-plan.md), phase 5). A
raid's cost grew faster than its numbers - 3,000 of the dead cost 17.8 ms a tick against 3.2
for 1,000 - because each of them looked over the whole town or the whole raid. Now:

- `sim/squares.rs`, `Squares`: a list of points put by squares of a side in one pass - a flat
  table with the points' numbers square by square, each square's in the order given - so "who
  is near here" asks the few squares round a place. Used for the push apart (`Crowd`: all of
  the dead by squares of `DEAD_SPREAD`, the giants by squares twice that; a `HashMap` of lists
  till then, half a raid's cost), for whom one of the dead goes for (`Living`, by squares of
  48 px, made each tick while the dead are 128 or more) and for `dead_near` (`DeadBy`, squares
  of 64 px, made as each tick begins - `Game::keep_dead_by` - and asked for reaches up to
  200 px: a villager's fear).
- `dead::Built`, `Game::building_by`: the buildings by squares of 32 px (`keep_built`, made
  anew when one is put up or gone), so the building beside one of the dead is looked for among
  those of its square. `building_at` goes over every building of the town; asked by each of
  the dead at a wall every tick, that was 46 ms of a tick with 3,000 of them at a wall of 80
  sections.
- One of the dead in the town with nothing left to go for looks again on its turn (every
  `DEAD_PULL_TICKS`), not every tick.
- `dead::Lay`: what one of the dead reads of the game - the ground, the ways, where the town
  is - as a view every core may share; `Lay::spread` pushes them apart on every core at once
  from `DEAD_AT_ONCE` of them on (each stepped in its turn first; the push reads only where
  each stood as the tick began, so it comes out the same however it is shared out), and their
  footsteps are gathered and put on the ground together (`World::mark_all`).
- `keep_musters` finds each walker's place in the list by halving over their ids, which stand
  in the order they rose (a map only when a test has set them down out of order), and keeps
  each one's slot by that place.

Measured, the `assault` scenario, one tick with the dead's part and an empty town's: 0.6 ms
with 300 of them, 1.5 with 1,000, 3.1 with 3,000 - a microsecond each, in step with their
number (1.0, 3.9 and 13.8 before). On the peaceful town (767 people), 3,000 of the dead cost
some 6 ms a tick, a third of it their footsteps on the ground. Still each in its turn: the
step itself (a half to a third of what is left).

## Villagers with bows (`sim/archers.rs`, 2026-11-23)

`Npc::bow`, `arrows`, `iron_arrows` (saved, default none); `Game::half_sheaves` the half sheaves left at
stores; `Game::bowmen` (not saved) the grown villagers without a bow and with one, counted every 60
ticks by `count_bowmen` (the smiths ask while `npcs` is taken out, stepping). `bowman` says who takes
one: grown, with a home, not the town's guard. `spare_bows` is what `stock(Bows)` holds over the
garrisons' bow want (`arm_wants`) and what recruits have claimed, no more than `kit_sources(Bows, NONE)`
holds (no garrison's store). `bow_errand` is an evening errand after clothes (`Reason::Bow`,
`Reason::Arrows`): the nearest source, iron-headed
arrows before wooden, a half sheaf's store first. `put_arrows` leaves half sheaves at a store (two are
a sheaf again): a recruit's, a disbanded bowman's odd ones, and the wooden ones `arm_villager` changes
for iron-headed. `enlist` takes the bow with the villager (`recruit_from` prefers one with a bow for a
bowman); `dismiss` gives it back. `supplies_at` brings an arrowsmith wooden arrows while
`heads_arrows`; `process` uses them in place of wood. `arm_villager` runs in
`decide` wherever they stand, taking only where `kit_sources` allows (`take_kit`). From the audit of
2026-11-24, in `decide`: a cart whose `mine_cart` building is gone loses it; `cart_back` sends a free
hand with a hand cart and no errand to the nearest store with `shed_room`; a supply set down at a built
workplace is capped by its keep (`haul::supplies`). `plan_flows` gives a store `Flow::Empty` for a good
it holds and has no room for (emptied to the last unit in `plan_hauls`). `step_npc` clamps every
position to the map. Nothing called from within `step_npcs` may look for villagers in `Game::npcs`: it
is empty for the pass (taken out, `std::mem::take`). A cottage join finished by a roofer is therefore
only noted (`roofed` -> `Game::joins_done`) and carried out by `homes::finish_joins` right after the
pass (2026-11-24: `join_houses` moved nobody, and the second household kept a home that was gone). Meals
(2026-11-24): `eat_at_home` runs in the evening, and also for one `late` (home past the evening's end,
or `hunger >= 1`) at any hour; `famished` (a day without, not fed today) makes `hungry` true by day and,
in `decide`'s `Phase::Day`, sends them to `breakfast` first (home if `pantry > 0`, else `supper_place`,
never the place they stand at); `supper_place` is the minded, stocked market within `MARKET_REACH` of
home, else `nearest_store(Need::Food)` while any store has food, else the nearest stocked market
anywhere, else the hall; `eat()` at a place with nothing counts a hungry day only when no store, no
stall (`market_food`) and not their own pantry has any; `pantry_spare` is worked out from the stores
alone, not `edible()`. `take_fright` (and the way out of `State::Hide`) asks `Game::fear_of`:
FEAR_RADIUS, or FEAR_HUNGRY for one a day without food (at any hour, as `breakfast` is). In the town the
dead go to their `aim` by `dead::by_its_way` (the aim's own `Game::fields` entry, smoothed like
`dead_far`) or, for a house, which has none, `by_a_way_round` (a `Nav::search` to its door, kept in
`Game::dead_ways` by skeleton id, not saved); both step by `off_the_way` - the walking grid's cells and
`blocked`, not `barred`'s pixels - and `shamble` is what is left when neither leads on. `nearest_tinder`
takes a building whose field reaches the skeleton first. A hound's aim in the town is `roam_to` (a hub
within `HOUND_ROAM_REACH`, another than the one it is at, by `hash2` of its id and `tick / HOUND_ROAM`),
not `nearest_tinder`. `off_the_way` goes by the cell's walking cost; what stands on a pixel of an open
cell stops only one that can burn the building it belongs to (and a gatehouse all, a wall the hounds,
giants and bloated): held to every standing pixel, one of the dead went to and fro between `by_its_way`
and `shamble` at a crate behind the hall. `by_its_way` takes the smoothed way only within sixty degrees
of the cell's own. Every one of the dead is put on the map by `raise_body` (a raid), `raise_party` (a
raiding party) or `conjure` (a necromancer's), all at `edge_place`: beside a spot on the map's edge (for
a necromancer the raid's `raid_from`, else `find_raid_from`, else `nearest_edge` to itself), nearer the
spot till `dead_far` reaches the place - but a lair's (`sim/lair.rs`), who wake where they lie. In
`step_skeleton` a cell `dead_far` does not reach counts as the town reached only with a building within
`DEAD_STRAYED`; further out it has strayed and goes back onto its way (`way_back`), or with none near
`shamble`s for the town's centre. One that has reached the town and finds no step on to its aim -
neither `by_its_way` nor `by_a_way_round` leads on from where it stands, nor `shamble` - steps back onto
the dead's way (`way_back`, `step_back`) as a strayed one does (since 2026-11-26: on the few open pixels
of a cell shut by water, where no way starts, two stood for good 450 px out on an open map, and three in
a town in the passes; `tests/dead_stuck.rs`). `tests/audit.rs` reports any of the dead first seen more
than 60 px from the edge. `Game::company_reach` gives a company's reach for the player's eye: `shoots`
(its formation's middle - or its median bowman in sight, not formed up out of doors - and the furthest
any of them shoots: `BOW_RANGE`, times `WALL_REACH` or `TOWER_REACH` up high), `engages` (`GUARD_REACH`
round its post on guard or round its garrison's door while in) and `anywhere` (on attack);
`ui::draw_flags` rings them for the picked company (`SHOOT_RING`, `ENGAGE_RING`) and `army::order_menu`
writes them. `burns` leaves out what the dead cannot come up beside (`building_beside` wants a `blocked`
pixel): a fire pit, a moat, a stack. `take_fright` takes its shelters from `shelters(kind)`: a hub.
`take_fright` calls `takes_aim` before fear: with arrows and one of the dead within `BOW_RANGE` but none
within `VILLAGER_RUN`, `State::Shoot`; `shoot` each tick looses an `Arrow` every `SHOOT_TICKS` (led by
`lead`), false with none in range, one come within `VILLAGER_RUN` or no arrow (then `rethink`).
Production: `armament_of` returns a bow every other batch at an arrowsmith's whose last batch was arrows
and whose garrisons' choice is arrows, while `villager_bow_due`; once the garrisons want nothing,
`villager_arms` (bows for those without, half a sheaf a villager over the garrisons' arrows) before
`ARMS_FLOOR`.

## Navigation

A cost grid of 4×4-pixel cells. A cell is blocked when 7 or more of its 16 pixels are built on.

Every shared destination — the town hall, each fire pit, each workplace — has a **flow field**:
for each cell, the direction of the next step toward it (one Dijkstra with a bucket queue).
Fields cover a window around their building: 144 cells for farms, pits and most others, 384 for the
town hall and for woodcutters', foragers', hunters' and charcoal burners' huts, whose people range far,
240 for an alehouse, and for a mine or quarry as far as one may be opened (`Kind::field_radius`). The
town hall has three more covering the whole map: for newcomers walking in, for the dead and for those
who wade. They are large (4 million cells on the largest map, about half a second to build), so they
run on their own slow schedule. All fields are built on
background threads - a pool of their own (half the cores), so a long job never holds up the
tick's or the frame's own parallel work - from a snapshot of the cost grid. In tests and headless
runs they are installed at a fixed later tick, waiting if need be, which keeps the simulation
deterministic; in the window (`Game::never_wait`) whatever has finished is installed and the rest
on a later tick, so a tick never stalls. A round rebuilds the fields whose ground changed (a
building placed; `HUB_FIELDS_PER_ROUND` at most, four of them wide), and at most
`HUB_FIELDS_IN_TURN` others in turn for the roads worn since.

**The cost grid follows the ground every `NAV_REFRESH_TICKS`** (`Nav::refresh`, at the start of a
round): the chunks worn, grown over or sown since (`World::chunk_dirty`, about 350 of 4,096 in a town of
500; `REFRESH_CHUNKS` at most, the rest the next round) are scanned again and their costs worked out, on
every core. The blur of the wear (`cell_cost`: four cells either way, weighted to the middle) is added
up along the rows and then down them for a whole block (`block_costs`, since 2026-11-24: 18 cells looked
at for each, not 81, the same costs to the last bit - a unit test holds the two against each other),
which took the refresh from 7 ms of that tick to 4. (Tried and dropped: each chunk in its own turn, a
few a tick. No tick then does them all, but the costs change at other ticks than before, the town grows
another way, and three tests of what a town comes to no longer held.)

**Frame budget.** A frame ticks the game only for `TICK_BUDGET_MS`; when more ticks are owed the
game runs slower instead of the frame rate dropping. **Per-tick figures**: the stores' room for
each good and the markets' food are counted once a tick (`take_stock`); a children's gang's
meeting point once a spell (`Game::gang_spots`); how many loose stones lie in each chunk is kept
up to date (`World::stone_count`). Farms look at their calendar at their own turn
(`FARM_CALENDAR_SPREAD`) and their sweeps begin on every core at once.

**What cannot be seen is worked out less** (`performance-plan.md`). In the window the game
knows the part of the map on screen (`Game::view`, a `View` with a margin). A villager only
walking, playing, idling, at home or chatting who is off it is stepped every `LOD_OFF_SCREEN`
ticks - zoomed out from 1:4, on screen too, every 2 to 8 - and that step stands for the ticks
between (`Npc::lod`): it walks that far along its path, drifts that far, counts its timers and
turns through them; its footsteps fall every 2 px at twice the wear, a stretch's all where it ends - laid as one, each pixel underfoot visited once (`World::footsteps`), to the pixel what laying them one by one leaves. Anyone at work is stepped
every tick. Whose turn it is this tick is settled once for everyone (`turn_of` into `Npc::lod`,
0 for not theirs), in the pass that moves the walkers ahead of the turns (`Game::walk_ahead`):
those only walking a way are moved on all cores at once from the ground as it stands (`walk_on`
over a `Footing` - the ground, the season), their marks (`world::Mark`) gathered in order and
put down together (`World::mark_all`, the map in bands of chunks, a thread to a band, each
pixel worn in the villagers' order); their turn then finds them walked (`Npc::walked`). The
same game on any number of cores; `PLAIN_CORES` walks each in their turn as before. A villager asleep, chatting or waiting dozes (`Npc::doze`): passed over until the
tick it wakes, or until something changes its state. Off in tests (`Game::lod` false).

Houses have no field. The walk home from a hub is that hub's field traced from the house door
and reversed; the walk from a hut out to a tree or a hunting ground is the hut's field traced
from that spot and reversed. So every trip a villager makes is a short trace through an existing
field; there is no per-villager pathfinding. *(The original plan had A\* for home↔farm trips. Windowed fields
for farms made it unnecessary, which is simpler and cheaper.)*

When a building is placed, villagers whose remaining path crosses it stop and re-plan once the
fields have been rebuilt around it.

## The town plan (`sim/plan.rs`)

`Game::plan_places` runs at the start of every `assign` pass (40 ticks) and sets each workplace's
`Building::wanted`; `places` is the smaller of that and its own places (a farm's helpers, a kiln with no
work), and `assign` lets go of anyone over it - the furthest-living first, sorted by home-to-work
distance - for every kind but the hall and the market. A forester's hut that is planting
(`plan_forestry`: its felled ground left, and the town not short of wood) keeps all its places, whatever
the plan shares out, till its `trail` is empty; `has_work` ends with the trail. A villager takes the
nearest free place whose way-field reaches their door - or, since 2026-11-19, whose field reaches the
hall's door while the hall's map-wide field reaches theirs, the way the walk to work then goes
(`nearest` with `via`). Before, a workshop out past its field's reach from the newer houses stood empty
with dozens jobless: a horse farm reached 1 of 20 such doors, a weaponsmith none of 30. Coal and stone
quarries get a field as wide as `MINE_SEARCH` (as the iron mine's is `IRON_SEARCH`), and a charcoal
burner a lodge's, so theirs reaches the hall.
- **Planned industries** (`plan::aim`): woodcutters for wood, foragers, hunters and docks for food (the
  town's edible total), stone, coal and iron mines, and smelters for ingots. `Game::target` is the
  group's `PLAN_PER_HEAD` (food: `lean_days` + 6) times `Game::focus` times the people, at least
  `PLAN_FLOOR`, and for a good at most the stores' room (`Game::rooms`, worked out once a tick). `plan::want` is
  `1 - smoothstep(1 - TARGET_SPREAD, 1 + TARGET_SPREAD, held / target)`; the industry's places
  times that, rounded, at least one while `short_of` (under `TARGET_KEEP` times the target, and
  not `full`: a good's `count` under the stores' room, `rooms`, as `has_work` asks - none wanted
  while it is), are
  shared among its buildings in proportion to their places, the rest to the first. `has_work` for
  these kinds is `short_of` (plus a mine's yard, a dock's frozen river, the stores' room).
- **Any other workplace** wants all its places while `has_work`, and none once `idle_from` is a
  day old; farms, kilns, markets, logistics centers, masons and the hall keep their own rules.
- `Game::at_work` counts those holding a job there whose state is about its work (to work, at
  work, felling, foraging, fetching and carrying, resting at it) while it has work: the cards and
  the hover line show that against its places.
- **Shares** (`Game::plan`, percent, adding up to 100, set by `Command::Plan`): `Game::focus`
  is a group's share times `GROUPS` / 100 within `PLAN_FOCUS`; `target` multiplies the per-head
  aim by it, and `arm_wants` (the smiths' wants, which `Game::arming` ranks) multiplies the
  garrisons' wants by the war group's. `Game::arming` picks with the metal a smith can have:
  for one smith's (`smithing_at`, so `has_work`, `recipe_of` and `plan_places`' day of idling)
  its own shelf and the stores, for the kind as a whole (`armament`) every shelf; of the stores'
  iron only `Game::iron_spare` - all but `tools_iron`, what the tools the workplaces are short of
  (`tool_demand` less the stores' tools) take, less the smithies' `input`, or `SMITHY_MIN_IRON`
  till a smithy is marked out. Mail is left out while a sword can be made. The same spare iron
  gates a smith's own fetching (`supply_short`, and the sack it takes), the haulers' loads of
  iron to it, and iron arrowheads (`arm_wants`). `Game::supplies_at` is `haul::supplies` less the
  iron and coal a weaponsmith's or arrowsmith's next make does not take (`extras_of`): what the
  haulers bring it. `plan::reshare` sets one share and gives the others what
  is left in proportion (largest remainder); `PRESETS` are the ready-made plans.
- **Sharing hands:** `plan_demand` gives each planned industry's places wanted (the want curve for
  `AIMS`; a war workshop's places while it has not been idle a day) and each group's total
  (at war the war workshops' places are filled first, the rest shared out);
  `plan::share_out` fills those from `Game::free_hands` by the shares (water-filling: up to each
  share, the rest to those still short, one at a time by the largest share when less than one
  each is left). `plan_places` scales each industry's places to its group's share before handing
  them to its buildings. `free_hands` keeps out workers at unplanned trades ranked ahead of every
  planned trade in the work order, so promoting a trade still draws people to it.
- **What arms take:** `plan_places` first works out `Game::plan_extra` (`war_inputs`): for each
  arm the weaponsmiths', arrowsmiths' and woodwrights' wants (`arm_wants`, already times the war focus) are
  short of, its wood, iron and coal, and for that iron its ore and coal; `target` adds it to
  those aims. Worked out once a pass, not per call: `arm_wants` walks the garrisons.
- **Founding:** `plan_short` lists the kinds to found another of - an aim held under half its target
  with every one of its makers built and full (food: the hunters' lodges and foragers' huts, docks not
  counted, as they freeze; coal: the coal mines, as a burning kiln lets its burner go - a charcoal
  burner is founded if no mine can be), and the smiths whose arms are under half their wants with every
  place filled (`Game::arm_held` counts the arrows together). `settle` tries them after the garrisons'
  first smiths, while there are jobless villagers with a home for its places and wood (and stone) for
  it, with the usual founders (`found_lodge`, `found_mine`, `found_smelter`, `found_in_town` the rest).
  A smelter is listed only while every smelter has work (`has_work`: ore to smelt) and the stores hold a
  day's ore for another, and a smith only while every one of its kind has work and the arms are short
  counting only those the stores hold the metal for (`npc::extras`, the iron by `iron_spare`): with the
  metal short those that stand are waiting for it (2026-11-23) - and never more weaponsmiths (nor
  woodwrights) than one for every `PEOPLE_PER_WEAPONSMITH` of `Game::pop`, arrowsmiths than one for
  every `PEOPLE_PER_ARROWSMITH` or leatherworkers than one for every `PEOPLE_PER_LEATHERWORKER`.
  `arm_wants` caps the kit for free places (garrisons') at `ARMS_SHARE` of `Game::pop`, `ARMS_FLOOR` at
  least, a weapon at a time.
- **Nearer hands:** `Game::nearer_hands`, right after `new_day` at midnight: per trade (not the
  hall's watch, not a market's stall), every pair of workers at different workplaces is checked
  and swapped when both walks shrink by `SWAP_GAIN` and each workplace's field reaches the other's
  home door; then for each workplace whose furthest-living worker walks more than `COMMUTE_GAIN`,
  the nearest jobless grown villager with a home takes over if they live `COMMUTE_GAIN` nearer
  (the furthest workers found in one pass over the villagers). A worker moved mid-task drops it
  where they are, as in `assign`. Workers per building do not change.
- **Nearer homes:** `Game::nearer_homes`, by day, every `HOME_TICKS` ticks for one villager in
  `HOME_ROUND`, with no dead awake: of the homes nearer their work (its field reaching the door),
  the free place or the change of homes with a grown-up there that shortens the walks most,
  `HOME_GAIN` at least. The jobless and a center's temps count as walking nowhere: they never look,
  but may be changed with. Children with no grown-up are then given the nearest free child's bed.
- **Forecast:** `Game::forecast` gives each group's `Outlook` (holds, target, yesterday's change from
  `flow_yesterday`, working, wanted, got) from the shares as set now. The panel (`Session::plan_panel`
  in `ui/army.rs`, drawn with the garrison panel's pieces) shows it while the hall's card is pinned or
  held, and pinned itself till closed; `Look::Slider` is a piece whose click or drag gives the share at
  the mouse (`ArmyAct::Share`), `ArmyAct::Preset` a ready-made plan.

## Villagers

A small state machine per villager (`sim/npc.rs`), driven by three phases of the day that follow
sunrise and sunset. `decide` picks what to do and can be called at any time: if the villager is
already doing the right thing, nothing changes.

**Layouts.** A kind with several layouts (`Kind::layouts`: the farm's six, `FARM_LAYOUTS`, of which only
`FARM_LAYOUT` is built since 2026-11-25; the brewery's three vats, `BREWERY_3`; the smithy's yard beyond
the forge, `SMITHY_BEYOND`; the alehouse's wing or kitchen; the dock's smokehouse on the bank,
`DOCK_SMOKE` - only a dock's deck and pier may stand on water, so where the smokehouse would, that
layout is refused) keeps its choice in `Pose::span` (`Pose::layout`), and `Pose::parts` returns that
layout's parts (main part first, so `material`'s `(kind, part)` match holds). `Pose::radius` is taken
from the parts of its own layout, `Kind::radius` from the largest. `Game::fit_layout` chooses: of the
layouts that pass `check_place`, the one with fewest pixels in the way (built over, not buildable, road)
under and within 3 px of its parts beyond the main one, ties broken by a hash of the position. `place`
(the villagers' foundings) and `place_built` (set-ups) call it for everything placed with `span` 0 (a
span already set is kept), and `found_farm` before its free-ground test. The player's blueprint is
static (the owner, 2026-11-21: a brewery's changed size as it was moved about): the build tool shows
every kind in its first layout - a farm as its barn alone (in hand only: a farm placed, site or built,
is marked whole, `draw_placed`, its land ringed when its card is open; 2026-11-26), a fishery turned
only by hand (2026-11-26; `fit_dock` is the villagers') - and `Command::Place` builds it so
(`place_as_shown`), never fitted; only a farm is fitted on placing, to its one layout. A layout may move
the floor (`Pose::floor_part`; `Pose::walked_part` makes it open ground at its rim), its own spots
(`work_spots`) and route (`Pose::route`). The smithy's yard beyond the forge is turned a quarter round
(`Pose::yard_turned`): its spots and things are kept in the yard's own terms (a, b) = (-v, u), so the
anvil still faces the forge.

**Stock you can see.** `Pose::piles` lists a building's piles (`Pile`: a block of cells in its
floor's own terms - so a turned yard's turn with it - what it counts, `Count::Input`, `Stored`,
`Goods(c)`, `Fill`, `Made` (this year's, bare in winter) or `Wares` (the town's most-held foods,
while a stall has its keeper), and how many units to a cell). `Building::pile_cells` says how many cells are
full (a store's `Fill` by its share of its room), and `render::piles_pass` draws them, back row
first, in `load_colour` - a store's in the colours of its goods by their shares; with snow lying,
its top row white. Render only: the world's layers are not touched. A dock's nets and its boats
upturned on the shore in winter are drawn in `boats_pass`, the same way. The bridges are cover drawn
in `world_pass`, before it, so `boats_pass` leaves out every boat pixel over bridge cover (`is_bridge`):
a boat passes under a bridge, not over it (2026-12-01).

**Work yards.** A smithy, a weaponsmith, a smelter, a carpenter and a leatherworker have a third
footprint part, a work yard before the forge, furnace, lean-to or frame (a woodwright and a bakery too);
a brewery has a fourth, the floor round its vats; a tannery a third, the floor, with its six barrels
drawn on it (`TANNERY_BARRELS`: three pairs, lime white, then red and brown; they block as any building
pixel; its route point leads round the last pair to the floor); a mill its sack bay; an arrowsmith's
lean-to is its floor (`Kind::floor_part` names the part): its floor is `M_YARD` (walkable by those who
work there, `COST_YARD` to cross, nothing else may stand on it), its things (anvil, trough, coal, rack,
grindstone) are blocking pixels drawn in `material` at `(kind, 2)`, and its rim a low rail open toward
the door. `Pose::work_spots` lists the spots of a round (`FORGE_SPOTS`, `ARMS_SPOTS`, `SMELTER_SPOTS`,
`CARPENTER_SPOTS`, `LEATHER_SPOTS`, `TANNERY_SPOTS`, `BREWERY_SPOTS`, `ARROW_SPOTS`, `MILL_SPOTS`;
`BAKERY_SPOTS`, `MUSHROOM_SPOTS`; and with no floor, round them, `STABLE_SPOTS`, `SHEEP_SPOTS`,
`CLAY_SPOTS`, `MINE_SPOTS`, `SULPHUR_SPOTS` and `CIRCLE_SPOTS`): where to stand and look, in the yard's
own terms, and a `Labour`; `Pose::yard_point` turns one into the world, mirror and turn included. In
`process` (`walk_spots`) a worker heads for the spot `n.work` points at - one round per batch, never
quicker than `WORK_ROUND_MIN` - and drifts there at 0.6 px a tick - and when the straight walk there is
blocked (`World::clear_line`: open ground or a work floor, no fence, no squeezing between two pixels
touching at a corner), `Pose::way_to` picks the next point: along the pose's route (`Pose::route`, a
corridor of points round the building - to a floor beside it, or down the lane to an animal farm's pen
gate) toward the end nearest the target, of its points in sight the one furthest that way; else the
latest earlier spot of the round in sight; the second worker (`Npc::rank` 1) is half a round behind and
at the anvil takes the striker's place. The walking is for the eye: the work counts every tick wherever
they are. The renderer finds the spot from the target and shows `Labour` as an act (`Hammer`, `Pump`,
`Crank`, `Saw`, `Stir`, `Scrape`, `Whittle`; `Labour::Inside` is the miller at the stones, not drawn),
with sparks at the smiths' anvil and grindstone. `Npc::rank`, a villager's place among their workmates
by id, is set at the start of each tick (while `self.npcs` can still be seen; during the update of each
villager it is taken out), and is what `boat_of` returns.

Jobs are of two kinds. Farmers work a **sweep** (`sim/sweep.rs`): a best-first flood outward from the
barn, ordered by distance bent with noise, so the worked ground grows as a ragged shape that flows
around obstacles and stops at paths. Sowing, reaping and clearing forest are the same sweep with a
different action. Since 2026-11-30 every sweep floods across any open ground - roads, paths, bare rock,
sand, gravel - and stops only at buildings, water and mountains, each task working only its own pixels
(a barn on rock had reached no grass; a field beyond a road went unreaped). Before a farm's first sowing
(`sow_year` 0) `Sweep::short_of_land` goes by `room`, the open ground on its land as `plan_field` would
sow it (`open_room`, counted once a day). In its down time (`Sweep::idle`: no other task) a farm begins
`Task::Tidy` once a day: the sweep steps to canopy or `C_STONES` pixels `in_field` - crops or stubble
within `TIDY_REACH` in six of the eight ways - for its own hands only (`open_places` adds none), giving
way to sowing, reaping and mowing; in winter `clearing` counts it as the farm's work. A sweep keeps to
the farm's own land: the pixels nearer its barn than any other farm's (`land::owns`), so farms side by
side split the ground between them and no pixel is flooded twice. The line between them is bent
(since 2026-12-06): `owns` asks for the nearest barn not from the pixel but from `land::bent` of it,
the pixel moved up to `BORDER_BEND` (9 px) along each axis by two value noises (`rng::vnoise`, plain
arithmetic, the same on every machine) of wave `BORDER_WAVE` (40 px). Every asker bends the same
point, so the land still partitions; and since the noise climbs at most 1.5 a cell, two points never
change places while 3 × √2 bends are under a wave (asserted in `config.rs` as four and a quarter),
which keeps each farm's land in one piece. Further than `BORDER_FAR` (three bends) from being as near two barns,
`owns` gives the plain answer without the noise - it is asked for every pixel of a farm's reach
(`open_room`, a sweep's `push`, `farm_potential`, the placing overlay): measured, a reach of 316 px
square with four neighbours 0.19 ms the plain way, 0.61 ms now, 1.7 ms without the shortcut, and no
difference in a tick (twelve farms 110 px apart, six tenths of a year: mean 0.10 ms either way). `owns_bent` is
the long way, for the test that the two agree. The sowing splits a wheat farm's two crops by the
same bent point (`Sweep::step`, `second`), and `farm_wanting_room` (whose land a felled tree stood
on) asks by it too. Nothing of it is saved: an older save's fields stay as sown, and a strip that is
now the neighbour's is reaped by the neighbour as the crop it is (`Step::Reaped` carries the crop
of the pixel). With neighbours within `FIELD_RADIUS`
(79 px) a farm's land reaches further, 79 × √(1 + neighbours) up to 158 (`Game::farm_land`); the
neighbours and the reach are taken anew whenever a sweep begins. Woodcutters, foragers and hunters go
out into the wild (`sim/wild.rs`): the nearest tree is found along sixteen rays from the hut; game and
forage are counted per 128-pixel square of forest (`Game::game`, `Game::forage`), and a forager or
hunter heads for the nearest square that has any of its own (`find_forage`, `hunting` picks which), then
roams to the best of the squares around (`roam`). Since 2026-11-20 both keep to their hut's woods:
`woods_area` (the hut and `WOODS_REACH`, 250 px) bounds `find_forage`, `roam` and `spot_under_trees` for
workers of a hunter's or forager's own hut (free hands gathering for a store still go as far as its
field reaches), so huts whose areas overlap share the game and forage there, as docks share their water,
and settlers found one no nearer another of its kind than `WOODS_APART`. Game and forage grow only by
`forest_share`, so a hut among fields, grass or houses finds nothing; `GAME_REGROWTH` (1.25) and
`FORAGE_REGROWTH` (2.5) were raised so a lone hut by the woods makes what it did when it roamed 1,500
px. (Cut to 1.0 and 2.0 on 2026-11-25, with every other source a fifth less, the owner finding too much
of everything late on; the constants in `config.rs` carry the old values; the game 1.35 since
2026-11-28.) `Session::draw_reaches` rings the area of the building being placed or pointed at (a mine's
nodes instead: `draw_nodes`, since 2026-11-27 each a rock outline of 13 corners, each placed by `hash01`
of the node's place - straight edges between, some corners notched in - green free, amber a site, red
worked; till 2026-11-29 the worked one's pace for the mine's age written over it), and `draw_kin` paler
those of the others of its kind, sites too, whenever that kind is in hand or pointed at in the build
menu, wherever the cursor is (2026-11-24, the owner's); `Session::reach` is the one table of radii
(lodges, dock, tower, ballista, market, farm, garrisons, stores; a planner's is `draw_zones`, its sites
included while one is in hand). A hunter's spots are points under trees (`spot_under_trees`) at least
`HUNT_SPACING` from every spot on its lodge's list (`Building::trail`, the last `TRAIL_LENGTH`); each
goes on the list the moment it is picked (`claim_hunt`, in `start_work` and `forage`), so the lodge's
two hunters, picking one after the other in a tick, never make for the same place. A hunter's kills ride
in its pack as meat (`Cargo::Meat`) and its hides as `Npc::reaped`; `decide` sends a hunter with meat
home to the lodge (`game_home`), where `arrive` sets both down in its yard (`Building::yard`, meat and
hides, as at a farm) for haulers to fetch (`Game::waiting`).

Workshops (`npc::recipe`: mill, bakery) turn one good into another. Their workers carry both ways: a
sack of input from a store into `Building::input`, a batch per so many ticks into `Building::stored`,
and the output back to the store on the way to the next sack. Fishers row out from the pier and land a
catch every so often. A market stall is a job for a farm family's child (`Game::assign`). Guards were a
job at the town hall (`Game::guards_wanted`; those too many let go in `Game::pay_guards`), on a day or
night shift (`npc::night_shift`). Since 2026-12-09 `guards_wanted` is 0 (the owner: "drop guards, they
are not needed in the current game"): none are hired, an older save's are let go, and the guard code
elsewhere (rounds, night watch, guards up a tower) is left in place but never reached.

## Crops

A crop pixel's `cover` value is `crop * 8 + stage`: which of the three crops it is, and how far
it has grown. Chunks holding crops get a growth turn every
600 ticks, in which each crop pixel advances with a probability that depends on season and soil.
That is what makes a field ripen pixel by pixel instead of all at once.

## Building and settling

Placing a building only marks a **site**, stamped as bare earth in a timber frame. Each builder
adds a tick of labour per tick; the footprint is re-stamped in stages as it rises.

**The villagers' sites give way** (since 2026-11-30, the owner's): `Game::settle` runs the
pass (`found_sites`) and marks every building it placed (serial from `next_serial` before it)
`Building::founded`. `Game::give_way(pose)` lists those of them not begun (`progress` 0, not a
wall's or moat's piece) that the pose stands on or keeps clear, or whose kept ground it stands
on; `check_place_player` is `check_place` with them taken as gone (`Pose::can_place_over`:
their pixels not in the way, their kept ground not kept) - the build ghost's check.
`Command::Place` clears them (`demolish`, as CLEAR) and then places. The villagers' own
placing still uses `check_place`: nothing of theirs gives way to them.

**A kind that found nowhere is left alone a while** (`Game::seek`, since 2026-11-24): every
search of the pass (`settle`, every 100 ticks) goes through it, by the kind looked for. It
keeps, in `Game::sought`, the tick of each kind's last search and how many in a row found
nowhere; while fewer than `SEEK_REST` ticks have gone since - doubled for each in the row, at
most `SEEK_DOUBLINGS` times - the search is not made and counts as one that found nowhere, so
the pass goes on down its list as it did. A second search for the same kind in the same pass
is made (a farm is looked for twice, on good soil and then on any), and counted once. Fire
pits do not go through it: with fires enough `found_fire` looks nowhere, which is no reason to
wait. A search that finds nowhere costs as much as one that finds a place (3 to 4 ms for a
fishing dock with no water in reach, each time the pass comes to it), and it draws from the dice: with the wait a town grows by
other draws than without.

`sim/settle.rs` lets villagers found sites themselves, and `sim/land.rs` gives the numbers both
they and the player's aura use: soil per pixel, a farm's potential (the nearest free ground of
its own land up to the yearly cap, weighted by fertility), forest share, game, and mineral
deposits.

The country trades - farms, lodges, foragers - are looked for in a ring beyond the town:
`Game::town_reach` (since 2026-11-28 a function of its own, tested) is one and a half times the
homes' mean way from the hall, houses and town houses alike, and at most half the reach of the
build area the hall stands in (`planner_at`), so the ring never leaves the area. `found_farm`
takes of its 16 places (`FARM_LOOKS`) the one with the most `Potential::green * (1 -
FARM_FOREST_SHY * Potential::forest)`, then the most `Potential::share` by the same measure,
among those whose field is worth enough and whose ground round the barn is green enough
(`FARM_GREEN`; the last resort, after the lodges, asks no green): green land, and open land
first. `Potential::green` (since 2026-11-29) is the share of `farm_potential`'s sample points
within the disc a full field would fill (`FIELD_CAP` pixels, 48 px out) that are the farm's
own and of `SOIL_GREEN` or more, barren ground and a neighbour's counting as not green - the
farm aura's green (`ui::draw_aura` reads the same constant). On eight 2048 px maps 46-91% of
the places in the ring round a new town pass it, so a look of 16 finds one.

A farm short of room (`Sweep::wants_room`: `forest_ahead` in the sowing, else `sown + cleared <
FIELD_CAP`) is helped three ways. `open_places` gives it `FARM_CLEARERS` hands more, not
`FARM_HELPERS`, while it clears or sows with forest ahead. `Game::farm_tree` - asked before
`find_tree` by a forester's `start_work` - gives a tree on the land of the nearest such farm
within `FARM_FELL_REACH` of the hut: sixteen rays out from the barn, the nearest hit the hut's
field reaches (free hands are not sent so: gameplay.md, *A farm in the forest*). And `cleared`
is counted in `buck`, when the tree is cut up (`Game::note_cleared`, for whoever felled it; not
in the sowing), no longer in `work` when a hand is sent to it. (`Game::npcs` is taken out of the
game during the villagers' turns: nothing asked there of `self.npcs` sees anyone.) A farm
hand sent to a tree from within `BARN_DOOR_NEAR` of the barn's door goes by `route_spot` from the
farm's own field (`State::ToSpot`, then `Chop` as a forester), not by `drift`, which stops at
the barn's wall.

Town buildings go where they belong (`Game::found_in_town`, since 2026-11-18): each kind has a
`Quarter` - industry (smithy, carpenter, woodwright, weaponsmith, arrowsmith, leatherworker, tannery, weaver,
spinner, tile kiln, mason, logistics center, horse farm), storage (the armory), food (mill, bakery,
brewery, mushroom farm, barn) - and its
sites are tried about its own kind (industry: the industry; storage: the industry; food: the
farms, houses and food trades), each scored by `found_scored` as `found_at` scores them - the
busiest ground, tight against a neighbour for workshops - less `PULL_TOWN` points a pixel from
the town hall and `PULL_KIN` a pixel from the nearest of its kind (both counted to `PULL_FAR`):
soft pulls, so a very busy path can still win. A pull of minus infinity rules a spot out.
The villagers' first alehouse comes at `ALEHOUSE_PEOPLE` (a tavern till 2026-12-02), by
`Game::found_by_hall`: rings
out from the hall, 1000 points off a pixel from it, the first ring with room (2026-11-24, the
owner's). The others: `Game::found_alehouse` (since 2026-11-22) scores their spots, 30-90 px from the lived-in houses
with no `Building::inn`, by how many of those houses stand within `ALEHOUSE_GATHER`
(100,000 points each, so the houses outweigh any wear), and rules out a spot with fewer than
`ALEHOUSE_HOUSES` of them within `ALEHOUSE_NEAR` or any inn, built or a site, within
`ALEHOUSE_SPACING` (the houses' inn flags are reckoned once a day, so a new inn's houses still
look unserved for a while: the spacing keeps the next alehouse off them). The first industry is looked for on the way out
from the hall toward the middle of the foresters, kilns and mines, 48 px past the last house on
that line (walked in 16 px steps; a 96 px gap with no house within 40 px ends the houses, so
farmhouses beyond do not count). Buildings out where their
work is (lodges, mines, farms, docks, yards and barns by far-off work, the
smelter by its iron mine) and those among the houses (markets, alehouses) are placed as
before. The smiths (`works_iron`: smithy, weaponsmith, arrowsmith) have founders of their own
(since 2026-11-23) and are left out of the industry the rest is pulled toward, so one out by a
far store or garrison never draws the carpenter's after it. `Game::found_smithy` tries spots
40-100 px from the built stores that take tools and iron (`Kind::store_room`) and scores each by
the places of work that use tools (`Kind::uses_tools`, `Building::jobs`) within `SMITHY_GATHER`
of it - 100,000 points a place, only those with no smithy within `SMITHY_GATHER` of them - ruling
out a spot within `SMITHY_SPACING` of a smithy or, once there is a smithy, with fewer than
`SMITHY_PLACES` such places. `Game::found_smith` tries a weaponsmith or an arrowsmith 40-120 px
from the first of these that is not empty: the garrisons (one kind for both since 2026-11-26)
with none of its kind within `SMITH_NEAR`; for an arrowsmith the towers, ballistas and arrow supplies with
none within `SMITH_NEAR_WALL`; every such garrison - less `PULL_KIN` points a pixel from the
nearest of them and `PULL_TOWN` a pixel from the hall; with none of them, `found_in_town`.
`Game::found_smelter` pairs each built iron mine with the
nearest built coal mine within `SMELTER_COAL_NEAR` not over water from it (`over_water`; a lone
iron mine is its own pair), tries spots 40-100 px from each iron mine and each pair's midpoint,
and takes off `PULL_KIN` points a pixel from the further mine of the nearest pair - so midway
between a pair, else as near the lone mine as there is room.

**Build areas (`Kind::TownPlanner`, 2026-11-23).** `Building::zone` is five percents: the size
of a planner's build area (of `PLAN_REACH`, 1,000 px; 1,600 until 2026-11-24) and a weight for each `Zone` (`Kind::zone`
says which a kind is of, if any). A town planner plans once built, with its AUTO BUILD box
ticked (`Game::plans`); the town hall plans nothing since 2026-11-27 (the owner; it did, built or
not, before). `Game::plan_by_hall` sets a built planner beside the hall, for the headless
scenarios and the tests. `Game::planner_at(x, y)` is the nearest planner whose circle holds the spot;
`Game::zone_turn(zone)` draws the planner whose turn it is for a zone, by weight, from a hash of
the tick (not `rng`: with the hall alone at full weight nothing a town did before is changed,
unless it built further than `PLAN_REACH` out). `Game::zoned(pose)` - inside an area, for a kind
of a zone the area of the planner whose turn it is, and since 2026-11-30 a walk from the planner
of no more than `PLAN_WALK` (1.5) of its radius (`Game::walk_within`: the planner's flow field
followed from where the door would be, `Pose::find_door`, adding up the steps; a planner's field
reaches that far, `Kind::field_radius`) - is asked by `free_ground`,
`free_ground_tight` and the bridge search, so every finder obeys it; `clear_ground` is the old
`free_ground` (a farm's own house asks only that and `planner_at`). So that a town planner's turn
is not wasted, the finders look about it then: `plan_centre` (farms, lodges), `plan_anchors`
(`found_in_town`) and the anchors of `found_house` - all by `planner_turn`, which leaves out a
planner whose area holds the hall: that one plans about the hall and its town, as the hall did. `Command::Zone(building, slider, percent)`
sets a slider. The clerk is a job with nothing to do (`has_work` true, `work` returns by day),
last in `TRADES`. The UI: `Session::planner_panel`, `zone_rows`, `draw_zones` for the rings (a planner placed, pointed at or pinned). The tent cities and the roads are not asked.

## House blocks

`found_house` (settle.rs) tries 48 plots about the homes: two in three next to a home of the same kind -
along its row (`row_plot`, a pixel between walls), back to back behind it (`row_back`: both fronts, both
yards - 12 px for a cottage's garden, 9.5 for a town house's woodbox - and a pixel) or across the street
(`row_street`, a new block, its facing turned by `skew`: 2-5 degrees from a table, no `sin`/`cos`) - and
one in three free about any anchor (also skewed). `row_length` counts a block, not a row: a plot counts
if its row or the block's other row (back to back, facing away) has a house there, so both rows end at
the same cross street (`ROW_GAP`); `row_max` is ROW_LENGTH (6) for cottages, TOWN_ROW_LENGTH (3) for
town houses. `Game::garden_side` keeps a cottage's garden behind it unless the ground there mostly does
not grow and no home is within 46 px. The town house is 39 px wide, so two cottages a pixel apart join
into one (`join_partner`, `join_fits`). **The turned one (2026-11-29).** A plot of town houses at the
end of a block of full length (`row_sides`: the plots with a house either way; `row_max`) with none
turned yet is founded as `corner_house` gives it: `across_end` - a quarter turn, door out of the block,
at the far end of the plot, its front 1.5 px out past the row's - turned on by `skew`, and scored as a
block's other row is (`BACK_WORTH`). `row_sides` counts it as filling its plot (a house of the kind
across a plot, within 15 px of its middle), and counts as far as a whole block beyond a plot (a plot
short of that before: one set at a full block's end from across the street passed). For a town house
`found_house` draws two anchors in three from the town houses alone. A join asks `join_of`: the pair's
town house turned (`join_turned`: the row going on one way, no home within 47 px the other, none turned
in the block; its small turn by where it stands, so the same when asked again as the work is done) if it
fits with the two cottages lifted off and shuts no door (`join_fits` with `lanes`), else at their middle
as before. `found_scored` draws every town building in against its nearest neighbour (`snug`, a pixel a
step, `free_ground_tight` a pixel round it) but a market or a fire pit. That fitting is most of a
search's time, so a spot the `pull` rules out where it was drawn (minus infinity: too near another of
its kind, too few houses about) is looked at no closer (since 2026-11-24: of the spots tried for a
smithy, an alehouse or a fire brigade nine in ten are; a search that found nowhere took 8-16 ms of a
tick and now takes 0.1-1). `blocks_a_door` (in `free_ground`, `free_ground_tight`, the tent cities'
`pitchable` and, since 2026-11-23, a war camp's layout in `camp.rs`: a camp with a piece before a door
is not laid out there) refuses a pose on any nearby building's door lane (`lane`: from its front wall
CELL + DOOR_LANE out, seven wide) or one whose own lane runs into a building; `doorless` kinds have
none. `Pose::stamp` finds the door's cell again (`find_door`) and keeps the yard (`Pose::yard`) off it.
`find_door` gives no door where a fence (`C_FENCE`) lies before it, and passes over a cell with a
mountain's rock (2026-11-24: its "free" was "no building, no water", which a fence and rock both are,
while `nav::scan_cell` shuts a cell on either). `settle::clear_doors` (every 20 ticks, from `tick`)
takes up what lies loose on the cell of every door - `C_FENCE`, or a building material that is no floor,
wall, moat, trench, gate or bridge, on a pixel in no building's footprint (`Pose::contains`) - and
rebuilds the cell's cost: a site's door can gather a neighbour's things between its marking and its
building, after which `stamp`'s `find_door` no longer gives the stored door and the yard is laid on it.
`Sweep::begin_fence` stops `FENCE_BERTH` short of a building. `tests/blocks.rs` runs three towns for ten
days and checks that four houses in five stand in a block (half wall to wall, a quarter back to back)
and that no door is shut. `found_lodge` (the country trades) never searches nearer than the first ring
(`out` at least 0, so 70 px from the hall or planner) and skips spots within `LODGE_FROM_HOMES` of a
home. The `settle` scenario's last shots, `settle_houses` and `settle_houses_close`, are centred on the
densest houses.

## Animal farms' cards

`sim/herd.rs` (since 2026-11-29): `Game::herd_rows` gives a pig farm's, sheep
farm's or horse farm's lines (feed, output, a figure for head added, the ring, the tip) from the clock and the
rules of `tend_flocks`/`tend_pigs` (`pig_nights`, `wool_due` shared with
`tend_flocks`); `ui/card.rs` draws each as a `Row::Recipe` with `Work::Herd` (its label in
place of the feed when none goes in). `tests/sim.rs` `an_animal_farms_rings_come_true` holds
them to the sim.

## Loose stones

A forester's hut counts the trees its foresters fell (`Building::since_stone`, in `buck`); from
FORESTER_STONE_EVERY, `start_work` sends one at a time to the nearest stone within
FORESTER_STONE_REACH of the hut (`Game::stone_near`, State::ToStones), and `pick_stones` sets the
count back to 0 once it is mined. With no store room for stone (`room_somewhere`), `decide`
sends the stone home (`stone_home`) onto `Building::stone_pile`, which is in the count
(`waiting`) and fetched by the haulers like `felled` (since 2026-11-29).

Since 2026-11-26 loose stones make a stone map, like the tree map: `World::stones`, a packed
`Stone` (`u16`: where in its square, its size 1-5, a bit set) to each `STONE_STEP` (14 px)
square at most, made from the seed (`scatter_stones`, `lay_stone`). Its pixels are the cover
value `C_STONES`, drawn as before, under the canopy too. A stone is mined whole
(`World::mine_stone`): its pixels cleared, the square emptied. Nothing of the map is saved: a
save's changed cover chunks are laid back on the map made anew and `recount_stones` keeps only
the stones some of whose pixels are still `C_STONES` - so an old save's picked-over stones stay
gone. Each 64-pixel chunk counts its stones (`stone_count`, by their middles), so a villager's
search (`Game::find_stones`) looks chunk by chunk outward only into chunks that have some; a
stone built over is found out (`stone_lies`) and taken off the map. A site's
stones are cleared as its trees are ("Clearance", above). A loose stone stops nobody: `C_STONES` is
under `C_BUILDING`.

## Stone roads

A stone road is drawn in tight, slightly angular cobbles (`render::cobble`, since the
evening of 2026-12-06, the owner's: "cobble stone that is tighter ... less dirt, maybe even a
lightly edgy"): a honeycomb of stones `COBBLE` (5 px) apart, every other row set over by half a
stone, each strayed from its place by up to `COBBLE_STRAY` of that, a pixel its nearest
stone's. The joint is a band `2 * COBBLE_JOINT` (0.8 px) wide along the line halfway between
the two nearest stones, so the stones meet in straight edges and sharp corners; about 30% of
the pixels are joints. Each stone has its own shade of the paved ground's, lit on the side
toward the light (the north-west) and darker on the far side; snow lies in the joints. It
looks the same whichever way a road runs. (Before: cut setts in rows across the map for an
afternoon of 2026-12-06; from 2026-11-24 round cobbles 4 px apart whose joint widened at the
corners; before that, cobbles of 2 x 2 in rows along the map's axes.) Painted, the road is
`assets/painted/paving.png`, made by `tools/paint_paving.py` (preset `tight`, then `half`):
the cobbles painted at half the pixel art's size, about 2.5 world px (the owner, 2026-12-07:
"half the size ... 2x dense"), as 2.5 px cannot be drawn as a stone in pixels.

A stone road is a ground kind, `G_PAVED`, so a save keeps it with the ground layer; `is_laid`
(an old road or a stone road) stands where an old road used to be checked by name, and
`World::pace_at` gives it `PAVED_PACE`. `sim/roads.rs`: `Game::road_budget` (the sum of the built
paving yards' `Building::road_stone`, each set by `Command::Roads(yard, stone)` from the slider on
the yard's panel, `ui/army.rs` `paving_panel`; the town plan's own slider till 2026-11-27) and
`paved_today` (reset at midnight) cap the stone taken a day; `paved_by_yard` charges `paved_today` to
the yards' sliders in turn, by index, and at midnight each yard's share goes into its
`Building::paved_days` (its card's `Row::Days`, `what` "USED"; 2026-12-01); a free hand
takes it in `start_paving` (from the odd-job choice in `npc.rs`, before felling) and paves in
`State::Pave`, a pixel every PAVE_TICKS. `find_pave` looks chunk by chunk outward, only into worn
chunks, for the nearest pixel worn to PAVE_WEAR; `pave_next` then follows the road down to
PAVE_EDGE (packed road), so lightly walked paths stay unpaved. A look that finds nothing is not made again for PAVE_RETRY ticks (`pave_miss`).
`decide` sends a free hand to `go_pave` before `claim_errand` while `Game::pavers` (counted with
the periodic stock-take) is under ROAD_PAVERS + pop / PEOPLE_PER_PAVER; `stop_paving` gives the
stone still in hand back to the day's `paved_today`; `pave` lays, beside each pixel, the packed
neighbours with two paved sides (`paved_beside`). `tests/roads.rs`: seed 2's town has a stone quarry
and 250 px of stone road by midsummer (it had none).

## Horses

**Own carts** (`Kind::own_cart`: a mine, with its gin's pair; a mason's and a fire brigade's go their
own way): the building keeps a horse cart and `MINE_CART_HORSES` horse for it - a woodcutter's hut a
hand cart (`Kind::own_hand_cart`). While it is home (its horse fed) and `MINE_CART_LOAD` of its output
(`output_of`; a hut's logs) waits, `drive_mine_cart` loads it onto a villager who drives it
(`Npc::mine_cart`) to the nearest store with room and back, where `park_mine_cart` puts it away. A miner
drives from the mine as they dig; a woodcutter carries its logs to the hut (`logs_home` in `decide`),
stacks them there on arrival, and drives once the load is there. A mine is left out of the pickups while
its cart is home or out and its yard has room, and its horses are never spare.

Horses are counted per building (`Building::horses`): a mine's pair, a horse farm's herd (it starts with
`STABLE_KEEPS` and never goes below), or wagon horses at a horse farm, else a farm, a logistics center
or the hall (`Game::stable_horse`). `Game::horses` is the total, counting those on their way
(`Game::led`, a `LedHorse` each, walked along the destination's way-field by `walk_horses` and kept
there on arrival) and those drawing horse carts. Each morning `Game::feed_horses` first sends horses
where they are wanted - a pair at every mine whose gin is cleared and one for its cart, the mason's and
the fire brigade's, one for each horse cart a logistics center keeps - from the nearest horse farm with
more than its pair, or the hall, a farm or a logistics center, counting those already on their way; then
feeds every building's horses where they are; `Building::horsed` marks a mine whose pair was fed, which
is what its digging reads, and a horse farm whose herd was. A horse cart is taken only where a fed horse
is kept (a logistics center or the hall), and the horse goes with it; it is put back only where a horse
can be kept. A settlers' group of `HORSE_GROUP` or more leads a horse in (`Npc::horse` 1).
`Game::spare_horses` (fed, beyond the breeding pairs, not at mines) is reported, and
`Game::horses_wanted` (those short at mines, masons and fire brigades, plus horse carts without a horse)
is what a horse farm breeds for. Mines and horse farms first clear the trees from their gin and pen
(`clearing_yard`, `Pose::tree_in_gin`, `Building::yard_clear`). Where they are and what they do -
walking a mine's gin while its miners are at work, resting in its pen, going about a horse farm's pen in
pairs between grazing spots and the bales - is only drawn (`horses_pass`), from the time.
Every horse is drawn through `steed`: the painting's at the nearest view with it on, else the
frame's. So is every cart, through `cart` (since 2026-12-06, `painted-carts-plan.md`): a horse
cart, the settlers' covered wagon, the fire wagon, a hand cart and the water cart - on the road,
parked at home, at their buildings and stores, at the mines and passing through - handed to the
painting as a `figure::Beast` of its kind (`figure::WAGON` on) with what it carries: logs
(`figure::WOOD_LOAD`), or the load's colour as a whole (`load_tone`), which tints a heap of sacks
and crates (a horse cart's two). `Painted::people` draws it before its horse. So are the pens' and pastures' sheep and pigs on the move (`render/herd.rs`, since
2026-12-06): a pig from spot to spot of its fence, a flock walking together.

## Stores and carrying

**The count (`Game::count`, the owner's corner stone, 2026-11-24).** What the player is shown of
a good is `stock` (the stores) + `waiting` (where it was made: `Building::stored` by
`npc::output_of`, a farm's or lodge's `yard`, `felled` logs, a forester's stone; and what a mason's
yard and the stacks on the ground hold) + `carried` (every villager's
`carry` but a household's own load). The last two are counted once a tick in
`take_stock` (`count_the_rest`, not saved); `count_parts` gives the three, `in_use` what its
users hold beside it (carts out, arms drawn by soldiers, villagers' bows) and `edible_count`
the food figure. `count_at_dawn` and `count_change` (saved) give `changed_yesterday`: the day's
change of the figure itself, not of the tallies. The invariant: **a good leaves the count only
by a user taking it.** What keeps it:

- `npc::unload` puts what fits, sends the rest on (`Npc::drop` = `nearest_store(Need::Room)`,
  never a store whose `policy` is `Flow::Empty`) and, with no room anywhere, `put_over`s it
  at `Game::over_store`: where the carrier stands if that store's kind keeps the good, else
  carried on to the nearest store that does, else set down at the store they stand at, else the
  nearest store - never the town hall (since 2026-11-30, the owner's: what a store pulled down
  held went into the hall when the others were full, and stayed). `put_whole(from, c, n)` does
  the same for what is set down without a carrier (a wagon's food, logs felled at the hall, a
  store pulled down); with no store but the hall, the load is lost.
- `Npc::take_up` / `take_load` are the only ways a load is taken in hand: what was held of
  another good goes to `Npc::spill`, which `step_npcs` puts into the stores after the
  villager's turn. Never assign `cargo` and `carry` directly.
- `release` (every way a villager is removed: death, enlisting) puts the load and a store's
  cart into the stores.
- `pull_down` moves a store's goods to the other stores unless it burnt (`burning > 0`) or was
  smashed (`progress == 0`): then they are tallied as used.
- `can_process` and the gatherers' gates in `has_work` ask `count(to) < capacity(to)`.
- Spoiled meat and fish are tallied gained and used, and summed in `Game::spoiled`.

The villagers' own reckoning (`edible`, `stock` in `plan`, `lean_days`, hauling) still goes by
the stores. `tests/audit.rs` keeps the books tick by tick (VANISHED): what left the stores, the
makers and the carriers without being tallied as used or handed to a user.

**Lists by kind (2026-11-22).** `Game::kinds` lists the built buildings of each `Kind`, and
`Game::roomy` the built stores: made anew in `take_stock` every tick and added to in `finish`, so
they are right in the middle of a tick too. `Game::built_of(kind)` reads a list, checking each
entry still stands (one taken down since is passed over) - in no set order, so only for sums,
counts and "is there any". What asks after every garrison, smith, brewery or store each tick
(`arm_wants`, `arming`, `carpentry_but`, `capacity`) reads these, not every building. After a
load the lists are not made till the first tick (`kinds_ready`): until then, and with the speed
tests' switch (`Game::plain`, `PLAIN_KINDS`), every building is looked at. The same lists answer where a good waits at its maker (`producer_with`, `nearest_source`: the six kinds in `PRODUCERS`; the crystal mine is a workshop since 2026-12-02). `Kind::store_room` is a
table made of `store_room_plain`, the rules, the first time a kind is asked after.

Every store (`Kind::is_store`: barns, storage yards, logistics centers, the soldiers' stores) holds its
own goods (`Building::goods`), up to its `Building::room` of each: its kind's `Kind::store_room` (a barn
what `config::barn_takes` lists - food and its makings, hay and barrels; a yard whatever a barn does
not, `yard_takes`; the town hall nothing), none of what the player has barred there
(`Building::barred`), and for food, meat, fish and ale more for the barrels it holds. A yard's or barn's
room depends on what it already holds (since 2026-11-21): `Kind::holds` is its total - `YARD_HOLDS` or
`BARN_HOLDS` - one to an item, and a good's room is that less what the others take (`Building::held`);
carts and horse carts are outside it, in `CART_SLOTS`. Its card's CAPACITY is `held` against `holds`.
The squares are only for the eye: wood, stone, coal and ore (`YARD_BULKY`) drawn in whole squares, the
rest in crates. The yard's floor is `M_YARD`, edged all round, its gate too, by planks laid flat two
pixels deep (`M_PLANK`: two shades and the joint between boards, `Building::yard_plank`; since
2026-12-06, the owner's - a one-pixel low rail `M_RAIL` with a gate gap in front till then); all are
`world::floor`: stood on (`open_px`), and in the cost grid `COST_YARD` rather than blocked, so
a path never crosses one but a walk can end in it; its door is its middle, reached from any side. (The
rail is stepped over: a ring of building pixels would block the 4 px cells along it and change ways
round the hall's yards.) A barn and a yard are placed with the hall (`Game::found_hall_stores`; two
yards until 2026-11-29), and the settlers' goods go to the nearest store that keeps them
(`Game::put_near`). The hall itself has no room since 2026-11-29: it is still a store
(`Kind::is_store`), but takes nothing in, not even over its room (`over_store`, since 2026-11-30; till
then `put_whole`'s last resort), and `Game::set_stock` - scripted set-ups only - keeps a barn's goods
there as it did when the hall stored them (a set-up's thousands of food would fill the one barn). The
counters on `Game` (`Game::stock`) are the village's totals and always equal the sum over the stores;
`Game::capacity` is the sum of their room, adding up every building, so the hot paths use `Game::rooms`,
worked out once a tick by `take_stock`. A store's site holds only what it is built of and is not
counted; `finish` counts what is left of that once it stands, and `bulldoze` takes from the counters
only what a built store (or the hall) held - before 2026-11-19 the leftovers were never counted and
taking them out ran the wood counter below nought (`tests/sim.rs`:
`a_finished_store_counts_its_leftover_wood`). Arms and armour made go first to the nearest garrison
gathering them with room (`nearest_store`), and a garrison draws its kit from any store holding a load
(`plan_hauls`). `horses_wanted` counts the horses the mines, masons, fire brigades and horse carts still
want, and the places still to fill in a garrison's mounted companies (`Game::raider_horses`);
`Game::lead_horses` sends them every morning, garrisons last. (The war stable's riders were dropped with
it on 2026-11-26; raiders came back at the garrison 2026-12-16.) A raider (`Arm::Raider`, `mounted()`)
takes the garrison's horse on enlisting (`b.horses`) and gives it back on being let go; its
`horse_fed` is set daily in `keep_soldiers` from a hay taken from the camp's kitchen tent or the town,
and sets `Soldier::speed`. A mounted company's step goes first through `ride_charge` (in
`step_companies`): within `CHARGE_FROM` of its target it stands `CHARGE_REST` ticks, then sets
`Company::charge`, a point past the deepest of the dead in a corridor its front's width ahead,
standable (`open_walk`), and moves its anchor straight at it at `CHARGE_PACE`, the riders following
their slots; at the point (or after `CHARGE_TICKS`) it rests and faces back. `fight` hands a mounted
soldier to `ride`: charging, every one of the dead within `CHARGE_REACH` of the segment it rode this
tick, not in its `rode` list for this `pass`, takes `CHARGE_HIT` (up to `CHARGE_MOST`); otherwise a
sword in reach or a weak arrow. `Soldier::gallop` (not saved) makes the dead's blows miss half the
time (`dead::strike`). With no point found the company is `hemmed` and its riders fight on foot. `issue_swords` (daily, in `keep_soldiers`) hands
each swordless bowman one from their garrison. `take_stock` also lists the pickups: buildings with a
full load lying (output, yard, felled logs) that a store has room for (at an arms smith, any of its
output, and any of a stack on the ground: `npc::fetch_least`). A load with nowhere to go stays off the
list - a full town's every house with logs from its clearing, on the list, made each errand look at
thousands of them (2026-11-18: a 10,000-villager bench went from 2 ms a tick to 250 ms and back). Every
change to a store goes through `put` and `take` at that store. Taken from a store at a distance is a soldier's meal where their own store has none
(`war::from_town`). Tools wear where they are used
(`npc::wear_tools`, counted in `Building::tool_wear` per worker-tick at work, one gone per TOOL_LIFE
work-days a tool in use). A building that uses goods keeps a supply in its own `Building::goods`
(`haul::supplies`: fire pits, alehouses, workshops, masons, farms, mines, horse farms and fire brigades,
building sites - their `Kind::build_costs`, `building::BUILD_GOODS` goods: wood, stone, bricks, iron
ingots, cannons, rune stones and crystals, and `haul::trades` lists for a site whichever of them its
kind takes, each used a unit at a time as the work goes (`npc::due_next`, `can_build`), the bricks
counted into the brick kiln's `tiles_wanted` - and tools wherever they quicken the work
(`Kind::tool_boost`), TOOLS_PER_JOB a place: urgent below one a place, weighed TOOL_HAUL_WEIGHT in
`haul_worth`, and a hauler picks up no more than the room left), which `plan_hauls` tops up from the
nearest store and haulers set down there (`Kind::fetches` workshops, `building::FETCHERS`: a day's
worth, `Building::day_units`, both of the main input, `Game::input_target`, and of the supplies; haulers
top them up at a quarter, `FILL_HAUL_WEIGHT` in `haul_worth` unless urgent; the crew at half -
`running_low` at the end of a batch, the `input_short`/`supply_short` checks in `decide` - taking the
workshop's own hand cart, `take_own_cart`, parked again by `park_mine_cart` as a forester's is,
`cart_away` while out; a pick-up never takes more than `room_at` - for a building site too, what it
still takes less what lies on it (since 2026-11-27: a carrier took a full ten stone to a fire pit
wanting five, and the five over lay on it, out of the count); finished goods leave only while
`room_somewhere`; the carpenter's counts a cart for each such workshop, `carpentry_but`); it is used
with `Game::take_here` (a store's own stock, or that supply). Goods outside the stores - a supply, a
market's stalls, a house's pantry, a load in hand - are not in the village's totals. Wood felled at a
building lies in `Building::felled` until fetched like a mine's output.

Villagers go to the nearest store that serves what they need (`nearest_store` with a `Need`): room
for what they carry, something to eat, fuel, or clothes. Mines, mills and bakeries keep their output in
`Building::stored`; idle villagers claim one slot's worth as an errand, fetch it and carry it to a
store. A crew with nothing to do claims its own workplace's slots before any other work but a starred
site, the soldiers' loads and arms, an upgrade's materials and the stores' targets (`claim_errand`).
Errands and building sites share the same claim mechanism.

## Fishing boats

A dock's deck and pier are `C_BRIDGE` with `C_RAIL` edges, so they are walked on. A fisher walks
out to `Pose::pier_spot` (`State::ToPier`), and is in `State::Work` while out in the boat:
`Npc::work` counts the ticks out, `Npc::timer` those left rowing back, and `Npc::tx/ty` hold the
water the boat set out for (the dock's `fishing_at` at that moment), so the row is fixed for the
trip. In winter no boat goes out: they fish through the ice at the pier's end. Ashore, they walk
back to the door. Each fisher's boat is theirs by their order among the dock's fishers
(`Game::boat_of`). The boats are drawn from these (`boats_pass`).

## Nothing teleports

A standing rule (2026-11-17): no position is set to somewhere the thing has not travelled to.
`tests/sim.rs` `nobody_teleports` runs a village with a dock, a farm and a mine through two
summer days and fails on any villager moving more than 6 px in a tick; `companies_put_down_the_dead`
does the same for soldiers seen in the open, and `horse_farms_deliver_horses_to_mines` for horses
on their way; `goods_are_carried_to_where_they_are_used` that a fire pit and a site get nothing
with nobody to carry. Appearing at a building's door when coming out of it, and starting at the map's
edge, are the allowed exceptions.

## Talk and bubbles

`Game::socialize` runs every 20 ticks by day: villagers who are about (walking to work, a store,
a fire or home; loitering; or farming) go into a hash map by 8-pixel cell, and when a second lands
in an occupied cell the two - one time in `CHAT_ODDS` - go into `State::Chat` until
`Npc::chat_until`, each remembering what to go back to (`Npc::back`) and where the other stands
(`Npc::look`, which the figure is turned toward). Paths are kept, so walkers simply go on.
The bubbles are drawing only (`render/bubbles.rs`): the icon follows from the villager's needs
and trade and a hash, so nothing about them is simulated or saved. They are drawn after the
night's darkness so they stay readable.

Seats are `Pose::seats()`: places in a building's own coordinates, each with the point one is
turned toward there (`Kind::seats()` a fire pit's benches and, by `Kind::bench()`, a workplace's
bench; an alehouse's by its shape, `Pose::alehouse_yard`: `ALEHOUSE_TABLES` before it and
`ALEHOUSE_SIDE_TABLES` down the side `Pose::alehouse_side` names - the one its tower, wing or
lean-to is not on - with their lanterns, 24 seats since 2026-12-02; `Pose::owns` keeps that
yard and `Pose::reach_all` reaches `ALEHOUSE_REACH` for it). `pick_loiter_spot` hands them out in turn
(`Building::seat_next`) and sets `Npc::look`; `takes_break` sends a worker to the bench in
`State::Rest` until `Npc::chat_until`. The benches, tables and lanterns themselves are yard
things, so walkers go round them - which is why a seat is the open pixel beside its bench.

`Npc::build` notes a finished building in `Game::cheers` (the villagers are out of `Game::npcs`
while they are stepped); `Game::celebrate` handles it at the start of the next tick: it sets
`Building::raised` (a new house's first tenant carries a bundle in for `FLAG_TICKS`) and puts those near into
`State::Cheer`, which ends like a talk. `Game::site_at_work` finds a site being built near a
point, for the watchers (`watch_site`) and the children's gangs (`pick_play_spot`).
`Npc::bundle` is set by `assign` and cleared on the porch.

Each villager's hours are shifted by `Npc::stagger`, from `-T_EARLY` to `1 - T_EARLY` of
`T_STAGGER`. The night begins at `Npc::bedtime` instead: the same spread, but hashed from the
villager's fire pit and one of three bands, so a fire's people leave together. An inn-goer
(`Game::inn_goer`: a third of the grown-ups whose house has an inn, each evening another) keeps their
evening `INN_LATE` longer (2026-11-24), on past midnight if it falls so - the "before waking is
night" rule gives way to it; `Game::evening_end` says when, and `step_npc` asks `inn_goer` only
inside that window.

## Groups on the road

Newcomers are set down by `Game::spawn_group` (travellers too, till 2026-12-02), which gives each member the group's
number (`Npc::party`) and, for `WAGON_GROUP` (6) settlers or more, marks the first as driving the wagon
(`Npc::wagon`; drawn behind them with its horse, unloaded when they arrive). `gather_settlers`
sets `Game::settlers_due` each morning and `immigrate` sends all of them together, one group a day;
those held off by the player's population lock do not wait for another day.
A walker in `State::Arrive` or `State::Leave` who is far from the hall after dark - by the sun,
not by the villager's own staggered hours, so a group stops in the same tick - goes into
`State::Camp`, joining the group's `Camp` in `Game::camps` or starting one, and remembers what
to go back to (`Npc::back`). The path is kept, so in the morning they simply walk on.
In the hour before dark (`CAMP_LOOK`), on their turn, members call `look_for_camp`: along their
own path ahead (every third point, out to `CAMP_LOOK_REACH`), on the road and 20 and `CAMP_ASIDE`
px either side, walkable straight from the road, a spot is scored by `trees_on` (crown pixels in
`CAMP_ROOM`, every other pixel); the first with none becomes the group's `Camp` (`people` 0, not
drawn till someone is in it), and each stops on coming within `CAMP_STOP` of it. At dark
`make_camp` joins the group's camp within `CAMP_STOP` (`party_camp`), else another group's
(`join_camp`, below), else starts one where they are, at the spot with fewest trees within `CAMP_ASIDE` (`camp::ROUND`, no sin or cos) - so
nobody drifts far to a camp (2026-11-18: the first version kept the best spot seen anywhere
within 150 px of the search, behind or aside, and members drifted up to 360 px to it in a straight
line, a rider gliding over the forest). `fell_for_camp` sets grown-ups on foot (not a rider) felling
the nearest crown on the ground (`fell`, no sapling) while more than `CAMP_TREES_LEFT` stands,
the wood counted in `Camp::logs`; `break_camp` leaves what the fire did not take as a
`remember::Logs` in `Game::logs_lying` (drawn as a stack, pruned after `LOGS_DAYS`). A chosen
spot nobody came to is forgotten by day.
`Npc::on_the_way` covers both walking in and camped on the way in, for the head counts.

**Groups camp together** (2026-11-18, `CAMP_JOIN` 140 px, twenty minutes' walk). `Now::road`
lists those of groups on the road far enough from the town to camp. It is gathered before the
step, because `Game::npcs` is taken out while villagers step. `group_ahead` is true when a member
of another group is within `CAMP_JOIN` and further from the map's edge (`edge_room`). Such a
group skips its own `look_for_camp` at dusk, and at dark `make_camp` waits (they walk on) until
that group has camped. `join_camp` runs first in `look_for_camp` and before a new camp in
`make_camp`. It takes the nearest other group's camp within `CAMP_JOIN` that is further from the
edge and walkable straight, unless the group has camped already, and adds the group to
`Camp::guests` (three slots). `party_camp` matches guests too, so felling, the shared `people`
count and `break_camp` work unchanged. In camp, those more than `CAMP_ROOM` from their place by
the fire walk to it at `NPC_SPEED`.

**The tree map** (`World::trees`, 2026-11-19): every tree, at most one to each `TREE_CELL` (5 px)
square - the forests are grown one to a square on a jittered grid - packed in two bytes
(`world::Tree`: the pixel its crown is round within the square, the crown in `TREE_R_STEP` steps,
the kind, the state). `World::plant` puts a tree in its square and draws its crown; the canopy layer
is drawn from the trees and stays what everything else reads. `World::fell_tree` clears exactly
that crown and draws the standing trees about it again over the gap, in their order (the later on
top), only within that round and only on open ground (not over buildings, fields, water or
paths); `tree_at_point` finds the tree whose crown shows at an axe's point. A tree is standing
while its crown's middle still has canopy: one built over, burnt or cleared some other way is gone
whatever the map says. Saplings go into their square (none where a tree stands); a forester's hut
notes a felled tree's middle, and its foresters plant there first. The map is made again from the
seed on loading; `tree_edits` (only once the map is made, `tree_record`) keeps every square
changed since and is laid back on. About 2 bytes for every 25 px (21 MB on a 16384 map; 0.3 s of
its 23 s to make). A crown with no tree in the map (`World::plant` was not used) is felled as
before, a round of pixels.

**Felled trees** (2026-11-19): `TreeState::Felled`, with the way it fell in the two top bits
(`Tree::fall`), is a tree lying on the ground, crown cleared. `Game::fell_to_ground` fells a tree
of the map that way (the way with the fewest crowns where the trunk will lie, on a tie away from
the feller); the feller goes from `State::Chop` to `State::Buck` at the stump for another
`fell_ticks`, then takes `Tree::wood()` and the square is emptied. `World::trunks`
lists the squares lying, so `find_tree` finds one left lying (before standing trees, in the hut's own
felling: within `TRUNK_OWN`, or little farther than the nearest standing tree) and the renderer draws
them (`render/life.rs`, only on open ground with no crown over it) without a search; `World::trunk` is a
lying tree not built over or sown since, and `new_day` drops the others. `fell` (camps, tent cities)
still takes a tree away at once (`fell_tree(cell, None)`).

**A fishery is no way over** (2026-11-24): `Pose::far_bank` floods the land about the deck's root from where the dock stands, in the square the deck can reach; what is not joined is the far bank, and `shore_deck` lays no plank within `DECK_FAR_CLEAR` of it. `can_place` wants water on `DECK_FAR_CLEAR` past the pier's end, all across it.

**A fishery's deck** (`Pose::shore_deck`, 2026-11-18): when a `Kind::Dock` is finished, `finish`
lays planks over open water along the edge: from the edge pixels within 6 px of where the pier
meets the water (both sides of the pier, which parts the edge), a breadth-first walk along edge
water (touching land, diagonals too) out to `DECK_REACH` steps, then one more plank and a rail
(`C_BRIDGE`, `C_RAIL`) outward but never onto an edge pixel - the far bank of a narrow river
stays open. The pixels and their cover are kept in `Building::deck`; `stamp_deck` lays them (or
lifts those still lying, from `bulldoze`) and rebuilds the nav cells over them. The fixed deck part
is now a landing as wide as the pier. `fit_dock` (settle.rs) turns a fishery to the water - the
pier out the way with the most water, wide enough to fish, among the eight - for the villagers'
`found_dock`, with the layout that fits (`fit_layout`); the player turns his by hand as any other
building (since 2026-11-26) and it keeps the first layout. It shows as FISHERY; the code
keeps `Kind::Dock`.

**Kept ground** (`Pose::owns`, `Kind::keeps_ground`): what a building keeps clear beyond its footprint -
an alehouse's yard, a sheep, pig or horse farm's pen and the lane to its gate. `Pose::reach_all` is its
reach to the far side of it, for `rebuild_nav_around` and `can_place`. `can_place` refuses any footprint
on another's kept ground, and a keeper whose own ground is built on or on another's kept ground (since
2026-11-22: no pen on a pen).

**Tent cities** (`sim/tents.rs`): `Game::tent_cities`, each a centre, its `CampFire` once laid and
`CAMP_RING` places (`Place`: the tent once pitched, sleepers, the last night slept, by
`npc::night_of`). A homeless villager's `Npc::tent` is city * `CAMP_RING` + place. At night
`decide` asks `tent_for` (a tent with room, else a pitchable place, else `found_tent_city`, sought
once a night - `Game::no_tent_ground`), routes to the place's door from the hub they stand at
(`route_door`, as `route_home`) in `State::ToTent`, and on arrival `turn_in_tent` pitches the
tent with `place_built` if it is not standing, lays the fire, records the night: `State::Tent`,
not drawn, counted sheltered from the cold. `keep_tent_cities` at noon bulldozes tents not slept
in last night, recounts sleepers from the villagers (dropping those with a home), and takes down
an empty city's fire. A city goes beyond the furthest home within 45 degrees of its way out
from the hall (`TENT_CITY_FROM`, `TENT_CITY_CLEAR`), off farm land (`FIELD_RADIUS_MAX`). Tents
and camp fires are not hubs (`Kind::is_hub`): nobody routes to them by a field, and dozens of
fields refreshed in turn made the tests three times slower.

## Hauling (`sim/haul.rs`)

Every store has a `Flow` for every good: `policy` is what the player set (`Auto` by default,
changed by `Command::Flow`), `flow` what it comes to (`Pull`, `Empty` or `Keep`). `plan_flows`
resolves `Auto` from `trades(building)`, the goods a building uses and makes: each building marks
the nearest store that keeps a good (the nearest of each kind of store is found in one pass over
the stores), and a store pulls what anyone near uses, else empties what anyone near makes, else
keeps. It runs when the count of built buildings or of sites has changed, when a policy is set,
and every `FLOW_TICKS`. The policy of a store with targets (`Kind::has_targets`: a yard, a barn, an
armory, an arrow supply, an explosive storage) is always `Auto` (since 2026-12-03; one set in an
older save is let go): the player sets `Building::barred` and `Building::targets` there.

`Building::gives(to, good)` is the one rule of the targets: what a store may give up to a building
of kind `to` - all it holds, but to a yard or barn, and from one soldiers' store to another, only
what is over its own target. `plan_hauls`
goes by it for every load between stores, and `Npc`s again when they pick one up (`store_load`: a
cart takes more than the load planned), which also stops at the target being filled, in whole
loads. Loads by the player's hand are marked `Haul::asked` (up to a target, or an unticked good
out): `claim_errand` takes one last of all real work, in place of a load that only evens the
stores out - or before most other work once `Game::since_asked` errands have gone by without one
(`TARGET_TRIPS`).

Every 20 ticks `plan_hauls` lists the loads to move (`Game::hauls`, a `Haul` each: from, to, good,
loads, urgent) by the rules in `gameplay.md`. It counts what is already on its way to a place
(`Npc::drop` set) and what someone has set out to fetch from a store (`Npc::site` with nothing
carried yet), so a load is not promised twice. `claim_errand` hands whoever is free the haul worth
most to them (`haul_worth`, below) and takes its loads off its count. A logistics hauler is never handed
a site to build; while `Game::haulers_free` (recounted with `fellers` every 20 ticks, less one for each
hauler handed a load) is above 0, nobody else is handed a haul or a pickup, so the jobless build, fell or
forage. A logistics center has `LOGISTICS_STAFF` places in the work order and up to `LOGISTICS_TEMPS`
for temps (`Npc::temp`): `plan_logistics` (in `assign`, before the let-go) sets each center's
`wanted` to its staff and its share of half of those without work (temps counted in, first
built first). `assign` counts each center's staff and temps; staff places go in the work-order
lists, temp places in `temp_room`, which only the jobless (the homeless among them, who may take any
place but a center's staff place) are offered after finding no other work. A temp looks for work as the jobless do
(any rank, `below` the whole list); the let-go sorts temps first. `reserves`, `recruit_from` and
the founding of workplaces count temps as free hands. One of the jobless hired while building or
clearing a site leaves it (`builders` less one), and `claim_errand` never keeps a hauler on a
site to build. `assign` lets the homeless take any place (logistics only before 2026-11-19),
looking from where they stand. Starred sites come first (`Game::starred`, set by
`Command::Star`, kept in the order starred, dropped in `finish` and on removal; a wall's or a
moat's piece - `Game::line_with`, a section or a gatehouse - stars or unstars every piece of its
line still going up together, since 2026-11-27; `Command::StarKind`, ctrl+click on the star,
every site of its kind the same way - `star_all`, since 2026-11-30): `star_errand`
gives the first one with room for a builder and something to build with, else the nearest haul
into it; `claim_errand` takes that before keeping an errand on any unstarred site, and `build`
gives up an unstarred site while one calls. `plan_hauls` tops a starred site's supply up to full,
urgently. The carrier fetches at `site`, carries to `drop` - a store,
where the load is put without counting as made again; a workshop, where it goes into
`Building::input`; or a minded market, where it goes on the stalls (`Building::goods`). Markets
have no carters of their own any more.

A hauler's cart is `Npc::cart` (0 none, 1 hand cart, 2 horse cart); `Npc::capacity` is what they
carry. `take_cart` takes one at the source store as a load is fetched (a horse cart only while
`horse_free`: one stands there with a horse there fed today, and `Game::horse_carts_out` is under
`Game::spare_horses`, the spare horses fed that morning by `feed_horses` or later by `feed_late`), and
`return_cart` puts it into the store where the load is delivered - or, for a logistics hauler, at
the end of the day into its own center while that has room (`shed_room`; at night wherever it
is). A logistics hauler with no cart goes for one to `cart_for`: its center while it holds one it can
take (a hand cart, or a horse cart with a horse there fed today), else the nearest store with a
hand cart; away from the center `take_cart` is told not to take a
horse cart. At its center by day with an empty hand cart, `decide` trades it (`return_cart`, then
`take_cart`) for a horse cart while `horse_free` (since 2026-11-29). While a cart is out it is in no store: `carts_out` holds it, and the
carpenter counts it as made. The cart and load of a villager who dies go into the stores
(`Game::release`). A claimed haul gives up as
many loads as the cart carries.

**A carpenter's order** (2026-11-21). `Building::orders` holds how many more of each of
`sim::CARPENTRY` (barrels, carts, horse carts) the player ordered (`Command::MakeOrder`, from the
card's `Row::Order`; a typed figure is `Session::typing` with kind `ui::ORDER_TYPING`. Tab in a typed
figure (`Input::typed` carries it as '\t', since 2026-12-06) sets it as Enter does and types the
next field of its kind, Shift and Tab the one before, round: `Session::fields` lists them in that
order (the statistics' `Card::fields`, a store's list down its left column, then its right; a
workshop's orders; the cap alone), taken before the figure is set, as a good set to nothing may
leave the statistics. `Session::reveal` then scrolls the card or the statistics to it
(`Card::typing_span`, `into_view`). The debug tools' wave figures (F8) go along their row; `-` and `+` step
one, ten with Shift, a hundred with Ctrl, all the way with both: `Session::step` - a company's hire size
5, 10, 25 or all, a card's workers one or all).
`Game::carpentry_at` gives what a carpenter's makes next: the first ordered good after
`Building::making` that the stores have room for, else `carpentry_but` (the town's wants, less
what is switched off). `recipe_of`, `has_work` and `process` all ask it. A finished batch counts
its order down by what it gave. As the benches hold one good (`stored`, of `making`), `process`
treats an order's next good as unwanted work while the benches still hold another: the worker
carries that off first, so goods come one of each in turn and none beyond the order.
Since 2026-11-21 the weaponsmith's and fletcher's take orders too, and the woodwright's:
`sim::order_goods(kind)` lists what can be ordered at each kind (`CARPENTRY`, `WEAPONRY`, `FLETCHING`,
`WOODWORK`; `Building::orders` by the same places, four long), `Game::ordered_next` picks the next
ordered good (skipping one without its metal, leather or rune stone, `metal_for`), and `Game::smithing_at` is the smiths'
`carpentry_at` (else `armament_of`). `Game::plan_places` gives a workshop with an order it can make all
its places.

A search field is `card::Row::Find` (2026-12-06): the statistics' first row and the last row above
a pinned barn's or yard's list, its text `Session::find` (0 the statistics', 1 the list's), the
one with the keys `Session::finding` - set by a click on it (`Card::find_at`) or Ctrl+F, which
`app.rs` passes as `'\u{6}'` in `Input::typed` beside the letters typed (none with Ctrl held).
`stats_card` and `store_card` leave out the goods `card::found` does not pass, so `Card::fields`
(Tab) and the hits follow by themselves; the row carries the width its card keeps. The keys are
taken at the top of `Session::frame`: while `finding` is set the text is typed there and the
rest of the frame reads an input without keys, typed characters, pan, turn, zoom and status.

**Stores against what they serve, lodges in hamlets** (`settle.rs`, 2026-12-01,
[town-layout-study.md](town-layout-study.md)). `best_scored` builds a storage yard tight too
(`snug`; it was left loose); `found_warehouse` snugs each spot it looks at. In both a store's
spot with no neighbour to snug against counts `STORE_ALONE` less. `found_lodge` counts a spot
with another outlying trade (a lodge, mine, charcoal burner, barn or yard) within `HAMLET_REACH`
`HAMLET_WORTH` more, snugged against it while no home is within `LODGE_FROM_HOMES` - the
forest threshold (a quarter of the ring wooded) still asked of the forest alone.
Since 2026-12-01 the black powder maker, cannon maker and bomb forge take orders too
(`order_goods`: powder, cannons, `SHELLS` - fire shells, and thunder shells with `MAGIC`; the
card's switchable products, `card::products`, are the same list). `Game::powder_next` is their
`carpentry_at`: `ordered_next`, else what the town wants of what is not switched off - its own
good while not `stocked_up`, at a bomb forge the old shell choice. `process` (has work, unwanted
work on the benches), `recipe_of` (the bomb forge's shell) and `why` (NotWanted) all ask it.

## Warmth

A building's warmth is written into the `wear` layer under its footprint — a layer that is
otherwise unused there. The renderer reads it per pixel: a warm roof sheds snow, and the embers
of a fire pit with no wood are drawn as ash. No separate layer or per-pixel building lookup is
needed.

Fences and bridges are cover values below `C_BUILDING`. A cell with any fence pixel is blocked
(`nav::scan_cell`); since the pathfinder never cuts corners, a one-pixel fence seals what it
encloses. A cell with any bridge pixel costs `COST_BRIDGE`, whatever water lies beneath: as a
road, one more than `COST_ROAD`, since a bridge's cell is told by its cost (`cell_cost` takes no
wear off it; a const assert keeps it apart from every other ground's). Ten times grass until
2026-12-06: a bridge was taken only where the water had to be crossed, and never over a stream,
whose wading cost less.

**Bridges** (since 2026-12-06, `dokumentation/grand-bridges-plan.md`): dragged, a bridge is a
`Draft` as a wall is (`ui.rs`, `Tool::Build(Kind::Bridge)`): two points, its end markers, laid
by `Game::bridge_across(a, b)` - from `a`'s pixel's middle along the line to `b`'s, the first
and the last `t` where water (`is_water`, or a stream's `G_DITCH`) lies anywhere across the
deck's width, on past an end in the water to its bank, then `BRIDGE_ONTO_LAND` onto each bank;
its door at `a`'s end unless only `b`'s is reached (`Game::far`). Let go, the markers move onto
the ends it snapped to (`bridge_ends`, a pixel in from each, so drawn again from them it lies
the same). `lay` places it (`Command::Place`); the window is the wall's (`wall_sum`, no stone).
The village's own (`found_bridge`) are laid by it too. `Pose::build_costs` and
`Pose::build_work` are a kind's, but a bridge's by its length (`Pose::long`): everything with a
building reads them, not `Kind`'s (which keep the shortest bridge's, for the menu).
Its footprint is `BRIDGE_OUT` (2) wider each side than its deck and rails
(`BRIDGE_HALF_WIDE`, 8.5: 17 px; 12.5 for an afternoon - a save keeps the width its bridges were
laid at, and loaded at another `save` takes up what lies past the footprint out to
`BRIDGE_WIDEST` and lays each bridge anew): `Pose::bridge_material` gives the deck `C_BRIDGE`, the rails `C_RAIL` with a
post (`M_STAKE`) every fourth pixel on their outer side, a tall post 4 by 3 at each corner with
an `M_LANTERN` on it (`bridge_lanterns`, which `render::light` lights at night), a pier's head
every `BRIDGE_PIERS` px beyond the rails - which `stamp` lays only on water - and `C_NONE`
elsewhere beyond them, the water left as it is. The posts and piers are building pixels: they
stand up and cast shadows, and the nav counts them as such (never enough in a cell to shut it).
Painted, the bridge's strip is laid over its deck and rails, `2 * BRIDGE_HALF_WIDE` across (17
till 2026-12-06), and the posts, piers and lanterns show through it as the frame's.
A bridge is upgradable (`Kind::upgradable`): `Pose::upgrade_cost` and `Pose::upgrade_work` are
its kind's (`Kind::upgrade_cost`, `UPGRADE_WORK`), but a bridge's by its length, and every
reader of an upgrade goes through the pose. `apply_upgrade` sets its style to `STONE_BRIDGE`
and stamps it anew: `bridge_material` then gives the deck flagstones (`M_DECK_STONE` and its
two shades after, `world::stone_deck`), the rails, end posts and piers `M_STONE` and
`M_MORTAR`. A stone deck is a building material but a floor (`floor`) and a bridge's
(`is_bridge`): the nav counts it as bridge, `World::pace_at` gives it `PAVED_PACE`, and the
dead's `walled` lets them over it. Painted, a stone bridge has no strip: it is the frame's.
A stone quarry's upgrade takes its stone from the quarry alone (since 2026-12-16):
`Building::stone_for_upgrade` gives the place of stone in its cost and how much is still wanting
while it is upgrading. `Game::upgrade` moves its yard's `stored` stone into `up_goods` at once;
`dig` puts each batch into `up_goods` first and the rest into `stored`; `haul::supplies` asks no
stone for it; `work_wanted` and `plan_places` keep its quarriers digging till it is filled, the
town's stock aside. Each unit put in is tallied as used (`Game::tally`), as a hauled load is.
A bridge may be placed over another: `can_place_over` takes the pixels of another bridge's
footprint as nothing in the way, its posts, piers and stone included.

Snow on open ground is decided per pixel in the renderer (`snow_lies`): three thresholds from
the palette - open land, beside a worn road, against a wall - blended by the heaviest wear and
any building found on two small rings of samples around the pixel.

## Weather

`Clock::weather` is a pure function of the tick, like the wind: each day may have one shower
(`Clock::shower`, hashed from the day: start, end, thunder), and from it come how hard it rains,
how wet the ground is (drying over `DRY_DAYS`), how much cloud there is and whether a storm is
overhead. `Clock::flash` gives lightning: a strike in some of the `LIGHTNING_TICKS` buckets of a
storm, flickering for a dozen ticks. The simulation reads the weather only for the children (a
downpour sends them to their porch, wet ground to the puddles); the palette reads it for wet
ground and thatch, puddles, grey light, the flash and whether the washing is out.

## The mason (`sim/mason.rs`)

`claim_errand` asks `mason_errand` first for a mason; None falls through to what any free hand
does. `Game::hurt` lists the damaged buildings (`Building::hurt`), made anew by `take_stock`.
`plan_hauls` sends what they are mended with, and may take a site's goods from a mason's yard as
from a store; the yard is no store (`is_store`), so nobody else draws on it, but its four goods stay
in the count (`count_the_rest`). Mending material set down (`set_down_to_mend`) is tallied as used
and kept as ticks of work in `Building::mend`, which `npc::mend_work` uses up. `build_pace` gives a
mason with tools a whole extra tick of work on `MASON_TOOL_BOOST` of the ticks, so that costs and
stages fall due as ever. A mason's carts are counted in `Building::carts_out` (two, where a mine's
one is `cart_away`), taken by `take_mason_cart` and parked by `park_mine_cart`.

## Fire (`sim/fire.rs`)

`Clock::strike_tick` is the moment of the day's ground strike, if any: a pure function of the
day, like the weather (a storm, `LIGHTNING_ODDS`). `Game::lightning` checks it each tick and
calls `Game::strike_at`, which a scenario or test may also call: it sets the nearest building
alight (`set_alight`), or starts a `Wildfire` at the nearest tree, and remembers the strike in
`Game::strikes` for the bolt, and notes `Noise::Strike`, heard everywhere. On any other tick
where `Clock::flash` starts a flash (full bright now, not the tick before), `Game::lightning`
notes `Noise::Thunder`, also heard everywhere (`audio.rs` plays it `THUNDER_DB` quieter; takes
`thunder_1..3`, and `strike`). `Clock::flash` flashes at the strike, and the renderer brings the
bolt down on it. `spread_wildfires` (every `WILDFIRE_STEP` ticks) grows each fire's radius by
`WILDFIRE_PACE` till its `reach`, clearing the canopy in the ring it burned over
(`World::touch`, so the cost grid follows) and setting alight any building it reaches; burned
out fires stay in the list for their scorch, `SCORCH_DAYS`.

`call_fire_crews` (every 20 ticks) finds each burning building's line (`Game::fire_line`: the
nearest water's edge within `FIRE_WATER_REACH`, to the building's near side; a well's door too
till 2026-12-02),
and calls the nearest grown villagers within `FIRE_CALL` till the line has its places
(`BUCKET_SPACING`, `FIRE_CREW` at most). Each goes into `State::Fire` with the building in
`Npc::dest`, their place along the line in `Npc::work` and its point in `Npc::tx`, `Npc::ty`;
the walk there is a straight line if nothing is in the way, else by the way-field of a hub
near the fire (`route_to_line`). In place, each tick adds to the building's `quench`; at
`QUENCH_WORK` per pixel of its radius (more for water further off) `burning` is reset, and the
line breaks up. The charred roof pixels (`M_ASH`) stay.

**The fire brigade's fire wagon** (`Kind::FireBrigade`, no jobs; a horse to draw it). Before any line is
called, `call_fire_crews` tries `send_water_cart` for a fire nobody is at yet: the nearest built brigade
whose wagon is home (`Building::cart_away`, as a mine's own cart) and not sent for, however
far (since 2026-11-30, the owner's; within `BRIGADE_REACH` till then, which is now only how far
the villagers want their houses from one: `found_brigade`), and for its crew the `BRIGADE_CREW` (15)
villagers nearest its door (`fights_fires`, no cart in hand). They go into `State::Fire` with the fire in
`Npc::dest` and the brigade in `Npc::mine_cart` - no cart yet (`Npc::cart` 0) means "sent for it" - and
walk to the brigade's door (`route_hub`). There `fight_fire` hands the first of them the wagon (`cart` 2
with its horse, 1 pulled by hand; `cart_away` set, `carts_out` counted as for any own cart) and routes
to `cart_stand`: `BRIGADE_STAND` clear of the burning building, in the one of eight directions nearest the
brigade that is open ground; those after go on to the fire, round the wagon (`crew_spot`). In place, the
wagon adds `BRIGADE_PUMP` to `quench` each tick and each of the crew one, and while a wagon is at or coming
to a fire (`water_cart_at`) no line is called and the water counts as beside it. The fire out,
the driver's next `decide` takes the cart home by the rule for a workplace's own hand cart
(`cart_back`, `park_mine_cart`); one called off before taking it has `mine_cart` cleared at
the top of `decide`. The cart is drawn by `render::water_cart` - behind its puller in
`carts_pass`, and parked before the cistern while `cart_away` is false. The villagers found
brigades by `settle::found_brigade`.

`has_work` is false for a burning building and `Game::work` sends its people out of it
(`rethink`), so nothing is made there while it burns.

## What the village remembers (`sim/remember.rs`)

Every death pushes a `Body` where it happened (`Game::lay_out`: old age and cold at
midnight, hunger, the dead's blows, soldiers fallen or starved). Every one of them is also kept as a
`Lost` (its `Loss` cause, tick and place) in `Game::losses` by `Game::lose`, the last `LOSSES_KEPT`
(since 2026-11-26): the people's card in the top bar (`Session::top_card_of`) counts them by cause, a
click on its last line takes the view to each in turn, the latest first (`Session::loss_turn`),
`Session::draw_losses` draws a small skull over those of the last `LOSS_MARK_TICKS` (60),
`LOSS_MARK_RISE` (10) of the interface's pixels higher as they pass and fading over the second half
(`art::pic_faded`; none for old age; till 2026-11-29 a skull on a plate for a day, taken away by a
click), and a new one is told as a notice (`seen_loss`). The people figure and its daily change count
`Game::people` - villagers and soldiers. One who dies is laid out (`Game::lay_out`) as a `remember::Body`
in `Game::bodies` - where, and the tick - and lies there, drawn in a shroud (`render::life`), for
`BONES_TICKS`, dropped by `fade_bones` as the fallen are (since 2026-12-02, when the graveyard went: a
save's from before have no tick and are gone at once). Nobody buries them. A save's graves - the mound
pixels 107 and 108, not to be used again - are laid back as bare ground (`world::retired_cover`, in
`save::decode`).

**The bitten turn** (since 2026-12-07, [danger-plan.md](danger-plan.md)): a villager the dead
strike down is laid out by `Game::lay_bitten`, its `Body::bitten` set (false in an older save) -
but by `lay_out`, at rest, when a lair's dead struck (`dead::strike`'s `wild`, from
`step_skeleton`'s `lair`).
Every 60 ticks, before `fade_bones`, `Game::turn_bitten` takes each bitten body `BITE_TICKS` (300,
an hour) old: with a visible soldier within `BITE_GUARD` (100 px) it is laid to rest (`bitten`
false), else it is taken out of `bodies` and a plain `dead::Skeleton` pushed where it lay - no
raid's, no party's, no lair's: it goes for the living near and then the way to the hall, as any
straggler.

A destroyed skeleton (not a crow, not a bloated one) is pushed onto `Game::foes` (`Game::fall`)
as a `remember::Fallen` - where, and the tick it fell - and lies there, drawn as bones
(`render::life`), for `BONES_TICKS` (a day): `fade_bones` drops the older ones, and the
town's own dead, every 60 ticks
(since 2026-11-29, [siege-plan.md](siege-plan.md), C; a save's from before have no tick and
are gone at once). A necromancer's `conjure` looks over `bodies` and `foes` together (an
index past `bodies.len()` is a foe) meanwhile, as before. `fall` also stains the ground:
`Game::stains`, the square of `STAIN_SQUARE` px it fell in with the day (one stain to a
square, the day made new by the next to fall there - so a field of the fallen is as many
stains as its ground, however many fell), dropped by `remember` after `STAIN_DAYS`.
`clutter_pass` draws each as 96 dark points thick about the square's middle and thinning
past its edges, on bare ground only, fading with its age: nothing in the world's layers, the
walking grid or the saved chunks.

Bones and blood (`Game::remains`) are pushed where a skeleton is destroyed, a villager is struck
down or a soldier falls; burned buildings' poses go into `Game::ruins` before they are
bulldozed. Both are only drawn, and dropped after `REMAINS_DAYS` and `RUIN_DAYS`.

## Children at play

`Game::playing` tells what a child in `State::Play` is up to: its gang (`Game::gang`, hashed from
the patch its home is in), the gang's game for the spell (`Game::play_of`, by season, snow,
wet and wind; a spell is `PLAY_SPELL` of the gang's moves), and its place in the gang (0 to 5).
`pick_play_spot` turns the game into a target about the gang's meeting point: a place on a
turning ring, the far side from whoever is it, a point on the leader's winding way some steps
behind, a place in one of two lines (chores - kindling, gleaning, water - were taken out on
2026-12-02, the owner's). Kites go up only over a meadow
(`Game::meadow_at`: open ground sampled on the world's own 4 px grid, so the smaller disc a
child checks round itself inside a meadow is always found open too): `kite_spot` finds the
nearest with a clear line from the meeting point, the children stand within `KITE_SPREAD` of
its middle, and `playing` says Kites only while a child stands in the open (else Flock, on the
way). `KITE_GANGS` in a hundred gangs take kites up. Snowballs leave a snowman (`Game::snowmen`, cleared
at the thaw). The renderer asks `playing` too, for the balls, kites and splashes.

## The military: companies (`sim/war.rs`)

**Training** (`war.rs`, 2026-11-27). `Game::ground_of` (not saved) holds, by building index,
each garrison's training ground - the nearest built one within
`TRAIN_WALK_SECS` of its door by `Game::walk_secs` on the ground's own field, else NONE - made
again by `find_grounds` every `TRAIN_LOOK_TICKS` and whenever the building list's length changes.
In `step_soldiers` a soldier in `Duty::Garrison`, not in the yard, by day, their company not
formed, not `trained_up`, whose ground has fewer than `TRAIN_PLACES` on it or on the way
(counted at the start of the tick, by `Soldier::store`), steps out of the garrison's door onto
a way to the ground's door (`set_out`; no way, they stay in) in `Duty::Train`. There they walk
the way, then `stride` to `train_slot(k)` - `k` their place among those at that ground by id, as
the yard's drill places - drawn drilling (`drilling`), and add `1 / (drill day's ticks)` to
`trained` each tick at it. Evening, the dead near, the company gone, the ground gone or no longer
`ground_of` their garrison: `route_soldier` home. A company formed (`call_out`, or the next tick)
takes them from where they are (`Duty::Line`). `Soldier::drill` is `TRAIN_MOST` x
`trained / TRAIN_DAYS` (to 1): `fights_harder` adds it to what they hit for, and `dead.rs`
`strike` turns a blow aside with a chance of drill / (1 + drill).

Fighting trains too (since 2026-12-06): `Game::drill_tick` is a tick of drill as training, and
`Soldier::train_for(ticks, drill_tick)` adds that many ticks' worth, to `TRAIN_DAYS`. In
`step_soldiers`, every `FIGHT_LOOK` ticks (staggered by id), a soldier who is `visible` and not
`trained_up` gets `FIGHT_LOOK` ticks' worth if they struck or shot within `FIGHT_WITHIN` ticks
(`Soldier::fought`), else `NEAR_TRAIN` of it if `dead_near` within `NEAR_FIGHT`. A kill adds
`KILL_TRAIN_TICKS`: `strike_dead` says whether the blow felled; a blade's in `fight`, an arrow's
in `fly_arrows` to the soldier in `Arrow::by` (set in `loose`; None for tower villagers and
guards, ballistas, cannon and mortar shells, and villagers' arrows; a save's arrows read None).

Soldiers (`war::Soldier`, in `Game::soldiers`) are no longer villagers. Each belongs to a
`war::Company` (`Soldier::company`, the company's id; `NO_COMPANY` for one going home to be let
go) and to a garrison building (`Soldier::garrison`: where they live, eat and draw arrows and
kit). `Game::companies` keeps the companies in the order they were raised; ids come from
`Game::next_company`, names from a count per arm (`Game::numbers`).

A company holds:
- `home`, `arm`, `size`: the garrison it was raised in, its arm, and how many it was raised to. A
  company below its `size` takes recruits (`Company::short`; since 2026-11-24 a replacement comes
  when one dies, without `Command::Rehire`). `Game::recruit` (every `ENLIST_TICKS`) gives each
  garrison as many as its companies are short (`enlist`), each for the first short one whose kit is
  there. A company is of at most `GARRISON_SIZE` (60), however many the garrison has out; a tower's
  or a machine's crew of what it holds (`war::holds`, `Game::room_in`).
- `members`, the front line first (`Game::enrol` keeps that order; `front` is recounted every
  tick); a soldier's place in the formation is their index (`Game::place_in`: ranks of
  `Company::rank`, `COMPANY_RANK` to begin with, set by `Command::Form`).
- `order` (`Hold`, `Guard`, `Attack`), `out` and `post`: out, the company stands at its post
  under its order; not out, it lives in its garrisons. `marching`: on its way where the player sent
  it, turning aside for none of the dead till struck (`struck`: then it fights back for
  FIGHT_BACK_TICKS); its field is made over the land as explored, the unseen taken as open
  (`Game::wade_known`; `dark`: made again after each look round, `EXPLORE_TICKS`), and where that
  field holds it and finds no way it stops (`halt_short`); `hunt`: the enemy army it was sent against
  (`Command::Target`, `keep_hunt`); `wall`: its post up on a wall.
- `formed`, `anchor`, `facing`, `mustering` and a flow field: the formation out of doors, as the old
  lances had it.

`Game::step_companies` runs every tick. A company not formed asks `guard_aim` round its home
door and turns out when it answers (anchor and post at the door). A formed one calls its members
out (`call_out`: those at their garrison come out of its door on a way to the anchor routed by
the garrison's hub field; veterans walking home turn back; new recruits first fetch their arrows
and armour) and picks its target: kept to its ground - on `Guard` round its post, at home round
its door - by `guard_aim`; none for `Hold`; the nearest anywhere for `Attack`, which stands
where it is, still on attack, when none are left; for those two the dead within bow range of the
anchor are faced. With a target it musters and advances the anchor by its flow field at the pace
of its slowest; with none, to where `guard_aim` has it wait (`Lie`), facing the dead it waits for,
else back to its post, and in if it is not out (`stand_down`). `Game::fight` moves each soldier
in line to their place and strikes or shoots.

**Keeping the ground** (since 2026-11-29: the owner, "soldiers will try to path find to enemies
that will ford a river ... they wait for enemies across rivvers and dont run stupidily away").
The ground a company keeps is measured as soldiers walk: `Ground`, a field from the spot (post,
or the garrison's door) over the soldiers' grid (`Nav::wade`: a stream waded, a river or a lake
not - a river's cells shut here, though soldiers wade one since 2026-12-05: a company on guard
keeps its own bank and lets the dead come over, slow in the water), every open cell costing one, so
`Ground::walk` is pixels walked (a road reaches no further than a meadow), out to `GUARD_REACH`.
Kept in the company, not saved, made again when the spot's cell changes or `GUARD_GROUND_TICKS`
on. `guard_aim` does nothing while none of the dead are within `GUARD_REACH + GUARD_LOOK` of the
spot as the crow flies. Else, in `aim_in`: the nearest of the dead within `BOW_RANGE` of the
anchor that it walks to about as straight as it lies (`Ground::walk` of it no more than the
anchor's and 1.5 times the straight line) is fought - not one in the water or over it; the bows
shoot those anyway (`fight`). The rest are waited for, every `GUARD_RETHINK` ticks
(`lie_in_wait`): the `GUARD_TRACED` nearest cells with the dead in them (a raid's head) are each
followed along the dead's way (`Game::way_at`: the tide, else the way to the hall) for up to
`GUARD_TRACE` cells, each step timed at the walker's pace (`dead::speed_of`), at
`MOAT_WADE_PACE` (a giant `GIANT_WADE_PACE`) in a river's or a stream's cell. Of the cells on its
way within `GUARD_REACH` walked, the nearest the spot that the company gets to no later than the
dead (its march: the anchor's walk and the cell's, or 1.5 times the straight line, at its pace)
is that one's meeting place; of all of them, the soonest met. Within `GUARD_SLACK` of the spot
it is the spot: a way that runs through the post is waited for there. One of the dead at work on
something (prey, a building it tears at), in the town (`reached`, or its cell's way
`DIR_GOAL`), or with no way known, is met where it stands, as soon as the company can get there.
The dead in the air are not gone after (`lie_in_wait` leaves them out): they outfly a company.
A new place within `GUARD_SHIFT` of the last keeps the last (no shuffling as the dead move on).
A company of bowmen alone (every member's `arm.bow()`; since 2026-11-30) goes by `bow_aim`
instead: its `Ground` is made with the gatehouses' cells shut (`Ground::new`'s `gates`, kept
apart by `Ground::gated`), so it never routes out through one; any of the dead within
`BOW_RANGE` of the anchor is `Aim::Fight` and `step_companies` lets it hold there
(`hold` infinite for a company keeping its ground with no front line); `bow_place` stands it
where it is when one of the `GUARD_TRACED` nearest of the dead has its way within `BOW_STAND`
of the anchor, else takes it to the cell of its ground nearest the anchor that has the nearest
of the dead within `BOW_STAND`, none of the other companies - where they stand or are going (their `lie`) - within `COMPANY_ROOM`, nor its straight way there passing one where it stands within it. Off its post (3 px), a company stands - to shoot (`Aim::Fight`) or to wait - only `roomy`, `COMPANY_ROOM` clear of the others; else it goes on to its place (since 2026-12-01: one stopped on its way as the dead came in reach, 30 px from the next). A camp's
watch posts go through `near_side` from its centre (`lay_camp`).
A blade breaks from the line only for the dead he can walk straight to (`nearest_on_foot`,
`open_walk`: every cell on the line open on the soldiers' grid) - not one in a river or over it,
which `go_to` would have taken him round to by a bridge. `tests/guard.rs`.

**Kinds of dead** (2026-11-19, `sim::dead`): each `Skeleton` has a `DeadKind` - `Skeleton`,
`Giant`, `Hound`, `Crow`, `Necromancer`, `Armoured`, `Bloated` - made with `Skeleton::new` (its
blows by kind). One of the bloated with a wall or building beside it (`building_beside`, as a
giant's) is brought to 0; `step_dead` bursts every bloated one at 0 (`burst`: buildings found
by `building_by` round the point set alight or battered, people within reach struck). `armoured_in` is
how many of a raid's skeletons are `Armoured`; `fly_arrows` lets an arrow (not a bolt) bite one only if
iron, one time in `ARMOURED_BITE_IN`. A necromancer's `conjure` comes first in `step_skeleton`: away from
a soldier, else to the nearest of the fallen - the town's (`Game::bodies`) or the dead's own
(`Game::foes`) - and, near, swaps one for a new skeleton, which rises on the map's edge (a lair's where
the body lay) - pushed onto the (taken) `Game::skeletons` and joined to the rest at the end of
`step_dead`; with nothing to do it walks the raid's way, never striking or burning. A crow
(`DeadKind::flies`) is stepped by `fly` instead: straight at its prey (`crow_prey`: soldiers on walls
too, those in groups first) or round the town hall on a circle, no way-finding, no walls; `fight` sends a
blade (`Arm::Sword`, `Arm::Militia`) after `nearest_on_foot` within `ENGAGE_RANGE` by `go_to` instead of
`to_place`; the company's front halts at `ENGAGE_RANGE / 2` and keeps its `facing` while the target is
within `ENGAGE_RANGE` (2026-11-24). `nearest_dead` leaves the fliers out but for shots (arrows, bolts, a
bowman's aim), `quarry` leaves them out for a company with no bowmen, and a ballista never aims at one.
`take_fright`, with a flier among the dead, sorts the shelters within `COVER_RUN` whose door a manned
tower (`manned_by_soldiers`, or a guard up on it) reaches before the rest (2026-11-24). `dead_groups`
puts the dead in groups (within `DEAD_GROUP_REACH`, chained), the biggest first: the top bar's skull
clicked takes the camera to the next (`Session::dead_turn`). `crows_in` is how many a raid brings.
`raise_dead` brings each raid's skeletons, `giants_in` giants and `hounds_in` hounds. In `step_skeleton`
the kind sets the swing and reach, the sight for prey (`HOUND_SIGHT`), the pace (`pace`), whether walls
stop it (`blocked`: giants and hounds) and whether it sets buildings alight (not hounds). A hound whose
way - to its prey, or along the dead's way in - is barred runs along what bars it (`prowl`:
sideways, or sideways and back out of a nook, turning every `HOUND_PROWL` ticks). Each of the dead
keeps last tick's move (`Skeleton::step`); `Game::lead` aims a shot - a bowman's (`fight`), a
tower's (`man_towers`), a ballista's (`loose_bolt`) - where it will be when the shot lands.

**Growth** (2026-12-02): `Game::raid_size(wave)` is `MAIN_FIRST` times the growth that takes it to
`MAIN_Y2_LAST` at `MAIN_Y2_WAVE`, to the power of the waves before: the plain skeletons, not by the
people; `mix_over` puts the armoured on top. Raiding parties (2026-12-02): `raise_party` (every 20
ticks) rises one on a day and hour `party_at` gives, sized from `raid_size(raids_sent)`, on the edge
by `party_from`, its ids kept in `Game::parties` (`in_party`), its aim `least_defended`; no
`Muster`, so `step_skeleton` walks it on the dead's way till within `PARTY_NEAR` of its aim
(`reached`), keeps its aim till alight and skips the garrisons' pull. **Lairs** (2026-12-03,
`sim/lair.rs`): `place_lairs` lays them in `Game::start`; those asleep are in `Game::lairs`, not
`Game::skeletons`, since anything in there is war - but for the lairs' awake, counted in
`Game::lairs_out` (`raiders`, `at_war`). `keep_lairs` (every 20 ticks) moves a lair's dead
over when it wakes - their ids in `Lair::awake`, looked up by `step_skeleton` through
`Arrays::lairs` - and back when they are home. `send_out` (2026-12-05) sends its wanderers out
(`Lair::out`, a share of `awake`, and free bands, `Lair::band`, all of theirs), making for
`Lair::to`, which `Arrays::lairs` gives them in place of the lair's middle; `nearest_prey` with
`wild` spares newcomers and anyone in the safe circle (`Game::safe_from`). `off_lairs` is asked of each walk a hunter or forager
might take (`wild.rs`, `safe_walk`). **Noise** (2026-12-07, [danger-plan.md](danger-plan.md)):
`noise::hear` notes where each shot was heard (a cannon, a mortar, a shell or a powder blast, a
mine's blast) in `Game::shots`; `keep_lairs` takes them with the villagers at loud work
(`loud_spots`: `State::Chop`, `Buck`, and `Work` at a mine or quarry, with the building they
work for, none in the safe circle) and gives each lair what is within `NOISE_REACH` of it
(`hear_noise`): `Lair::unrest` grows, or cools; at `NOISE_WAKE` the lair wakes as with a soldier
near, `Lair::riled` set on that building. `lair_members` makes `Arrays::lairs`: a riled lair's
dead keep to the building in place of the lair's middle, so they go for the living round it, and
with no one to go for go to it (`by_its_way`, else straight), set it alight and batter it. Once
it is alight or gone `riled` is cleared, and they go home and sleep as before. **Summoner camps**
(2026-12-07): `place_lairs` lays them after the camps (`Lair::summoner`, `found` from the start);
in `keep_lairs` each takes its turn in `summon`: from `raids_sent` 1, `summoning` grows by 20 a
living necromancer every look, and each `SUMMON_DAYS * DAY_TICKS * SUMMONERS / size` of it one more
of the mass is laid asleep beside a necromancer (`Lair::mass`, by id; awake at once with the camp
up). At its size, with the camp asleep, the mass is taken out of `asleep`, given new ids in a run
- a party is a run of ids (`Game::parties`) - and its aim (the nearest built building that burns)
and pushed into `skeletons`: from there it is a raiding party's (`step_skeleton`). `send_out`
sends none of it out, `hear_noise` gives it none. It is cleared in `keep_lairs` once `necros_of`
finds none, the rest woken and a free band. `render::summoners_pass`, after the fog, draws its
ring and staff lights; `Session::draw_minimap` its plate. Till then the
skeletons went by the people. `Game::years_in` is the dead's years: 0 at the start of the founding
year, `wave_later` days later with the first wave later (`first_raid` and `raids_year2` move by as
much). From Y2, `giants_in` and `necros_in` bring what the field is short of `giants_wanted` / the
year's necromancers; armoured, hounds, crows and bloated go by `kinds_wave` (the raid at the old
pace). Measured (2026-11-19, a 2048 test map, about 460 people): 0.42 ms a tick with
none of the dead, 0.53 with 500 in the town and 0.91 with 2,000 - prey and fright
then looked up by going through everyone; by squares now (`sim/squares.rs`).

**The end** (2026-11-19, `sim::score`): `keep_score` (every 60 ticks) keeps `Game::peak`, the
most alive at once (`Game::alive`: villagers not moving away nor on the road, and soldiers), and
sets `Game::over` to the day when, raids on, no one is left. `Game::score` gathers the town's
counters into a `Score`; `score::rank` puts one into the table of the `BEST` (10), longest held
first, and `save::record` keeps that table in `scores.txt` beside the saves (a line a town, the
figures tab apart). The window (`app.rs`) opens `Page::Over` once a town falls
(`Session::over_seen`; set for a save loaded already fallen, so it is not recorded twice), the
game paused, drawn by `ui::menu::Board`. `gather_settlers` brings no one to a fallen town.

**The hauler** (2026-11-20, `Kind::Logistics`, shown as HAULER): first in `TRADES`;
`LOGISTICS_STAFF` (6) places, twice that upgraded (`Building::hauler_places`), `LOGISTICS_TEMPS` 0,
so `plan_logistics` always wants them all and the temp code finds no room; `settle` founds one for every
`LOGISTICS_PEOPLE` (80) people (`found_logistics`: the most industry jobs within LOGISTICS_GATHER, ruled
out within LOGISTICS_SPACING of another hauler). Each `Haul` carries the `amount` wanted; `claim_errand`
takes, within each tier (urgent into a workplace, then urgent, then the rest), the load with the highest
`Game::haul_worth` - what the hauler can carry of it over its walk to the store and on, plus `HAUL_WALK`
- not the nearest.

**Soldiers' loads first** (2026-11-21): before any of those tiers, `claim_errand` takes a load
into a soldiers' building or store (`Kind::is_military`: armory, arrow supply, explosive storage, the
towers and machines, garrisons, field camp, wood pile) - one out of the good first, then by
`haul_worth`. In peace a starred site still comes before it; in war (`Game::at_war`: dead about,
or the next raid within `WAR_WARNING_DAYS`) the soldiers' load goes before the star too. An
errand already taken is finished, not dropped. The villager note says it (`Errand::Military`).

**Upgrade loads next** (2026-11-30, the owner's): after the starred site and the soldiers' loads,
before a crew's own output and every tier above, `claim_errand` takes the load of an upgrade's
materials (a `Haul` into a building `upgrading`, of a good its `upgrade_cost`
takes - the haulers' list is made anew each round, so no mark is kept on the `Haul`) with the
highest `haul_worth` (`Errand::UpgradeLoad`). The upgrade's building work is not moved: it is
still weighed by distance among the sites (`Errand::Upgrade`).
Before it, in the soldiers' loads' own tier, come arms waiting at a weaponsmith, arrowsmith or
woodwright (`npc::arms_smith`): the nearest smith with more loads waiting than carriers on the way
(`Errand::Arms`, 2026-11-24). A
smith is a pickup from its first piece (`npc::fetch_least`: 1 there, `SLOT_UNITS` elsewhere, in
`take_stock` and `waiting`), and `nearest_store` takes arms to the nearest garrison gathering
them, else the nearest armory or arrow supply - no longer to the hall, to be carried on.

**Soldiers' food** (2026-11-20): garrisons and kitchen tents keep every kind in `npc::MEALS`
(`Kind::store_room`); `plan_hauls` fills them by their food altogether, from the store holding
most of any one kind, as it does a store among houses.

(Raiders, 2026-11-19 to 26: dropped with the war stable - their `raid_quarry`, keep-off and
charge. `keep_town_reach` still works out, when the buildings change, where the dead muster
and what lies near the town.) A bowman whose quiver is empty leaves the line, off a wall too
(`fight` -> `quiver_store` -> `to_store`: `Duty::Refill` to the nearest store with arrows within
`ARROW_RUN` whose straight way is clear of the dead (`way_clear`, `ARROW_RUN_CLEAR`; with none
of the dead within `GUARD_REACH`, the nearest anywhere), routed by that building's field;
`wanted_up` is false off `Duty::Line`, so one on a wall comes down its stair first). Both looks
are every tenth tick for each bowman (staggered by id: a look goes over every store and every
one of the dead); on the run a blocked way turns them back to `Duty::Line`.
With nowhere to go they hold their place (since 2026-12-02; `ride_for_arrows` before: the
kitchen tent, the garrison or the nearest store, never from a wall).

The player's commands are `Hire`, `Order`, `Move`, `Form`, `Target`, `Home`, `Join`, `Rehire`,
`Disband`, `Crew`, `Rally` and `SpawnPoint`. `Hire(garrison, size, arm)` names the arm: one
`Kind::Garrison` raises both swordsmen and bowmen since 2026-11-26 (the owner's; a bowmen's and a
swordsmen's garrison before), each company of the arm it was hired as (`Company::arm`), and `enlist`
recruits for the first company short of soldiers whose kit is there, by that company's arm; any other's
company is of its own arm, whatever is asked (`war::arms_of`: a tower's and a ballista's crew bowmen). A
garrison raises swordsmen and bowmen, the town hall the militia since 2026-12-04 (a garrison's from
2026-11-30) and bowmen since 2026-12-07; the hall keeps nothing, so `enlist` takes a hall bowman on the
arrows in the town's stores (`kit_sources` that keep stock) and he fills his quiver once out (`fight`,
`quiver_store`), and `Game::found_town` raises a new game's START_MILITIA and START_BOWMEN (full quivers)
and puts START_KIT arms in the stores: `war::raises` is wherever soldiers are raised, `war::is_garrison` the same without the hall. The militia's kit (`war::kit`) is a wooden spear and a wooden shield; the
shield is kept as `Soldier::shield`, set as the recruit takes it, so a militiaman of an older save with
none is counted and handed in without one. `Rally` is a garrison's rally point (`Building::rally`;
`Game::rally_of` falls back to the spawn point and then to a point out before the door). An order to a
company at home calls it out to its rally point (`call_out_to`, facing away from the garrison). `Disband`
sets its soldiers' company to `NO_COMPANY`: those out walk home (`route_soldier`: by the garrison's
field, beyond its reach by way of the hall, `Game::route_to`; since 2026-12-01 - a straight line to the
door before, over mountains), and at the garrison (once in from drill) each is let go (`Game::dismiss`: a
villager again at the door, the kit put back).

Moving a soldier is `Game::go_to`: along their path while they have one (a way out of their
door to the company, or a detour), else a step straight (`step_to`); stuck - no nearer for the
step - a detour (`Game::detour`, every five ticks, near or far). Since 2026-11-22 (the owner's:
soldiers stood for good by rivers and in towns) a detour is an A* search over the nav grid
(`Nav::search`: the flow fields' steps and costs - a bridge as dear as grass until 2026-12-06, at its own cost since - guessed as grass all
the way so it heads for the goal; at most `SOLDIER_SEARCH_CELLS` cells looked at; it says whether
it found a way, found there is none, or gave up), from their cell - a shut one, the nearest open
cell - to the place's (likewise), the cells' middles then drawn straight wherever the pixels
between are open (`open_line`), the place itself last where it is open. Searched from a pocket of
the grid no way leads out of, it is tried again from the nearest open cells round them (a pocket's
search ends at once). While following a way, one whose place has moved `SOLDIER_REPLAN` px from
where it leads looks for a new one every 20th tick. Since 2026-11-24 a search that gives up
as too far goes by the town hall instead (`Game::way_by_hall`: the hall's map-wide field, in to
its door and out again to the place), and a search that finds no way at all is not made again
for that soldier for `SOLDIER_LOST` ticks (`find_way`, `Soldier::lost`, not saved): in the
owner's town four raiders back at their stable, their company 960 px off beyond the stable's
field, searched 20,000 cells each every five ticks and never left - 2.7 ms of every tick.
Since 2026-11-25 (the owner's: "a magnitude") `Nav::search` goes in two steps, and its caps
are ten times what they were (`SOLDIER_SEARCH_CELLS` 200,000, `DEAD_SEARCH_CELLS` 80,000).
First a rough way over the grid in blocks of `BLOCK` (8) cells (`Nav::rough`): each block keeps
its open cells in up to `REGIONS` (4) regions joined side by side within it, their mean costs,
and which regions are beside which of the blocks east and south (`Block`, kept up to date by
`reblock_cells` wherever the costs change - `refresh`, `rebuild`, `rebuild_rect`; by hand,
`reblock_all`). A wall across a block parts it, so the rough grid never joins what the cells
keep apart, nor parts what they join: no rough way, no way at all, known at once. Then the cells'
way, looked for only in a corridor of blocks round the rough one, a ring of one, then of three
(`mark_corridor`, `fine`); failing both, over every cell. The cells reached are kept in flat
arrays over a window of `SEARCH_WINDOW` (1,024) cells round the two ends, marked by the search's
number (a hash map before), and a cell once looked from is never looked from again (the guess,
grass all the way, is over the true cost on roads: every cheaper way found re-combed all beyond
it). The way found is no longer always the cheapest; `tests/search_speed.rs` holds the old
search and checks the new finds a way wherever it did, at most a quarter dearer, and none where
there was none. On a 4,096 px map, ways from the middle 50 to 400 cells off: 400 of 400 found
in 1.0 ms each, against 76 found in 2.2 ms each at the old cap (166 in 16.6 ms at the new one).
(Before 2026-11-22, a flow field reaching only 64 px
past the place: a way round by a bridge 270 px off was never found.) `step_to` lets a soldier only
onto pixels `Game::open_to_soldiers` allows, or the stream or moat they wade (`wades`); it agrees with
`nav::scan_cell` - open ground, roads, bridges, gatehouses, yards; not buildings, gardens, walls, fences
or water - and, since 2026-11-22, not into a cell the grid has shut (its few open pixels beside a house
or at a river's edge led into pockets), except that one stranded on a shut pixel or cell may step off it.
A step that cannot be taken straight slides along one axis - no further than the place lies along it
(since 2026-11-24: a full step took a soldier past the place and back again at every tick,
before a spot they could not step onto).
`Game::place_in` takes a place up on the company's side (`near_side`): where the straight way out
to it from the company's middle crosses shut ground - a river, a house, a fence, a shut cell - at
the last open ground before it, so nobody is sent round a river or a block of houses to stand
25 px from the rest (before, the nearest open cell to it, which could be across the water). A company's own
field (`advance`) reaches as far as it is going (`COMPANY_FIELD_CELLS` to `COMPANY_FIELD_MAX`
cells either way) and is made afresh when the dead have moved an eighth of the way, or four cells.
It is made over `Nav::wade` with every open cell costing at least `COST_GRASS`
(`nav::build_field_floored`; since 2026-12-16, the owner's: "troops should prefer to take a
straightest route"): a road, worn ground or a bridge is no cheaper to it than grass - it marches
no faster on one - so it goes the straight way, not round by a road through a wood. A wood, a
field, water and walls cost it as before. Lone soldiers walking in town keep to the roads.
Where the field is made but does not reach the company's middle (the way round goes further out
than it), `Game::way_on` steps the middle along the cells of a search to the goal (`Nav::search`,
`SOLDIER_SEARCH_CELLS`, as a soldier's way round: `Company::way`, not saved); a search that finds
no way at all (`Search::Nowhere`) halts it at the last open ground toward the goal (`near_side`),
searching again every `SOLDIER_LOST` ticks - halted there on a march, the march ends and its post
is where it stands; one given up as too far leaves it to go straight on
as before (since 2026-11-26: `tests/pathing.rs`).

**A building opens one window; its card and its own panel are its tabs** (the owner,
2026-11-30: "no building should ever launch 2 windows"; from 2026-11-29 the two were separate
windows, each closed by its own X, and before that the panel stood beside the card with no X).
`Session::tabs(i)` names the two tabs of a building with a panel of its own - ARMY for a built
garrison, CREW for a built tower or machine (ballista, cannon tower, mage tower, thunder mortar), PLAN
for a town planner, ROADS for a paving yard; then the card's: SITE, STORE or WORK - or none. Such a
building opens on its panel, a site on its card (`Session::on_card`; since 2026-12-06, the
owner's: "my paving yard is being built but when i click on it it gives the modal of the
finished building" - a planner's or a paving yard's site has its panel, to be set before it is
built, and opened on it till then); in `Session::store_tab`, turned to the other tab
(`card_shown`); the three panel builders leave out one on its card. The card carries the tabs as
its first row (`Row::Tabs`, hit by `Card::tab_at`: the panel's tab turns it, `turn_tab`, and that
press goes no further, so it does not land on the panel now drawn in the same place); the panel
as two planks under its name (`tab_planks`, `ArmyAct::Tab` turns it). `store_tab` forgets a
building once it is neither pinned nor held, so it opens on its first tab each time. A town
hall's site has its card too, not the town plan (`card_shown`, `plan_panel`). Either window's X lets
the building go (`Close::Pinned`/`PinnedPanel` alike; `Held`/`HeldPanel` alike).

The interface for it is `ui/army.rs`: a garrison's panel (`garrison_panel`, shown while a
garrison is pinned and on its ARMY tab; its card, on its STORE tab, then lays its goods four to a row to leave it room) and the
picked companies' order menu (`order_menu`, `Session::picked`; placed above the minimap by
`laid_panels`, only where no panel open stands - else docked among them as before; `card_foot` keeps
the cards off it, `corner_menu`), each an `ArmyPanel` of pieces -
text, rows, plank buttons, an iron-rimmed slot for the size, goods icons - that are both drawn
and hit-tested from the one layout. Each arm the garrison raises is a row as a smith's recipe
(2026-11-26): its `kit` (and a quiver for bowmen) as goods icons with the store's figures, `WARN`
short of `hire_size`, `> NAME`, and `ArmyAct::Hire(g, arm)` at the row's end. A company's row in the garrison panel ends in an eye (`Look::Eye`,
`art::EYE`): `ArmyAct::Show` picks the company out and `show_company` takes the camera to it at
the ladder's first step (`view_ladder`) - over its `anchor` when it is formed up, else over its
garrison. `Session::company_at` finds the company under a click by its
soldiers or its flag - but a plain click where `Session::tower_at` finds a tower or ballista
goes to the building, never to a company or villager on it (2026-11-30); `Tool::Join`
takes the next click on the map; the picked companies are moved with the right button (a click, or a
line drawn out: `line_out`).
`Session::army_button` finds a button by its label, for tests that drive the panels.

## Supply carts (`sim/supply.rs`)

Since 2026-12-16 (*Supply carts* in [military](military.md)). `send_supply_carts` (every
`SUPPLY_CHECK` ticks) looks at each company of bowmen out, formed and not marching, with no cart
(`supply_cart_of`) and not resting (`Company::supply_after`): its quivers half empty or less
(`company_quivers`), no store giving arrows (`gives_arrows`) within `ARROW_RUN` of its anchor,
a spot behind its line (`supply_stop`: `SUPPLY_BEHIND` back from the anchor, or a quarter of it
nearer at a time, on open ground, none of the dead within `SUPPLY_CLEAR`), the nearest store
with arrows not another company's kit, the straight way from its door clear (`war::way_clear`),
and a Logistics hauler with nothing in hand and a horse cart, or a fed horse free to draw one
(`horse_free`). The hauler takes `State::Supply` and an `Npc::supply` (`Supply`: the company,
the spot, the store, the tick sent, the `Leg`: `ToCart`, `ToStore`, `Out`, `Parked`). Each tick
`supply_run` walks it on and checks what ends the run; at the store it takes `sheaves_wanted`
(every bowman's lack by the whole sheaf) up to the cart's room, iron arrows first, and routes
to the spot (`route_to_point`: `fire::route_to_line`, else by the hall's field), turning back if
the road passes within `FEAR_RADIUS` of the dead. `end_supply` ends a run: what is still on the
cart goes to a store as a `ToStore` load; a run that never got there rests its company
`SUPPLY_REST`. `war::step_soldiers` keeps `Game::carts_parked` (`parked_carts`, not saved) each
tick; a bowman of a company with one there takes `Duty::ToCart` in `fight` (as for
`Duty::Refill`), and `quiver_from` fills the quiver from the cart's load.

## Renderer

**The fog of war by the graphics card** (since 2026-12-06; the owner: "reserch how we can do the
render better, how can we render the world faster" - the first of the passes over every pixel
moved off the processor, [performance-plan.md](performance-plan.md), *The render on the graphics
card*). In the window `Renderer::gpu_fog` is on: `render` leaves out `fog::fog_pass`, and the
window lays the frame with `FogShade::draw` (`src/fog_shade.rs`), whose shader `FRAME` fogs each
screen pixel as `fog::fogged` does, from the sight squares over the view (`FogShade::look_out`:
a texture of them, `Sight::shown` red and `Sight::lit` green, smoothed by the card between their
middles; 255 where there are none, so no fog before the hall is marked out or with `no_fog`).
The painted world's `SHADE` reads the same texture. What is drawn after the fog - the war map,
the speech bubbles, and the interface's marks on the world (selection, wall plans, ghosts) - is
marked: from the fog on, `render` sets `Frame::after`, and a solid pixel drawn while it is set
gets alpha `AFTER_FOG` (254; the light pass has turned every `EMISSIVE` 254 to 255 by then), which
`FRAME` lays unfogged and whole. A see-through blend after the fog (a wall's plan, a ghost, the
dead's route) is laid over the ground fogged first on the processor (`Frame::fog`, a
`fog::FogAt`: the sight squares over the view, made by `render` while `gpu_fog` is on, read as
`fog_pass` reads them), so out of sight it shows no unfogged ground - else it would show the land
unexplored. (A see-through blend onto a painted hole stays see-through and is fogged with the
painting under it: up to 23 of 255 darker out of sight than on the processor, and gone on land not
explored. Only in the painted look, a test.) A whole blend after the fog (alpha 256: a flag, a company's way) is laid as `put` lays
it, marked, onto a hole too: what the player placed shows above the fog wherever it is. The magnified view's copy keeps the mark and the
squares (`world.after`, `world.fog`: `FogAt::finer`).
`--cpu-fog` draws it on the processor as before, to compare; the headless pictures and the
tests always do (no window), but for `--scenario frames`, which times the window's loop and
leaves it out as the window does (`AF_CPU_FOG=1` puts it back). Checked 2026-12-06 with paused
`--selftest` frames, both ways, in both looks, near, far, magnified and at the edge of sight,
and with a see-through band blended after the fog over land out of sight: the same to within 2
of 255 in every channel (but the painted holes under the band, above). The browser build runs
it (headless Chromium, WebGL by SwiftShader: a ready-made town at 60 frames a second, no
errors), its fog not on screen there. Not measured on a real graphics card: under the
VM's software rendering the card's work is the processor's too.

The world's framebuffer is the window divided by the view's scale: zoomed all the way in (but
for the magnified step) `config::NEAREST` (4) screen pixels to a world pixel, 480×270 at 1080p.

**Pixel perfect** (2026-12-06, the owner: "lets make the game pixel perfect drop the pixel from
the resolution setting. i still want 2x, 4x, 8x zoom ... i want real pixels, i mean from 1x that
should be the golden standard"). The zoom's steps are 8x, 4x, 2x, 1x, 0.5x, 0.25x and 0.125x - screen
pixels to a world pixel, in the screen's own pixels (`high_dpi`) - and a game opens at 1x, a
world pixel to a screen pixel (the window sets `(scale, zoom)` to (1, 1) as it opens a game; a
`Session` made elsewhere - the tests, the headless shots - starts at the nearest step as before).
The pixel size setting (2 to 6, F2) is gone; an older `settings.txt`'s line for it, and its key's,
are passed over. On a PC the frame may be `FRAME_MAX` (8192) across, so that 1x is real pixels on
a screen wider than 2048 too (before, a 2560 or 3840 wide screen never went finer than two
screen pixels to a world pixel); and nothing makes it coarser on a slow machine (below).

**Zoomed out, finer** (2026-11-18, the owner: "when we zoom out i want to keep as much pixels as
possible"). The wheel steps along `render::view_ladder(pixel, finest)`: six steps of (screen pixels
to a frame pixel, world pixels to a frame pixel), each showing twice the world across, as
`ZOOMS` did at the setting. The frame's pixels shrink first, then each stands for more of the
world. At `NEAREST` (4) the steps are (4, 1), (2, 1), (1, 1), (1, 2), (1, 4), (1, 8); one more step
in, past the first, is `Session::magnified` (8x: the world drawn at half the size and shown twice
as large).
- **State:** `Session::scale` is the frame's scale for the view and `Session::pixel` the
  nearest step's (`NEAREST`, or in a browser 4, 5 or 6: `BROWSER_PIXELS`). `finest` is the
  fewest screen pixels allowed: one on a PC (enough to keep the frame within `FRAME_MAX`); in a
  browser no finer than its nearest step, or coarser when slow (below). The window calls
  `Session::set_view` every frame, and a change of `finest` keeps the step (`level`). The window
  sizes the frame by `Session::scale`. The wheel keeps the world under the mouse in the new
  frame's pixels.
- **`cam.zoom`** is still world pixels to a frame pixel, so the passes' detail (`z == 1`, and so
  on) shows at the finer steps too.
- **`Session::view()`** is world pixels to a pixel of the nearest step's size. It is what a step
  "looks like", and is used where the screen size matters: grab radii, drag thresholds and key
  panning speed. The sound's distance (`audio::heard_as`, and where cattle are heard) takes
  world pixels to a screen pixel instead, since 2026-12-06: 1x, the view a game opens at, is
  close (1, as the nearest step was before), and each step out from it twice as far.
- **`Session::mark`** draws an overlay pixel as a `fine()` x `fine()` block. Wall ends, wall
  markers, flags, a picked company's points, a woodcutter's trail and a watched carter's corners
  keep their size on screen.
- **A slow machine:** in a browser only (since 2026-12-06; on a PC 1x is real pixels, however
  long the drawing takes - the owner's "accuracy before frame rate"): while the view is at the
  finest, the window averages `Session::drawn_ms` (the renderer's time, without the sim). Over
  `DRAW_SLOW_MS` (20 ms) the finest doubles; under a fifth of that it halves again.
- **Threads for a small frame** (2026-12-06, the owner: "high zoom of the game has still
  horrible performance"): the passes over every pixel - the ground, the clouds, the light and
  the fog - hand a thread at least `PASS_SHARE` (16,384) pixels' worth of rows at a time
  (`render::rows_at_once`, rayon's `with_min_len`). At 8x and 4x the frame is small (240×135 and
  480×270 at 1080p) and was spread over every core, each pass then waiting for its slowest
  thread: on the owner's PC, busy with other work, some 2.5 ms a pass whatever the frame's size.
  Measured there with `--town 100` at 1080p: 8x went from 27 to 45 frames a second (drawing
  11.3 to 2.8 ms, and the ticks 9 to 5.3 ms - the threads left spinning took from them too),
  4x from 28 to 36 (drawing 10.7 to 5.4 ms). A larger share (65,536) was slower at 4x. A frame
  at 1x is spread as before.
- **The painted world at 4K** (2026-12-06, the owner's F8 at 1x on a 3840×2070 window, paused:
  7 frames a second, 145 ms a frame, the drawing 42 ms): most of the rest, outside the drawing's
  figure, was `Painted::draw` - the land's textures (`shares`, `spread`) and the light's bytes,
  worked out on the processor every frame. Measured at 3840×2070 in WSL with the machine
  busy (load 19-29): `shares` with coal and iron all over the frame 105 → 40 ms; a
  `--town 100` painted, `Painted::draw` and the people 192 and 385 → 110 and 129 ms a frame
  (two runs each, noisy); a view standing still makes the land's textures no more. The
  painting is the same, byte for byte (the owner's autosave at 1x night and day, 8x, 0.25x).
  `Frame::clear_under` (32 MB at 4K) is cleared on every core. STATS' PAINTING row shows
  `Painted::draw`'s time in the window, its uploads to the graphics card with it.
- **Beyond the map's edge** (2026-12-06, `painted-far-plan.md`, phase A): from far out most
  of a frame is the dark beyond the map (on a 4,096 map at 3840 x 2070: 47% at 1:2, 87% at
  1:4, 97% at 1:8), and it is not worked out pixel by pixel. `render::on_map` gives the
  frame's columns and rows that lie on the map; `world_pass` copies the dark in beyond them
  (`Beyond`: a grain of four near-blacks, the same every `BEYOND` = 256 pixels across and
  down) and zeroes its masks there; `clouds_pass` shades the map's pixels only; `light_pass`
  compares each run of the dark with the grain and, where nothing was drawn on it and no lamp
  reaches, copies the lit grain in (`Beyond::lit`) - where something was, it lights pixel by
  pixel, to the same values (no corner's murk beyond the edge either way; the test
  `the_dark_beyond_the_map_is_copied_as_it_would_be_lit`); `Painted::draw` works out the
  light's bytes and the woods' mask on the map and a pixel round it. On the map the picture
  is the same byte for byte. A `--town 100 --size 4096` painted at 3840 x 2070: the drawing
  36-38 to 29-30 ms at 1:4, 29 to 24-26 at 1:8 (the machine busy); the rest there is the
  filling and sending of whole-screen buffers.
- **Cost:** a 1080p frame at one screen pixel is 16 times the pixels. At 1x the window's
  `--town 100` drew in 20 ms at 1920×1080, 26 ms at 2560×1440 and 56 ms at 3840×2160 on the VM
  (2026-12-06, software OpenGL, the machine busy with other work): a 4K screen at 1x is about
  2.7 times the drawing of the 2048-wide frame it had before. The light pass's last loop
  and the zoomed-out wear check are on all cores and in one pass, for it. Measured with
  `--scenario bench` on the VM's 4 threads: 4 ms at 480×270, 9 ms at 960×540, and 27-36 ms at
  1920×1080. The ground pass is most of it, and it scales with cores. Since 2026-11-24
  (`performance-plan.md`, *The steady cost of a frame*) each of the three passes over every
  pixel does less for a pixel, to the same picture: the ground pass is handed the land's height
  and slope a row at a time (`World::height_row`: `height`'s own sums, the row's part done
  once and the points taken a cell of the relief at a time - three heights a pixel were over
  half the pass), and only for the part of the frame on the map; the light pass looks a
  pixel's three channels up in tables made once a frame (a pixel's light is one of 10 steps
  of firelight and 7 of the vignette), and adds up no firelight by day; the cloud pass leaves
  a pixel under too thin a cloud before its dither is drawn. The UI is drawn into a second, clear `Frame` laid over it (`Frame::layer`),
always `UI_SCALE` (4) screen pixels to a pixel whatever the zoom, with `UI_DETAIL` (4) finer pixels to
each: the UI lays out in its pixels as before (`put`, `rect`, text and the painted pieces fill the
whole block), and the goods icons draw into the finer ones (`Frame::paint_fine`), one icon pixel to a screen
pixel, at the 64x64 they were painted at. `Session::frame` takes both; the window shows them as two
textures, and the headless UI shots lay one over the other (`headless::under`). The mouse comes
in UI pixels (`Input::mx`, `my`) and in the world's (`Input::world_mouse`).
Per frame:

1. **World** — for each framebuffer pixel: canopy, else cover, else ground by wear level, with
   per-pixel grain and a tiling noise that makes snow, ripening and tone come in patches. A work
   floor (`M_YARD`) is drawn as its ground at `WEAR_PACKED` (beneath a building the wear layer
   holds warmth, not traffic), takes shadows and casts none, as a yard's planks (`M_PLANK`) do; a
   low rail (`M_RAIL`: the training ground's, a cannon maker's) casts only a one-pixel shadow, as a
   tree does. Open water flecks with the rain as puddles do (up to 31 pixels
   in 256 by `Pal::rain` and the bands sweeping over, `rain_gust`).
   Zoomed-out views take the *maximum* wear of the block they cover, so thin paths never vanish.
   A way worn over bare rock (`G_ROCK`, and coal and iron since 2026-12-05; open) is drawn darker as light, by `ROCK_WORN_DARK`
   (0.35) at `WEAR_PACKED`, nothing at `WEAR_TRAMPLED` (`worn_share`): the rock's colour barely
   turns with wear, and painted its texture lies over the earth whole, so before 2026-12-05 (the
   owner: "MNake rods on stone visible by making it darker") a road over rock did not show. Being
   light, it falls on the painting too.
   The shading of the slopes and the snow line go by the land's height: `world_pass` works
   it out for a whole row of the frame at once (`World::height_row`) and hands each pixel its
   own (`world_pixel`'s `hill` and `slope`).
   Straight after it `cracks_pass` (`render/mod.rs`, since 2026-11-29) draws each node in view
   (`World::nodes`) as cracks: fissures walked out from the node pixel by pixel, their turns and
   forks hashed from its place, blended only on a pixel with no cover, no crown and no water.
   Zoomed out (`cam.zoom` z > 1) a fissure is marked every z-th step, each mark as dark as z laid
   over each other, and a pit is looked at every z-th world pixel: a mark to a frame pixel, as
   before about the same picture (since 2026-12-06: at 0.125x it took 15 ms a frame, now 6). It
   is drawn, not stamped into the map: a save's map and its chunk hashes are as they were, and a
   save from before shows them too. (`World::find_nodes` passes over a spot of any ore within
   `START_OPENING` of the start or `NODE_EDGE` of the map's edge - on a generated map; a blank
   one, as the tests lay out, has neither - before it thins the spots to `NODE_SPACING`, so the
   next richest outside takes its place.)
   **The home hills** (`World::home_hills`, since 2026-12-02; each lot its own way since
   2026-12-03, `MAP_TURN` 9): after the old roads are laid and before the forest grows, four
   lots of nodes: stone, and coal with iron (`HOME_PAIR` apart), about `HOME_HILLS` from the
   start; a sulphur pit and a crystal vein about `HOME_FAR`, each a tenth more or less. A lot
   tries up to 200 spots rolled from the seed and takes the first where no point within
   `HOME_CLEAR` of its nodes (a 3 px grid) is ground no building may stand on or an old road
   (wear: a new map has no other), every node keeps `NODE_EDGE` and `HOME_CLEAR` from the edge and
   the other lots are `HOME_APART` off - else the one with least in the way; on a map too small
   to keep it off the edge (smaller than any of `MAP_SIZES`: some of the tests' maps) a lot is
   left out. `outcrop` lays the rock round a lot by noise, at most `HOME_ROCK` from its nodes,
   ragged and with smaller rocks broken off, solid close to the node. Their nodes
   are kept in `World::home` (not saved: made with the map, and copied from the map made anew
   when a save loads); `find_nodes` puts them first, so no richer node near them takes their
   place, lets no other node lie within `HOME_ROCK` of them (their rock would else make stone
   nodes of its own), and counts the home pit and vein among the sulphur pits and crystal veins
   it places. `forest_chance` is nought on their rock, so the forest neither grows nor seeds
   there. A save of an older `MAP_TURN` takes the remade map's nodes, keeping those its mines
   stand on (`save::decode`).
   **A sulphur pit** (black powder, `config::BLACK_POWDER`, since 2026-11-30) is a node whose
   ore is `world::ORE_SULPHUR` - a tag, not a ground byte, so nothing about the ground, the
   palette or a save's chunks changes. `find_nodes` rolls each square with enough rock by the
   seed (`hash01`) and takes the highest rolls, `SULPHUR_SHARE` of the coal nodes' number and
   one at least, none within `SULPHUR_CLEAR` of another node; `save::decode` adds the made
   map's pits to a save that has none. `cracks_pass` draws it as a pit (hole, wall, a crust
   whose lip wanders by the angle) where it draws others as cracks, and `particles` lets steam
   rise from those in view. `Kind::SulphurMine` is a mine by `Kind::quarries`, so all that is
   written for mines holds for it; it works by a stock of its own (`SULPHUR_KEEP`,
   `Game::work_wanted`), not by an aim of the plan's, so the villagers never found one.
   **The black powder workshops** are plain workshops: `npc::recipe` has what is carried to
   each (sulphur; iron ingots), `npc::extras` the rest of each batch (coal and the barrel; a
   barrel of powder; a cannon's wood and coal - taken together when the batch is done, so
   nothing is used up while one is missing), `haul::supplies` what each keeps of those, and
   `Game::stocked_up` when each stops (`POWDER_KEEP`, `SHELL_KEEP`, `CANNON_KEEP`). They are
   `building::FETCHERS`. A cannon maker's iron is kept for `CANNON_HELD` cannons
   (`Game::input_target`), not for a day's work. Between casts (`npc::fills_up`: `dig` 0) it is
   short of anything below its full keep, not below half (`Game::input_low`, `supply_short`),
   and `process` begins no cast while `running_low` - so its founders fill it first; one without
   a cart waits at it (`Game::wait`) while its cart is out with another (2026-11-30). Their costs are `Kind::powder_cost`, taken as
   they are (`raised` passes `Kind::black_powder` over). **Magic** (`config::MAGIC`, since
   2026-12-01, on only with `BLACK_POWDER`): its kinds are `Kind::magic`, its goods
   `Cargo::magic`, and `Kind::in_game` / `Cargo::in_game` say whether a game has a kind or good
   under both switches (the build menu, `Game::locked`, the top bar). **A crystal vein** is a
   node whose ore is `world::ORE_CRYSTAL`, placed by `find_nodes` in the same loop as the
   sulphur pits after them, with a roll of its own, `CRYSTAL_SHARE` of the iron nodes; drawn by
   `cracks_pass` as a sulphur pit in its own colours; added to an older save by `save::decode`.
   Both lie where their quarry fits turned any way (since 2026-12-01): `World::pit_fits` asks
   of the disc of `PIT_FIT` round a spot what `Pose::can_place_over` asks of a footprint (on
   the map, `can_build`, and - choosing a spot - nothing built, the middle in the rock), and
   `World::pit_spot` finds the nearest such spot on a 4 px grid. `find_nodes` takes a square's
   spot from it (within half a square), passing over a square with none; `save::decode` moves a
   saved pit or vein whose ground fails it, and with no pit quarry on it, by `pit_spot` within
   two squares.
   **The crystal mine** (`Kind::CrystalMine`) is a `Kind::pit_quarry` as the sulphur quarry is:
   its parts, spots, gin, track, `fit_pit` and the pit drawn in `Pose::pit` (`M_CRYSTAL_PIT`,
   its yard `M_CRYSTAL`) are the sulphur quarry's. Since 2026-12-02 it is no mine but a
   workshop and a `FETCHER` (the owner's: "like a producer, like smithy"): `Kind::quarries` is
   None for it and `Kind::vein` gives the node it must stand on (`node_at`, `fit_pit`, the
   placing, the nodes drawn in hand, the track and the ground cleared for its gin and pen use
   `vein`; the horses, the gin's hay, the own horse cart, `mines`, `yard_room` and
   `PRODUCERS` go by `quarries`, so it has none of them). `npc::recipe` a barrel of powder into
   `MINE_BATCH` crystals in `CRYSTAL_TICKS` (the mine's pace without horses), `input_target`
   `CRYSTAL_POWDER`, `stocked_up` at `Game::crystals_kept`; its miners `process` round the
   sulphur quarry's spots, and at each batch done `process` stamps `Building::blasted` (seen
   only: `particles` raises rock dust from the pit for `BLAST_DUST_TICKS`), restamps the yard's
   blocks (`made` is `stored`) and is heard (`Noise::MineBlast`). A save from before:
   `Game::after_load` makes its barrels its input and its units dug its batch begun;
   `lead_horses` leads its horses (and the one its cart brings back, `park_mine_cart` putting no
   hand cart down for it) to the hall. Their costs are `powder_cost` too.
   **The stone circle** (`Kind::StoneCircle`) is a plain workshop and a `FETCHER`: `npc::recipe`
   a crystal into a rune stone in `INFUSE_TICKS`, `npc::extras(RuneStones)` a stone,
   `haul::supplies` a day's stone, `stocked_up` at `RUNE_KEEP`. Its one part is a disc; every
   pixel of it, rim and all, is `Pose::circle`'s - the eight `CIRCLE_STONES`, each a `Slab`
   (a rectangle along the ring, its corners knocked off) of its own size and turn, the `ALTAR`
   one more, the rest `M_YARD`, so it is walked on as a yard is - and its keepers' round is
   `CIRCLE_SPOTS`. A slab's pixel is `M_SPOIL` where a step toward the light (north-west on
   the map) leaves the slab, `M_MORTAR` where a step away does, else `M_STONE` (not
   `M_SPOIL + 1`: that is `M_LIME`, white). Its rune (`RUNES`, 3 x 5 px) and the altar's crystal
   are laid out on the map's grid, not the circle's turn - a 3 px rune turned by its pose
   samples into noise - so they read the same at every heading. `M_RUNE` is red paint by day and, as a lit door or window
   is, emissive by night (`render::shade`, the palette by `daylight`).
   **The mage tower** (`Kind::MageTower`) is a `Kind::gun` as the ballista and the cannon tower
   are, in every list of the three (`sits_on_wall`, `war::is_garrison`, `crew_post`,
   `dead::stone_tower`...): its one place `war::MAGE_PLACES`, its store `MAGE_STONES` rune stones
   (pulled). `man_towers` has it `cast`: `winding` down a step a tick with its mage at it; at 0,
   with an aim (`mage_aim`: the nearest necromancer, else crow, else of the dead on the ground but
   a giant, within `MAGE_RANGE`) and a bolt in hand (`Building::charge`, saved; a rune stone taken
   and tallied when it is 0, `MAGE_BOLTS` from it), `chain` strikes the first and its jumps
   (`strike_dead`, kills to the tower) and a `war::Zap` (its points) goes into `Game::zaps` -
   not saved, let go after `ZAP_TICKS` - which `render::zaps_pass` draws as a crooked line, a red
   glow and a white core over it; heard as `Noise::Zap`. `soldiers_pass` draws a soldier on one
   (`Game::mage_at`) robed in red with a staff (`Kit::Spear`), raised just after a cast. Its five
   rune stones are parts 1 to 5 of `building::MAGE_TOWER`. **Rune stones are a sixth build good**
   (`Kind::rune_cost`): a site of one is brought them as any other (`haul`), and
   the stone circle keeps rune stones for every mage tower's store and site besides `RUNE_KEEP`
   (`stocked_up`). **Crystals are a seventh** (`BUILD_GOODS` 7, `Kind::crystal_cost`, since
   2026-12-02): a stone circle's `STONE_CIRCLE_CRYSTALS`, and the crystal mine keeps them for
   every stone circle site besides `CRYSTAL_KEEP` (`Game::crystals_kept`).
   **The thunder mortar** (`Kind::ThunderMortar`) is a `gun` and in the lists of the towers'
   kinds but two: it is no `sits_on_wall` (never set onto one) and no `work` (the dead muster
   against the walls and towers, not it). `man_towers` has it `fire_mortar`, `fire_cannon`'s twin:
   `mortar_aim` is `blast_aim` - the cannon's aim made of its range, blast, least worth, a giant's
   worth and shell speed - and the shell an `Arrow` with `thunder` set (saved, false in an older
   save), flying at `MORTAR_SPEED`; `render::thunder_lift` raises it on an arc over its shadow.
   Landed, `fly_arrows` has it `thunder_blast`: the giants within `MORTAR_BLAST` sorted first,
   `MORTAR_MOST` struck, a `Blast` with `big` set (its `reach` and `burns` the mortar's, its ring
   and smoke drawn wider by `blasts_pass`), and `MORTAR_FORKS` `chain`s from the nearest beyond the
   blast a quarter of the way round each, each a `Zap` from the burst. **Thunder shells** are the
   bomb forge's second recipe (`npc::THUNDER_RECIPE`, `extras`: a barrel of powder and a rune
   stone): `recipe_of` picks them while `thunder_wanted` (a mortar marked, fewer than
   `THUNDER_KEEP` and its stores) and a rune stone is to be had; `output_of` and `supplies` go by
   `Building::making`, which a bomb forge sets as it begins a batch (`process`), so the haulers
   bring it its rune stones. `RAID_MUSTER` is the longer of the cannon's and the mortar's reach -
   the same, `MORTAR_RANGE` being the cannon's.
   **Pulled down, a stack** (2026-12-01): `Command::Bulldoze` (and `pull_down_stairs` for
   ramparts) calls `Game::salvage`, not `bulldoze`: it adds up `SALVAGE_QUARTERS` of
   `build_costs` (of a site, by `progress`) and everything the building holds - `goods` (a store's
   taken out of the stock), `input`, `stored`, `yard`, `felled`, `stone_pile`, `up_goods` - empties
   them so `pull_down` moves nothing, pulls it down, and `stack_at` sets the goods down: into a
   `Kind::Stack` within `STACK_MERGE`, else a new one placed by `place_with` with its door given
   (no `check_place`). A stack's `Pose::stamp`, `unstamp_as`, `clear_ground` and `Building::ground` do
   nothing, so it is walked and built over; `can_place_by` leaves its door out of BLOCKS A DOOR.
   `take_stock` lists stacks with goods in `Game::stacks` (not saved) and those a store has room
   for in `pickups`; `waiting` and `count_the_rest` see their `goods`; `fetch_least` is 1 for
   them; `ToFetch` takes from `goods`. `claim_errand` takes the nearest stack at `best_d` -0.25
   (`Errand::Stack`) after `UrgentInto`, so no site but a forester's hut beats it. `can_build`
   is false while `stacked(site)`: a stack's middle within `STACK_R` of the site's footprint. An
   empty stack nobody is bound for is taken away every 20 ticks (`pull_down`, not whole).
   `render::stacks_pass` draws it; `dead::burns` leaves it out.
   The explosive storage is a military
   store as the arrow supply is (`store_room_plain`, its policy Pull for shells and powder);
   what it holds shows as `building::EXPLOSIVE_PILES` in its yard, the cannons cast as
   `CANNON_PILES` in the cannon maker's. A yard that is the last part of either is railed, not
   walled (the outline in `Pose::material`).
   **The cannon tower** (`Kind::CannonTower`) goes wherever a tower and a ballista do (every
   list of the two has it), and with the ballista is a `Kind::gun`: a machine its crew works at
   `war::gun_places`, with no kit. `Kind::build_costs` has a fifth good for it, cannons
   (`cannon_cost`): one, used at the last step of the work. In `man_towers` its crew loads it
   (`Building::winding`, `CANNON_RELOAD` x `CANNON_CREW` crew-ticks); loaded, with a shell in
   its store, `Game::fire_cannon` asks `cannon_aim` once in `CANNON_LOOK` ticks. `cannon_aim`
   puts the dead on the ground within `CANNON_RANGE` into `Squares` of a blast's width, weighs
   each as a blast's heart by those within `CANNON_BLAST` of it (every few of them when they
   are more than 400), and gives the middle of the best, carried on by their mean `step` for
   the shell's flight - or nothing when it holds fewer than `CANNON_WORTH`. The
   shell is an `Arrow` with `shell` set; where it comes down `Game::blast` hurts the `CANNON_MOST`
   nearest within the blast and pushes a `war::Blast` onto `Game::blasts`; `burn_blasts` (after
   `fly_arrows`) hurts the dead the ring passed that tick, the nearest first, till
   `Blast::burned` is `CANNON_BURN_MOST`, `Blast::ring` being the
   ring's radius for a tick. Those felled are taken out by `step_dead` as any. The picture:
   `render::cannons_pass` (the cannon turned to `Building::aim`, its flash while just shot),
   the shell in `arrows_pass`, `blasts_pass` (burst, ring, charred ground fading), smoke in
   `particles`, a lamp in `light`. `RAID_MUSTER` is 30 px beyond the cannon's reach while the
   switch is on. Sounds: `Noise::Cannon` (`cannon.ogg`) and `Noise::Blast` (`blast.ogg`),
   since 2026-11-30 (until then the stand-ins `wall_falls` and `alight`).
   **The towers are of stone** (since 2026-11-30): `dead::burns` passes over
   `dead::stone_tower` (the towers and the machines), so nothing sets one alight;
   but `dead::tears` takes them in still - what the dead tear at and a giant clubs was what
   burns, and a tower that did not burn would have stood for good (as the cannon tower did,
   2026-11-30, till this). `Kind::stone_cost` gives the tower and the ballista `TOWER_STONE`
   as it is (and the iron mine `IRON_MINE_STONE`, the smithy `SMITH_STONE`, since 2026-12-01);
   `iron_cost` the tower `TOWER_IRON` (since 2026-12-01). No skeleton harms a tower (since
   2026-11-30, the owner's): `Game::skeleton_proof` (`dead::stone_tower`: the tower, ballista,
   cannon tower, mage tower and thunder mortar) keeps every one of them from tearing at it
   (`building_beside`) or being lured to it (`lure`, `to_lured`), and the tide has no door of
   the town at it (only its cells among the works a raid halts short of); a giant clubs it from
   anywhere. (Earlier that day `before_wall` kept off only those before the wall it stood on.) A ballista's footprint is one `building::Shape::Oct` - a regular octagon by the
   distance of its faces, held by `|u|, |v| <= a` and `|u| + |v| <= a * sqrt 2`, bounded as a
   square where a shape's bounds are asked (2026-11-30); a fire shell's rings are `CANNON_BLAST`
   10 and `CANNON_FIRE` 14 px now (16 and 28 at first).
2. **Clutter** (`render/life.rs`, `clutter_pass`): marks on the ground about the buildings
   (hashed specks on bare ground, blended so the light and shadows show through), woodboxes as
   full as the house's fuel, carts standing beside the stores that hold them, the stocks, burned
   shells, bones and blood. `pen_stakes_pass` (since 2026-11-23): on an animal farm's
   site, its fence line to come (the `C_FENCE` pixels of `Pose::yard`) on bare ground - a stake every fourth pixel in the building's own terms
   (`Pose::local`, so at any angle), pale twine blended between; zoomed out past 2, the twine
   only. Render only: nothing is written into the world till the fence goes up. `site_stakes_pass`
   (since 2026-12-06) stakes out every site the same way: the outermost pixels of its footprint
   grown by one (`Pose::pixels`, `Pose::contains`) as a pale cord, two pixels in three (by
   `Pose::local`, so at any angle), on bare ground only, and a dark stake at every corner of the
   outline - a rectangular part's corner no other part holds, eight round a disc or an octagon;
   zoomed out past 2 the cord alone, unbroken. Not kinds laid in lengths, bridges, stacks or a
   camp's pieces. Painted (since 2026-12-08, the owner: "borders of buildings are still low
   poly ... when it being build / placed"; before, the cord was blended onto the open frame a
   world pixel at a time and stair-stepped round a turned site), none of it is the frame's: the
   cord and the stakes go to `Renderer::smooth` (`render::Smooth`) - the cord as short lines
   along the footprint grown by half a pixel (`render::smooth_shape`, below), `CORD_WIDE` thick,
   dashed by `Pose::local` as before, a stake as a small square turned with the building, both
   in the hour's light (`Pal::ambient`) - and the window draws them at the screen's own pixels.
   The same for the interface's marks (`ui::Session::smooth`): a building in hand, the buildings
   marked (its kind's while one is in hand, a card's, the demolish tool's), the door's stub, and
   a site's outline under the trees, filled and edged smooth instead of blended into the frame
   (`Session::smooth_footprint`); not painted, all of it is drawn into the frame as before.
   `smooth_shape` walks marching squares half a frame pixel apart (a quarter of a world pixel at
   the nearest view) over the shape in the building's own u and v, finds each crossing by
   halving the square's side (so a straight edge comes out straight however the building is
   turned), fills each square's inside and joins a row's run of whole squares into one piece.
   The window draws both lists after the frame, before the painted people. Then horses, carts,
   sails, the piles in the yards, the machines, boats and flags.
   Carts and horses are drawn with `sprite`, which turns every screen pixel back into the
   thing's own terms, so they are solid at any angle; `trail` places a cart along the way its
   hauler has walked, so it follows the road round a bend. Snowmen before the people.
3. **People** — at full zoom a grown villager is a figure 4 pixels across the shoulders and 3
   deep (`render/figure.rs`): head, shoulders and hands from straight above, facing the way it
   walks or works (south, east, north or west), the arms swinging in turn as it walks (one hand forward
   and the other back, then the other way round), a load held in
   front, and a tool swung in frames for the work in hand (`figure::Act`: an axe at a tree, a hammer
   on a site, a scythe, a saw); a soldier carries his kit (`figure::Kit`). The axe's (and a pick's)
   frames are `figure::chop` stepped to the nearest eighth of a turn (`CHOP`, eight frames at 10 a
   second): turned about the right hand from behind the right shoulder to straight ahead (since
   2026-12-09, [axe-swing-plan.md](axe-swing-plan.md)); the painted figure is turned by `chop` itself. Children, and everyone once
   zoomed out, are a head and a body. Hidden under tree canopy, except a woodcutter at a tree, who is
   drawn standing back from the trunk, facing it.
   Then hens, dogs, cats' eyes and crows (`critters_pass`) and what the children play with
   (`play_pass`).
4. **Cloud shadows** (`clouds_pass`): two octaves of the tiling noise, both shifted by the same
   `CLOUD_DRIFT` per tick so the pattern glides as one piece (a cloud keeps its shape),
   darken the picture where they pass, more the more cloud there is; none at night or in rain.
5. **Smoke and flecks** — puffs from fires and chimneys on a wandering wind (dark grey, 56, where
   they leave the fire, paler as they thin, to 56 + `SMOKE_PALE`: since 2026-12-06 206, not 140,
   so a fading tail lies over sunlit ground as a haze rather than darkening it as a shadow; the
   owner: "the smoke still have some artifact of shadow like properties before disaperaing"), and dust behind carts
   on dry roads; ash; snowfall; rain streaks and splashes; a lightning bolt in the first bright
   ticks of a strike. The rain's heavy bands are `render::rain_gust(noise, gust, x, y)` (0..1):
   two layers of the tile noise at 0.6 and 0.2 per world pixel, the fine one offset by `gust`
   (`Renderer::gust`: each frame's wind times its render `dt` times `GUST_SPEED`, added up - so
   the bands blow at the wind's pace in real time whatever the game speed, and a change of wind
   only turns them; until 2026-11-21 it was the wind times all the render time so far, so they
   raced the faster the game ran and the longer it was played), the broad one by a slower,
   veering share of it. `world_pass` scales the puddle and open-water ripple odds by it (`Scene::gust`); the
   particles keep each streak and splash with odds 0.12 + 0.88 x the band (`RAIN_MAX`,
   `SPLASHES_MAX` are the counts under a full band). Render time, so the bands stop when paused.
   Zoomed out to finer frame pixels (`Renderer::fine`, frame pixels to a pixel of the player's
   setting, set by `Session` before each render) a streak is `3 x fine` long and one pixel wide,
   `fine` times as many fall, and a splash is `(fine + 1) / 2` square, so rain looks as heavy at
   every zoom; splashes land anywhere on the frame however large (2026-11-19).
6. **Light** — ambient day/night colour (greyer in rain, bright in a lightning flash), plus warm glow from fires, doors (with a spill down
   the path in front), a baker's oven and the watch's lamps, cut into dithered bands, plus a vignette. Embers and lit doors ignore darkness.
7. **HUD** — drawn last, in PixelLab's bold font (*UI art*).

### The painted world (`src/painted.rs`, since 2026-12-05; the game's one look since 2026-12-10)

**The standing world kept** (since 2026-12-07, `painted-far-plan.md` phase B step 2; not with
`--ground-each-frame`, never in the unpainted look): while painted, `Renderer::render` does not
run `world_pass` over the frame but keeps what it makes in tiles (`render/kept.rs`, `Kept`:
`KEPT_TILE` frame pixels a side, at their place on the map modulo the buffers' size; made again
when a building or strip in them changes, when a fire flickers, and in turn every `KEPT_ROUND`
frames) and fills the frame from them; the land's masks are made a tile at a time
(`painted/ground.rs`, `Ground`) into textures laid out the same way, read by the shaders at the
uniform `kept`. The interface's layer is a tracked frame (`Frame::track`, `marks`, `wiped`):
`Frame::clear` clears only the squares of `MARK` pixels drawn on and the window's `Sparse`
(`src/sparse.rs`) hands the card only those that differ from what it has. Kept
(`Renderer::keeps`: painted, asked for, the window fogging the frame), **the world's frame is
such a layer too** and holds only what is drawn after the standing world - what moves;
`clouds_pass` and `light_pass` go through the squares drawn on only. The standing world's
solid pixels are the tiles' on the card (`Ground::base`), drawn over the painting by
`painted.rs`'s `SOLID`; the light on both is the card's (`painted/lit.rs`, `LIGHT`: the tiles'
own light `Ground::light`, the clouds from their noise, the hour's light, the lamps
`light::lamps` added up in `Lit::glow`, the murk; phases C and D of the plan). The magnified
view's doubled frame (`Session::frame`) is written whole and not tracked. A pixel drawn after
the fog (`Frame::after`) is marked whatever was under it. `src/probe.rs` times the stretches of a frame for
`--measure` (`running.md`).

The ground, the roads and the trees painted, drawn by the graphics card under the frame
([painted-plan.md](painted-plan.md)). Always on in the window since 2026-12-10 (the owner; F3,
the settings row and `--painted` gone): `painted::ready` goes to `Session::painted` every frame, and on to `Renderer::painted`: at every zoom and magnified
(the window passes `Painted::draw` how many of its pixels a world frame pixel is, 2 magnified).
The title's town is painted the same way (since 2026-12-10, [painted-title-plan.md](painted-title-plan.md)):
`main_loop` sets the scene's renderer as a game's (`painted`, `gpu_fog`, `kept`), and draws the fog's
squares, the painting and the painted people for `world` - a game's game, view and renderer, or the
title scene's (never magnified; no sight squares, so no fog). Going from the title to a game
leaves nothing of its town behind: a kept tile's stamp is counted over every `Kept` there has
been, and the woods' pieces are made again for another seed or size.
- **Holes in the frame:** with `Renderer::painted` the frame is `hollow`. `world_pixel` leaves a
  pixel open (alpha 0) where the painting shows: canopy; grass, dry grass, dirt, road, rock
  (coal and iron too, since 2026-12-05), sand, gravel and paving with no cover
  (`painted_ground`); water - a lake's, the sea's, a
  stream's thin top - but where `glint` draws it bright (surf, a trickle, rain); what stands finished of a
  wall, stakes, a moat's water or a bridge in view (`cut` 2, `strip_cover`: masonry and flags,
  stakes and their earth, the moat's water, deck and rails; not a wall's stairs, a moat's
  banks or a trench); and what stands up of a painted building (below), but
  embers, ash where a fire has charred it and, at night, a lit door, window or rune. An open pixel's colour is not a colour but
  the light on it: white, shaded by the slope and the frame's shadows; the light pass multiplies
  it by the ambient and the glow, smoothly (no bands, no dither) and with the vignette; clouds and fog
  multiply it as they do any pixel. `Frame::blend` at no alpha changes nothing (since 2026-12-06:
  a puff in its last moment, `(1 - t)^1.3 x 150` under 1, laid its grey 206 on an open pixel and
  left it open, so the painting there was lit by the grey - a puff-shaped shadow some 20% dark,
  held still while paused; the owner: "still some shadow artifact on the running game").
  `Frame::blend` onto an open pixel of a hollow frame sets the
  colour and the alpha it is blended at, so tufts, flowers and smoke stay as they were drawn,
  and keeps the light that was there in `Frame::under` (since 2026-12-06; emptied each frame by
  `clear_under`; magnified, the world is drawn into a frame of half the size and its `under`
  copied up with its pixels, block by block - till the same day it was not, and the painting
  panicked on the window frame's empty one). The light pass lights that kept light as it lights an open pixel, and the
  window's light (`Painted::light`) takes it under a see-through pixel. Before, it took the light
  of the open pixel to its left on the row, often a building's shadow, so a fading puff left a
  streak of shadow on the painting (the owner: "Smoke has some artifacts in the end of it , it
  goes into shadow like looking"). A second blend onto a see-through pixel stacks over it, each
  covering its share, so its alpha grows. Before, the colours were mixed and the faint alpha of
  the first was kept, so a selected building's green all but vanished under smoke (the owner:
  "the green overlay disapears where there is smoke").
  `world_pass` also fills `Renderer::dirt`, a byte a frame pixel: how bare the ground there is
  (dirt and road 255; worn ground from `WEAR_TRAMPLED`, 0, to `WEAR_PACKED`, 255); and
  `Renderer::woods`, the crown there (`World::canopy`: 1 + its kind x 3 + its shade) where the
  pixel is open, else 0; and `Renderer::land`, the window's texture for its ground there
  (`land_of`: 0 grass and earth, 1 to 4 rock, sand, gravel, paving, 5 and 6 shallow and deep
  water, 8 the sea; a moat's water 8, a strip 7; `field_of`: each crop young, growing and
  ripe - wheat 9 to 11, potatoes 13 to 15, hemp 17 to 19 - stubble 12;
  snow 20; a coal seam 21 and an iron vein 22). A crop, stubble, a garden and a work floor (`M_YARD`) are open too; a work floor
  and a kitchen garden's beds are bare earth there (`dirt` 255), the garden's plants drawn
  over it one by one before the buildings' pictures (`PLANTS`, `Painted::plants`, from
  `garden_plants.png`: rows along each built cottage in view, those on a bed's pixels, the
  rows bent by a noise over the garden, `GARDEN_BEND`, their gaps uneven by `GARDEN_SLACK`,
  each plant's size by `GARDEN_SIZES`; through the year by `Clock::garden` - how far the
  gardens stand, 0 to 1 up through spring and down through autumn, none in winter - and
  `time::garden_plant`, each plant's own stage from a hash of it: not there at 0, its side
  down to `GARDEN_SMALLEST`, and dying back, browned toward `GARDEN_WITHERED`; the frame's
  garden pixels the same way, bare earth, `Pal::withered` or the green, fruit only on a
  full plant). Nearer than `config::FIELD_ZOOM` a crop is
  marked as tilled earth (`dirt` as the ground under it, `land` 9, whatever the crop and its
  stage) and stubble as 12: the window lays the earth's picture there, tinted `SOIL` and
  `STRAW` (the wheat pass's four textures all the earth's), and over it each farm's plants
  (`field_rows`, from `field_plants.png`, cut by `tools/field_plants.py`): for each crop the
  farm grows a grid of rows along its `Pose` (`dx`, `dy`), `CROPS_LAID` apart, every place
  moved across its row by a slow noise shared with the rows beside it (`ROW_BEND` over
  `ROW_WAVE`), one of its own row (`ROW_WOBBLE`) and a bow over the field (`ROW_BOW`); a
  plant where the cover under the moved place is that crop (its stage's picture) or, on the
  first crop's grid, stubble (a tuft), and the land is the farm's (`sim::land::owns`, as the
  game splits it); a piece of furrow half a row on. A farm's list is kept (`Painted::rows`)
  and made again every `ROWS_EVERY` frames, each farm on a frame of its own, on every core
  (paused too: a site or a wall laid over a field while the game stands still takes its
  plants within that many frames); drawn as meshes of up to 800 quads, the furrows first (none from zoom 2 out), tinted
  as the roofs are by the light. Stubble's tufts are left out while snow lies (`Clock::snow`
  from 0.5): the frame snows stubble over and leaves a standing crop bare, so a crop keeps
  its plants. Measured on this VM (4 cores, no graphics card, 1280 x 720, the 100-house town
  with 14 farms and some 8,500 plants and furrows, the game running): this part 0.2 ms a
  frame, 0.8 at worst; the whole painting 11.4 ms at 1 world pixel to a frame pixel against
  10.8 with the tiled pictures, 3.5 against 3.2 magnified, the same at 2 (23.5) and at 4
  (10). From `FIELD_ZOOM` out the fields are their tiled pictures (below),
  `LAND`'s `blur` taking them `FIELD_BLUR` mip steps coarser. **Snow** (part 6): `world_pixel` also says whether the
  frame would have drawn snow on an open pixel - open ground where `snow_lies` unworn (a
  stone road in its joints only, `cobble`, from `Pal::snow_road`, as the frame's), stubble
  and a garden as the frame whitens them, a cold roof (`takes_snow`, its warmth in the wear
  layer as the frame's) on two pixels in five where the frame dusts it, and the ground under
  a crown where the frame whitens the crown (`Pal::snow_canopy`) - and `world_pass` gives
  such a pixel code 20, whatever its ground. Trodden snow (from `WEAR_TRAMPLED`, and a stone
  road's) is open with less light (210 of 256), so the painted snow is greyer there.
- **Walls, stakes and bridges** (painted, since 2026-12-05): `painted_strips` lists in
  `Renderer::strips` each line (`Game::lines`: a wall's, stakes') with a sample in view, and
  each finished bridge (`Strip::Line`, `Strip::Bridge`), and marks the pixels of their
  finished sections' pieces (`Building::line`) and of the moats in view 2 in `cut`, where no
  picture has marked it 1. A corner's turret is not marked (since 2026-12-07; any wall's
  corner, for a join's turret lies mostly on the other wall): the strip is only as wide as
  the wall, so the turret stays the frame's, as wall stairs do.
- **Buildings** (`render/pictures.rs`, since 2026-12-05): `PICTURES` lists each building
  picture - its kind, its form (a cottage's shape, `Pose::house_shape`; any other kind's
  layout, `Pose::layout`) and a home's roof (`Building::style`, the tier less one), how many
  world pixels it spans, its PNG's name (`painted::file`; a `static`: as a `const` each use
  built in a copy of all 76). Each was
  painted over the building's plan at its first pose (dx 0, dy 1, not mirrored), the pixel the
  pose stands in at its middle. `pictures::placed` gives a building's picture, if there is
  one of it as it stands - finished, or a site's (since 2026-12-05; not of a `laid` kind),
  with `Placed::built` the share of its work done (1 finished): its middle (half a pixel up and left of the pose, turned
  with it), its turn `atan2(-dx, dy)`, mirrored when `Pose::mirror` and a cottage's own flip
  differ. Before `world_pass`, `Renderer::render` lists those in view (`Renderer::placed`) and
  marks their footprints' pixels (`Pose::pixels`), but the work floor's (`Pose::floor_part`),
  in a frame-sized mask that `world_pixel` leaves open where the building stands up
  (`stands_up`: roofs, walls, chimneys, ovens) but not on a yard (`floor`); its beds, yards and
  what is round it (a kitchen garden, a woodbox, a porch, things by a door) stay the frame's.
  A site's footprint, all of it, is 3 in the mask: open wherever it stands up (its earth
  `M_SITE`, its frame `M_FRAME`, the pixels already built), but embers and ash, and bare earth
  there (`dirt` 255). The window trims each picture to its footprint in its layout.
- **The window** (`app.rs`): after the clear, `Painted::draw`, then the frame over it through
  `Painted::over` (below). `draw` makes the light texture first: each open pixel's colour, each
  solid one given that of the nearest open pixel to its left in its row (so the light runs on
  under it), and in the alpha `dirt` softened over the 3 x 3 round each pixel. Then:
  1. The ground (`GROUND`): a quad over the frame; grass and earth (`assets/painted/`, 512 px,
     mipmapped, repeating every `PAINTED_TILE` world pixels, the earth set off from the grass),
     mixed by the light texture's alpha and a 64 px noise (`tone`) that also brightens and
     darkens the grass in broad patches; each scaled by `grass_season` and `earth_season`
     (`palette::turned`: the frame's `GRASS` and `DIRT` keys now over summer's, the pictures
     being summer's) and by `palette::soak` (the frame's wet ground, `Weather::wet`). The view's corner goes to the shader less whole lots of
     5 tiles, to keep its numbers small.
  2. The land (`LAND`) and the water (`WATER`), each a quad over the frame where any is in
     view: `shares` softens `Renderer::land` as `dirt` is into two textures, each code's
     share of the 3 x 3 round each pixel in a channel (rock, sand, gravel, paving; shallow,
     deep). `LAND` mixes the four textures (`assets/painted/`, 512 px for `PAINTED_TILE`) by
     them and lays them on by their sum, its edge ragged as the earth's (the tone's fine
     noise). `WATER` takes each water texture twice, at `PAINTED_TILE` and 1.25 times it,
     drifting apart by `Renderer::time` (the world's own: still while paused), wrapped to
     whole lots. `shares` fills `LANDS` (6) textures, four codes each - only those of the codes
     in view, and a pixel whose 3 x 3 is one code at once (2026-12-05; its bytes worked out
     once a code since 2026-12-06) - and says which codes are in view: each pass is drawn only
     then. They are made again only when `Renderer::land`, the frame's size or the veins'
     reach has changed since (`Painted::made`, since 2026-12-06): a view standing still keeps
     them, and their upload. **Coal and iron** (since 2026-12-05, the
     owner: "make it half rock and make coal part of it, more like veins") count as rock in
     the rock's channel, so the rock lies under them with no seam between; their own texture
     (`ORES`, the sixth) holds the coal's and the iron's share spread over the square
     `ORE_FADE` world pixels round each pixel (`spread`, a box blur across and down, the
     frame's edge pixels taken again past it; since 2026-12-06 a window sliding down each
     column as across each row, a band of `SPREAD_BAND` rows to a core, a band with none of the
     code near left at none, its rows kept from frame to frame in `Veins`) and the rock's share. The `ORE` pass, after
     the land's, lays `Painted::ores` over the rock: each the rock's picture twice across and
     down (`ORE_TILE`, twice `PAINTED_TILE`, so it matches the rock texel for texel), veins
     drawn through it when the painted world is made (`veined`, from a noise that repeats
     with the picture, `wrapped` and `layered`): two families of wavy bands running one way,
     roughly parallel (the strata), and fine veins wandering between, each as wide as a
     second noise says - coal near black with the rock's grain and a glint, the rock round it
     a little darker; iron rust red, mottled, staining the rock round it. A texel's alpha says
     how far into a seam its vein holds on (1 on bare rock, a broad band's core the most):
     `ORE` shows a texel where alpha plus the seam's spread share passes 1, sharply, so toward
     a seam's edge its veins thin out, the finest first, and the broadest run a little into the
     rock round it - never past the rock (its share). Tinted as the rock. The fields are three more `LAND` passes, a
     crop's looks each (`assets/painted/wheat_*` and stubble, `potato_*`,
     `hemp_*`), repeating every `FIELD_TILE`; each pass its own material, as macroquad keeps a
     material's textures with it, not with each draw (one material drawn twice draws both
     with the last textures given it). `LAND`'s `keep` picks which of a texture's four
     codes a pass lays: hemp's pass leaves the snow (20, in the same texture). `tint_a` to
     `tint_d` scale its four textures: the land's rock, sand and gravel by
     `palette::turned` over spring's (`ROCK`, `SAND`, `GRAVEL`: they were graded to spring's
     colours) and all four by `soak`; the crops' and the snow's by 1. `WATER` lays
     the sea's and a moat's water (8) as the deep, and turns the shallow and the deep to
     `assets/painted/ice.png` by `palette::ice` (`Pal::ice`: the frame's ice coming and
     going with the season's changes).
  3. The strips (`STRIP`): along each of `Renderer::strips` a mesh of quads - every fourth
     sample of a line (2 world pixels), a bridge's two ends - as wide as it
     (`wall::width`, 17 for a bridge), its picture (`assets/painted/wall`, `stakes`,
     `bridge`) repeating along every `STRIP_REPEAT` world pixels, the picture's top on the
     line's `outside`; in pieces of up to 800 quads (macroquad's 5,000 indices a draw). Its
     vertex shader passes each point's place on the screen, where the fragment reads the
     strip's share from the water's texture and shows the strip by it, as the land's edge.
  4. From `FOREST_ZOOM` out, the woods (`FOREST`): a quad over the frame, a second texture of
     the frame's size giving, softened over the 3 x 3 round each pixel as `dirt` is, the share
     of each kind of crown (oak, birch, spruce) and how lit they are; each kind's wood
     (`assets/painted/forest_*.png`, 512 px for `FOREST_TILE` world pixels, mipmapped,
     repeating, made by `tools/forest_tiles.py`) mixed by those shares, brightened and dimmed
     by the light (0.6 to 0.95) and a broad noise, laid over the ground by their sum. The oak
     and the birch wood are the look before and after the nearest season's first moment
     (`turning`, `LOOK`: spring and summer one look, then autumn, winter), the one after mixed
     in by `turn` over the day round it. The trees
     one by one (7 and 8) are not drawn there. (Since 2026-12-06 only with
     `--trees-each-frame`: the woods from afar are the kept trees too, below.)
  5. The buildings in `Renderer::placed`: each picture, trimmed at load to its footprint at the
     first pose, kept whole a pixel past it and at half the next (`trimmed`: a cottage's kitchen garden was painted
     behind it, and is the frame's to draw wherever it is; a picture painted past its footprint
     loses what lies out there - the town hall's north arm, painted 7 px longer than its
     footprint, lost its stone end and looked cut off till 2026-12-06; the tower's, painted 29% larger than its
     footprint and without its three middle merlons, lost 18% of itself, its turrets and walls cut, till it was
     painted again over its plan the same day), turned and mirrored; wet, darker
     by as much as the frame's roofs (`0.3 + 0.7 * soak`). A site's, from the picture's top
     down to `Placed::built` of it (the source rectangle that far, turned about the whole
     picture's middle, `pivot`), and the next `SITE_AHEAD` (8%) of it at 35%.
  6. The snow (code 20, `LAND` with `assets/painted/snow.png` at `PAINTED_TILE`, `keep` its
     channel only), after the buildings - so it lies on their roofs - and before the trees'
     shadows, which fall on it.
  7. The trees' shadows by day (after the buildings, so they fall on roofs too): each tree's picture in black at 38%, moved the way the frame's
     shadows fall (by the hour), longer when the sun is low.
  8. The trees: every standing tree in view (`World::standing`, by `TREE_CELL`) and a crown past
     its edges, from one 1,024 px atlas made at load (`cell_of`: a kind to a row, a picture to a
     column - summer's at the left of the top four rows, autumn's at their right, winter's
     below; each picture 112 px in a 128 px cell, its see-through pixels given its mean colour
     so its smaller copies keep no fringe). Kind, picture and turn come from a hash of the
     tree's place; its look is the season's (`LOOK`); within half a day of a season's first
     moment (`turning`: not the first spring's, a new game's) it fades to the next over a
     quarter of a day at a moment from a second hash of its place (`fade`): both looks drawn,
     the barer whole and the leafier over it by its share, their shadows each by its share.
     **Kept on the graphics card** (2026-12-06, `painted/woods.rs`, `painted-far-plan.md`
     phase B; `--trees-each-frame` draws 7 and 8 a picture a tree each frame as before, and
     4 from afar): the map in pieces of `WOODS_PIECE` (256) texels at the density of one step
     of the zoom ladder (`Key`: 64 world pixels across at four screen pixels to a world
     pixel, 256 at one, 2,048 at 1:8), each a render target the card painted with every tree
     on it, as 8 draws them. A frame lays the pieces in view, a quad each (`Woods::lay`),
     one to one; the processor draws a tree only when its piece is painted (`Woods::keep`):
     - **when** it is missing (first in view), when its trees have changed - each piece in
       view has its squares of the tree map summed again, `WOODS_LOOKED` squares a frame,
       on from the piece the last frame stopped in (`in_turn`), and is painted again when
       the sum differs (felled, grown, built over: nothing in the game or the saves tells
       it) - and when its look has (`Look`: the season's turn in 64ths of a day while the
       trees fade, one day in a season's eight - 32nds at 1:2, 16ths from 1:4 out; the snow
       in 32 steps);
     - **how much**: `WOODS_PICTURES` (24,000) tree pictures a frame over all pieces, a
       piece over as many frames as it takes (`Job`), the old one shown meanwhile; first the
       pieces in view with nothing to show, from the view's middle out (while there are
       any, those only and `WOODS_BARE`, 240,000, a frame: a loaded game's woods fill in
       over a few frames - all in one, the game stood still for seconds), then those with a
       stand-in - another level's piece of the same ground, shrunk or stretched
       (`stand_ins`: a step of the zoom) - then the stale, and with a quarter of the share
       the pieces a piece round the view and the next level out (so a step out finds its
       pieces painted). `WOODS_KEPT` pieces at most, the longest unseen dropped;
     - **the shadows** turn with the hour and are not in the pieces (painted in, every piece
       in view was painted again each time the sun moved: at 1:2 the painting never rested).
       A piece nearer than `FOREST_ZOOM` has a second target, its trees' shapes as dark as
       their shadows, the trees sorted by size into its four channels (`SIZES`, `SHAPE`);
       laid before any crown, each piece a shadow's reach beyond its edge (`REACH`), the
       shader (`SHADOW`) reads each channel its size's radius times the sun's lowness back
       toward the sun and darkens by all four, as black pictures over each other did. A
       shadow lies up to 0.6 world pixels times that lowness (0.35 to 0.95) from where a
       tree of exactly its size cast it (16 sizes, four channels);
     - **the picture**: at four, two and one screen pixel to a world pixel and at 1:2 as
       before but for the shadows' edges (the owner's autosave at 3840 x 2070, kept against
       each frame's: a mean of 0.02 to 0.15 levels of 255 apart, single pixels up to 64 at
       crowns' and shadows' edges). From 1:4 out the woods are now the same single trees
       grown small, not `forest_*.png`: no swap of one picture of the woods for another on
       the way out.
     A spruce's is summer's all year. A crown is `r * PAINTED_CROWN` across.
     The trees are drawn with `TREE`, `OVER` whitened by `Clock::snow` where a picture is
     lit (its brightness, broken by `tone`), as the frame whitens its lit crowns most; a
     shadow, drawn black, stays black. `FOREST` whitens the woods from afar the same way by
     how lit their crowns are.
  9. The light and the fog (`SHADE`): all of the above is drawn to `Painted::painting`, a
     render target of the window's size, cleared black; `SHADE` lays it on the window
     multiplied by the light texture and fogged as `render::fog::fogged` fogs the frame, by
     `FogShade`'s texture (`src/fog_shade.rs`, made once a frame by the window for the
     painting and the frame alike; `Painted::fog` till 2026-12-06) - the sight squares over
     the view, how well each is seen (red) and
     whether it is explored (green), smoothed between their middles as `fog_pass` does.
     `fog_pass` leaves a hollow frame's open pixels alone (since 2026-12-05: before, the
     light was fogged, which dimmed the painting but left its colour).
- **The window's alpha:** partly see-through pixels drawn over the painting with the usual blend
  would lower the window's alpha, and a browser page composites its canvas by it (pale rings
  round the trees, the page showing through). So the buildings, the trees and the frame are drawn with `OVER`:
  the usual blend for the colour, the window's alpha left as it is.

## Tunables

Every number that shapes the game lives in `src/config.rs`.

## UI art

**What the UI draws again every frame is kept** (2026-11-24): a plank or a plaque
(`art::wood_box`, `art::plaque`) fills its whole box, the same at the same place, so `art::kept`
keeps its finer pixels by what it is and where and lays them back a row at a time
(`Frame::blit_fine`; taken with `Frame::copy_fine`, only where the piece was drawn whole; all
let go once 32 MB are kept). `library_frame` keeps its ring's pixels for each size of frame
(64 sizes at most): before, it looked at every pixel inside the frame to draw its rim. The
minimap's picture, made again every `MINIMAP_TICKS`, is laid the same way. `Frame::paint_fine`
copies a solid colour straight over what is under it, and an icon is scaled by stepping along
its piece, not by two divisions a pixel. Nothing of this changes a pixel.

The UI's boxes are drawn in code (since 2026-11-20) in the look of the owner's component
library (`dokumentation/ui-art/component-library.png`), its palette in `art::pal`:
`panel_box` (`art::board`: dark planks standing side by side, a wood band lit on its top and
left, a gold trim, gold brackets at the corners), `note_box` (the same in the lighter "card"
wood, a thinner band), `button_box` / `chosen_box` (`wood_box`: a plank with a bronze rim and
gold studs; `Tone::Lit` brighter and ringed in gold, `Pressed` darker with its bevel turned over
- also the plaques set into the bars - `Disabled` grey stone) and `slot_box` (a near-black
recess: fields, bars' grooves, a producer's recipe band - filled from `Game::batch`, which gives a
workshop's, a mine's or a charcoal kiln's recipe at the place's own pace and its ring - a
workshop's its one batch (`Building::dig`, 0 to 1, which every worker at it adds `1 / ticks` a
tick to in `process` at their own pace, `shop_ticks` over their mood, the batch made and the ring
emptied at 1; since 2026-11-25, each worker's own `work` counter before), a mine's over its batch,
the units dug toward it (`Building::dug`) and the work into the next (`dig`), MINE_BATCH a ring),
and the widgets: `slider`, `toggle`,
`checkbox` (rimmed in the buttons' bronze, warm gold `TRIM` when pointed at; a field's pale
`TRIM_LIGHT` read as white there: the owner, 2026-12-06), `dropdown`, one-colour `glyph`s (`CHECK`, `CROSS`, `PLUS`, `MINUS`, `ARROW_DOWN`), the
`warning` and `ok_sign` signs, and `green_button` (the wall window's BUILD). A panel's X is
`Session::close_x`: drawn at `close_spot` in the panel's top right corner, it keeps its box and
what it closes (`Close`) in `Session::closers`; the next frame's press on one closes that panel and
is taken out of the input, so nothing under it reacts. Beside it `close_x`
draws the panel's pin (`art::PIN`, kept in `Session::pins`; 2026-11-24): pressed, a panel is pinned (a
bit for its `Close` in `Session::kept`, not saved), and `keep_pinned` - run after the keys and again
after the clicks, against `open_panels` taken at the start of the frame - opens again each pinned panel that
anything but its X closed (one showing a company, a villager or a good may be turned to another).
A building's card pinned is held instead (`Session::held`, `Close::Held`): `held_card` draws it
where it would be pinned, `pinned_card` the other card just left of it (not past the left-hand
buttons); the mouse works the card it is over (`card_i`, the one drawn on top where they
overlap), each card scrolled for itself (`Session::card_scroll`); an order goes to the card it
was clicked on (`order_card`); the garrison, planner and plan panels follow either card, the plan
(not pinned itself) only while the hall is the only building open. Dragged panels (`Panel`: the
town screen, the work order, the war panel, the town plan) keep where they were put in `town_at`,
`orders_at`, `war_at` and `plan_at`. The settings page is `menu::SettingsPage` (its rows' widgets, a slider following the held
mouse; seven rows of `SET_ROW`, 14 UI pixels since 2026-12-05 - the pixel size's dropdown, the
first row, gone since 2026-12-06 - so the page fits a 1280 x 720 window's 180); the game
menu's two ways out ask first (`menu::Confirm`, `Page::Confirm`); the notices under the top bar
are toasts (the card wood, a sign, the words, an X on a `button_box` at `ui::note_close`, halfway down the right side); badges are `art::badge_box` (the `ok_sign`, `danger_sign` and `info_sign`), `count_badge` (the
dead on the map, beside the war button) and `sign_plate` (under each status overlay sign, ringed
red for a fire or a building down, gold for the rest); the HUD's top bar, clock and build menu board are `art::plaque`s (a gold rim lit on its top
and left round a dark inset, gold corner studs) and the minimap sits in a `board`; the war and town panels' steppers, fields,
rules and sliders use the same pieces (`ui/army.rs`). All writing is cream on the wood
(`ui::INK` = `pal::TEXT`, titles in `pal::ACCENT`). `--scenario style` draws every piece in
every state on one sheet. Pictures - goods, buildings, signs, tabs - are still PixelLab's
(`tools/pixellab.py`, token in `PIXELLAB_SECRET`, never printed), built in with `include_bytes!`
and decoded once, cropped to their painted part.
Goods icons (`assets/ui/goods/`, one per `Cargo`, in `Cargo::ALL` order in `art::GOODS`) are
64x64 as generated, take `art::ICON` (16) UI pixels in the layout, and are drawn in the UI
layer's finer pixels at their full 64x64 (`art::goods_icon`; `Sprite::fit` crops each to what is
painted and centres it, never enlarged). The top bar draws them, and its own pictures
(`art::Pic`, `assets/ui/top/`), at `art::TOP_ICON` (8): fitted once to 32x32, half size. Its
plaques are `button_box`es sized to their figures; the speeds are drawn by `art::play`. To remake one: edit its line in
`tools/goods_icons.txt` and run `python3 tools/pixellab.py pixflux assets/ui/goods/NAME.png 64 64
"pixel art inventory icon of DESCRIPTION, single item, large, filling the frame, centered, dark
outline, no background, no text" SEED`.
Build menu pictures (2026-11-19, the owner: "rework the icons for the bottom menu buildings";
they replaced 12x12 pictures drawn by hand in `ui.rs`, most of them a good the building makes):
one per menu entry, `assets/ui/buildings/`, the building in three-quarter view, generated at
56x56 from `tools/building_icons.txt` (the command is at its top). `art::BUILDING_NAMES` lists them
by name, and `ui::menu_picture(tool)` finds an entry's by the name `picture_name` gives it, whatever
the menu's order; a test in `ui.rs` fails if an entry has none of its own. They take
`art::BUILDING_ICON` (14) UI pixels, one finer pixel to a painted one, in the 16-pixel rows; a
category tab has a picture of its own (`art::TABS`, `assets/ui/tabs/`, `tools/tab_icons.txt`). A
new menu entry needs its line in the text file, its PNG, and its name in `art::building_pictures!`
and `picture_name`.
The status overlay (`ui/status.rs`, 2026-11-19): `Session::trouble` gives a building's worst
trouble and its line - `Trouble::Sign` (`art::Sign`: fire, damaged, no workers, full, cold,
disabled; 48x48 PixelLab pictures drawn at `art::SIGN_ICON`, 12) or `Trouble::Short(cargo)` (the
good's icon, `art::goods_sign`) - by the same checks as the cards. While `Input::status` is held
(`Action::Status`, R), the world frame is dimmed to three fifths after drawing, and
`draw_troubles` puts each sign over its building in the UI layer, the line of the one under the
mouse as the note.
Text (since 2026-11-20) is PixelLab's bold 12-pixel font (`generate-font-pro`, the owner's pick
"A" of four; `assets/ui/font/a_bold12.png`, its 80 glyphs cut by `tools/font_atlas.py` into
`render/font_atlas.rs`: each glyph's width and rows; `EXTRA` holds Å Ä Ö å ä ö made from its own
letters for the website, not drawn by the game). `render::font` draws it in the UI layer's
finer pixels at `FONT_SCALE` 2 (two screen pixels a font pixel), each letter its own width
(`advance`); the marks the font lacks (`> # & < [ ] ...`) come from the old hand-drawn 5x7
(`font_glyphs.rs`, `tools/font5x7.py`) at three screen pixels a pixel, as tall as a capital.
`text_width` measures what `text` draws (the string in sentence case), in UI pixels, rounded up;
`width_as_is` a string as given; `pen_as_is` where the pen stands after one (where the next
piece of a line starts - the war panel's clickable words are drawn and hit-tested this way).
`CHAR_H` 5 for capitals, `LINE` 8 per line with room for descenders, `CHAR_W` 4 an average
letter, kept as a unit for gaps and columns. The UI's strings are written in capitals and shown
in sentence case (`font::shown`): a capital to begin and after `. ! ? :`; words with a digit and
single letters (keys) as written, "a" excepted. A string whose first word is in lower case starts
with no capital: `ui::wrap` gives the rest of a sentence broken between words so. `text_as_is`
draws part of a line already shown.
Building cards (`ui/card.rs`): `Session::card(i, pinned)` builds a `Card` for any building but the
laid ones and bridges - a store, a house, a site (`site_card`) or any other (`work_card`, from
`Game::recipe_of`, `Game::held`, `haul::supplies`, `Game::has_work`, `describe` and `details`)
- each with a title, coloured tags, lines, `Cell`s of good, amount, room and flow;
`Card::size` and `Card::cell_at` lay it out, `draw_card` draws it in the thin frame (hover) or
the panel (pinned, `Session::pinned`, at the right). Since 2026-11-23 a pinned card has no
closing line: `Session::card_tip` gives the words for what is under the mouse - a good (as the
closing line did, with what it makes a day) or a row drawn as a picture (`Row::tip`: the
recipe, the workers, a capacity bar, an order's good) - and `ui::draw_tip` draws them in a note
box beside the mouse, kept on the screen (`icon-cards-plan.md`). Clicks on a pinned store's cells send
`Command::Flow` with the next setting; those of a store with targets are lines (`Cell::kept`, `draw_line`), their box
sending `Command::Bar` and their target `Command::StoreTarget`. They replaced the store panel.
A pinned store's card is one page under `Row::Heading`s (STORAGE, LOGISTICS: its cells, every
good it has room for); a logistics center's starts with `hauler_rows` (WORK: `Row::Workers` and
the upgrade's `Row::Button`; HAULING IN THE TOWN: `Game::hauls`' loads and `Game::haulers_free`).
Its haulers' places are `Building::hauler_places` (LOGISTICS_STAFF, twice upgraded, capped by
`staff`), which the hiring and `plan_logistics` use. (`Row::Tabs` is only for a
building with a panel of its own: the panel's tab and the card's, `Session::tabs`.) `work_card(b, i,
pinned)` builds every row, then pinned lays them out on one page under `Row::Heading`s (WORK, STATISTICS)
and its goods in two `Card::groups` (PRODUCTION, NEEDS), drawn as a grid of icons (since 2026-11-23,
`icon-cards-plan.md`; lists before): a good with room here shows its fill bar under its figure (a product
its rate a day in gold until 2026-11-29, when the owner took it off: the STATISTICS chart has it).
Since then too: the workers' stepper draws a person per place (`PERSON`, filled at work, up to
`PIPS_MOST`); the troubles are `Row::Signs` - the status overlay's `Trouble` signs on plates,
each with its line as its tip, words only for what has no sign (`sim::why`); STATISTICS is a
`Row::Days` chart per good made (`card::week_and_today`: `made_days`' last six days and today's
`made[0] - made_at_dawn`, today gold; the year's figure; its tip, and the outlined bar, the day under the mouse (`day_at`); a mine's
horses a `Row::Recipe` of hay with `Work::Horses` (pace +30% while `Game::horsed`, the ring the day's
fraction while fed); the good is `card::charted` - `output_of`,
or a forager's food, a hunter's meat, a fishery's fish - and the statistics panel's `Row::Tally`
the same) and a `Row::Marks` row (`Mark::Plan`: how many the town plan wants, `Mark::Allow`: the
player's most, gold). A pointed-at card (`Card::glance`) turns the signs back into lines.
Houses and sites (phase 2): `Row::Pips` (grown-ups, `Pip::Adult` - children no longer, since 2026-11-26; a site's
builders), `Row::Built` (a hammer and a bar), `Mark::Roof(tier)` and
`Mark::Rank`; the glance keeps the first `Pair` or `Pips` row, `Built` and the troubles.
The town screen (phase 3) is a `Card` too (`Session::town_card`, drawn by `draw_card`, tips by
`card_tip`): `Mark::Pic` (a top bar picture), `Mark::Good` (a small goods icon), `Mark::Child`,
and `Row::Stack` (a bar in parts); its WAR and WORK ORDER buttons are a `Row::Choice`, found by
`Card::choice_at` (lines of words till 2026-12-04). The war panel (phase 4) keeps its lines of words with clickable
parts (`WarLine`); its figures are lines of `card::MarkItem`s (`card::draw_marks`,
`marks_tip`, `Session::war_tip`), `Mark::Glyph` for its own pictures (`WAR_HORN`, `WAR_FLAME`, the
war map's alert signs). Phase 5: the statistics are a `Card` (`Session::stats_card`), a
`Row::Tally` a good (small icon, in store, seven small day bars summed over the buildings'
`made_days`, the year, and since 2026-12-01 the player's minimum target in a field at the right:
`Card::target_at`, typed as `Session::typing` kind `ui::TARGET_TYPING`, the good its index, set by
`Command::MinTarget` into `Game::min_target` - saved by good, `save::by_good`. The sim reads it
through `Game::under_target` - `plan::short_of` for the planned goods, the foragers', hunters'
and docks' own food (`plan::food_of`) in `work_wanted`, and `plan_places`, where a workplace with
work whose good is under its target wants every place - and `Game::kept`, the floor it puts under
`stock_aim`, `stocked_up`'s and the mines' keeps, `carpentry_but`'s and `arm_wants`' wants); `ArmyPanel` pieces can carry a `tip` (`ArmyPanel::tip_at`, lines split on
newlines). Phase 6: the town
plan's groups and the zones are `ArmyPanel::figure`s (`Look::Small`, `Look::Pic`, `Look::Tab` -
a build menu tab's picture), each with its tip. A tower's panel (2026-11-30) is figures too -
`Look::Gear` (the settings' gear, its training) - and `Look::Days`, its kills a day: the skull
(`art::pic_large`) by `card::draw_days`, the chart a workplace's `Row::Days` draws, its tip
`card::days_tip` (`ArmyPanel::draw` takes the mouse for the outlined bar).
PRODUCTION also lists every good in `Building::made_week`: it holds, per good made, today
and the seven days before; every place that makes something calls `Building::count_made(cargo,
n)` (which also counts it in `made`) or, for by-products `made` leaves out, `note_made`, and the
dawn pass turns the week on a day. `Row::Workers` is the workers' stepper, clicked through `Card::step_at` into
`Command::Staff(i, most)`: `Building::staff` (None: as the plan wants), which caps `places()` -
hiring stops at it and those over it are let go as when the plan wants fewer (`card::staffed`
says which kinds have one). The card's star (`Card::star`, left of the title, `star_at`) sends
`Command::Prioritise(i, on)` for a built workplace - `Building::first` - and `Command::Star` for
a site (a switch across the card, `Row::Toggle`, until 2026-11-23), and for any piece of a wall
or a moat, built or not. A laid piece's card is its whole line's (`card::line_card`, since
2026-11-27; none before): pieces standing of all, builders at any of them, the work done of all,
each good any piece takes brought of the total (needed resources, since 2026-11-29; left of the total before), and the star while any piece goes up. `assign` lists such a workplace's free places
with the night watch's (rank 0, ahead of every trade) and never draws its people away;
`plan_places` ends by setting its `wanted` to all; `recruit_from` takes its people last.
Beside the star, a built workplace's switch (`Card::off`, `off_at`, the `POWER` glyph; since
2026-11-30) sends `Command::Disable(i, off)`: `Building::disabled` makes `places()` 0 - so
`assign` lets its people go as for any surplus - `Game::work_wanted` false, `haul::supplies`
nothing but its horses' hay, and `why` `Why::Disabled`; the status overlay's `trouble` gives it
`art::Sign::Disabled`. The plan founds no more of a trade while one of its kind stands short of
hands (`plan_short`'s `full`), so a disabled workplace is never replaced. It and `first` exclude
each other: each command clears the other.
`Card::groups` splits a card's goods into named groups
(a store's by `card::group_of`); `Card::cell_spots` lays the cells out, a grid per group under its name, for
`size`, `cell_at` and `draw_card` alike.

**The work order's panel** (2026-11-23; `Session::orders`, `orders_panel`, `order_hit`,
`draw_orders`). `OrdersBox` lays the trades of `Game::order` out in as many columns as it takes
to stay above the build menu's tabs; each line ends in two `ARROW_B` buttons, `OrderAct::Up` and
`Down`, which apply `Command::Promote` and `Command::Demote`. It opens from the town screen's
WORK ORDER button or the available workers on the top bar, beside the town screen where both fit
and else over it - the town screen under it takes no click (`on_people` is false under the
panel). `Session::work_order_arrows` gives the arrows' places to the tests.

## Food cuts (2026-11-19)

Milk is gone (the owner, to have fewer goods): `Cargo::Milk` removed, every `[_; GOODS]` table
one shorter, `YARD_GOODS` and `Building::yard` one slot shorter (meat, hides, honey, yarn, hay;
code and tests that name a slot by number shifted down one). `tend_herds` gives cattle and sheep
meat at milk's old daily rate. Honey is no longer food: out of `Cargo::EDIBLE`, `MEALS`,
`READY_FOOD`, the houses' and markets' trades and the town hall's store; kept for the brewery,
and shown in the top bar's other goods.


## The white "who lives and works where" lines (2026-11-19)

A click sets `Session::linked` (`Link::Building(i)` for a house or a workplace, `Link::Npc(id)`
for the nearest visible villager within 6 px times `view()`). Each frame `Session::make_links`
turns it into `Session::links`: segments in the world framebuffer's pixels (as floats, scaled
by 2 when magnified). The window (`app.rs`) draws them with macroquad's `draw_line`, one physical
pixel thin, after the world's texture and before the UI's, so the panels cover them. The
headless `ui` scenario draws them one pixel thin into its shots (`ui_linked_*`).

## Badges (2026-11-19)

`src/ui/badge.rs`: `Session::draw_badges` draws, on the UI layer in its finer pixels (one to a
screen pixel), a disc with a one-colour bitmap icon (`HAMMER`) and a ring filled
clockwise from the top. Called each frame before the status overlay with the building under the
mouse: a hovered site's (`progress / build_work`).


## Why something is not working (`sim/why.rs`)

`Game::why(i)` gives each workplace and site one reason: at work, evening, winter, not needed,
no workers, disabled, workers with nothing to do, the fields growing, short of an input, full,
nothing in reach, a site waiting for what it is built of, or for builders. The cards show those the
rest of the card does not say (workers there and nothing to do, not needed or nothing in reach; a
site holding its material and nobody building it); the save
inspector (`headless::inspect`) lists them all; the tests assert them
(`dokumentation/testing-plan.md`). Full means its yard is full (`Building::yard_room`); a
workplace with no places wanted and a few units left is not needed (2026-11-24); a horse farm not
breeding is not needed, or short of hay with its pair unfed (its `stored` counts toward the next
foal, so `Building::made` is nothing there). `--scenario audit` (`dokumentation/workplace-audit.md`)
asks every workplace each working hour for a year and sums the answers by kind.

**No room in the stores** (2026-12-07, the owner's: a tannery by yards full of hemp read NOT
NEEDED NOW, its leather target 100). `Game::no_room_for(i)` names what a workplace makes when the
town holds as much of it as the stores have room for (`count` against `capacity`; a workshop's
room with what taking its input out frees, `room_made`, as `can_process` asks). `why` gives
`Why::NoRoom(c)` - "NO ROOM IN THE STORES FOR LEATHER" - ahead of not needed, full or idle (a
short input still first), and with its places let go; the card shows it in place of NOT NEEDED
NOW and of FULL - WAITING FOR CARRIERS, and the status overlay marks the building with it. The
tannery's own rule now goes by `can_process` too: before, it counted the free room alone, and with
every yard full a tannery never began, though each hide it took from a yard freed the room for its
leather.

**Nothing within reach** (2026-11-28). `start_work` finds a forester, hunter, forager or hay
cutter a spot (`find_tree`, `find_forage`, `find_grass`); with none it sets the building's
`bare_till` (`BARE_TICKS`, two hours; not saved) and the villager waits a moment. `Game::bare`
is true till then, and `has_work` is `work_wanted` (the old rule: something wanted of it) and
not `bare` - so `decide` treats its people as free hands, and `why` gives `Why::NoneNear(what)`
("NO GAME IN REACH"), which the card shows. The plan (`plan_places`' day of idling, the
"every maker busy" test before more are founded) goes by `work_wanted`, as before.

**A batch waiting for its metal** (2026-11-28). `process` draws a batch's `extras` (iron,
coal, bark) from the workshop's own goods when the batch is done; with them not there it now
waits a moment (`wait`) instead of thinking again every tick. `Game::batch_waits_for` gives the
extra a done batch lacks that is neither there nor to be had (`iron_spare` for the arms
smiths, the stores, a maker's yard): `can_process` is false then, so `has_work` is, and `why`
says `Short(it)`. `arming` asks for iron before shields as before swords and arrows.

**Felling a tree one cannot reach** (`chop`, 2026-11-28). A farm hand is sent at a tree from
the field with no way planned, walking by `drift`; `chop` uses `drift_round` for them (round
their own barn). Whoever is stopped short of the tree - `drift` sets the target to where they
stand - fells it from there within `AXE_REACH`, else thinks again; and nobody goes on felling
at a point with no canopy.

**Farmers round what is in the field** (`drift_round`, 2026-11-30, the owner's). Stopped by
their own barn, a farmer steps round it as before; stopped by anything else - a house, a market,
a stable beside the field - `way_round` looks for a way to the target (`Nav::search`, at most
`FARM_ROUND_CELLS` cells) into `Npc::round` (not saved), and `drift_round` drifts along it corner
by corner, no ground worn; with none, or blocked on it, they stop and work from there, as `drift`
does. Before, the step round the barn was taken there too: open, then the straight step blocked
again, and they stepped to and fro a pixel all day. `pick_field_spot` with no ground to stand on
leaves them where they are (it left the old target: a farmer come out walked back to their door,
at work). Measured by `tests/farm_stuck.rs` (running.md).

**No field on kept ground** (`Sweep::kept`, 2026-11-30, the owner's). At each farm's look at the
calendar (`update_farms`) the poses of the `keeps_ground` buildings in reach, sites too, are put
in its `Sweep::kept` (not saved); `plan_field` passes over their `Pose::owns` ground as over a
path, and `sow` skips it. Before, a pen's site (no fence yet) had a field sown over it - 760 px of
a pig farm's, 980 of a horse farm's - and a built pen's lane a few pixels.

**The status overlay** (`ui::status`, R held): `trouble` gives each building's worst trouble;
`draw_troubles` draws the signs and returns the one pointed at (a click pins its card);
`draw_trouble_counts` (2026-11-20) groups them by trouble into the strip under the top bar and,
on a click, moves the camera to the next of that group (`Session::trouble_next`); clicks there
never reach the map (`over_ui`). `Session::status_layer` (Tab while R is held) picks one of `status::LAYERS`;
`draw_layer` draws HAULING (from `Game::hauls`, loads in flight by `Npc::drop`, store fill),
and WORK (the jobless by home; workplaces short of hands, reached
or not by their field from a jobless door), with lines by `status::ui_line` on the interface.

## Locked buildings

`Kind::requires` (`sim/building.rs`) lists, for each kind that has any, groups of kinds: one of
each group must stand, built or a site - built, where `Kind::built_first` names it. `Game::locked(kind)`
gives the line for the first group unmet, or None. `Game::place` refuses a locked kind with it, so it
holds for the player's `Command::Place` and for every site `settle` marks; `settle`'s `afford` also skips a
locked kind before searching for ground, and founds a hay cutter when the horse
farm that waits on it is wanted. `place_built` (set-ups,
tests) is not held to it, and `Game::locks_off` (not saved) turns the locks off for tests of other
things. In the build menu (`ui.rs`) a locked button is grey stone (an unaffordable one keeps
its wood, its name in the warning colour), its tip gets the line, and `Session::pick` says the line
instead of taking the tool. `Kind::requires` lists only the kinds; the line ("BUILD A FARM OR A SHEEP
FARM BEFORE A WEAVER") is made from their names by `Kind::missing` once and kept (2026-11-21).

One name per building (2026-11-21, the owner): `Kind::name` is the only place a building's name is
written. The build menu (`ui.rs` `MENU`) lists tools only; `tool_name` gives each its name (the
bulldozer's is "CLEAR"). No building has a key of its own: the tabs have (`Key::Category`, shown from
`Session::keys`, which a new session fills from the default settings - `Settings::game_keys` - and
the window from the player's), and a digit picks from the open list (`item_digit`).

Pigs (a pig farm, a farm's pig pen) eat `npc::PIG_FEED`, any food but meat, through
`Game::feed_pigs`, the plainest first. What they keep on hand is `haul::pig_feed` (all kinds
together, not in `supplies`); `plan_hauls` brings a pen down to half a load of whichever kind of
feed the stores hold most of, and a hauler's load of any of them is set down there.

(Found with the locks: in `claim_errand` an urgent load into a house's site now counts as urgent
work like any other site's - before, homes were left out of it, and in the whole-town test a far
house site waited a whole day for wood while nearer loads went first.) So does a market's site
(2026-11-30): only a built market was meant to be left out, its stalls filled their own way, but
the site was too - in the whole-town test a market site by the hall waited from day 6 to day 8
for wood with 300 in store, while the free hands felled trees.

## Why a villager does what they do (`sim/explain.rs`, 2026-11-20)

Each choice a villager makes in `step_npc` (the day's, evening's and night's wants, the jobless's
odd jobs) sets `Npc::reason`, and `claim_errand` sets `Npc::errand` to which errand it took (a
starred site, its own workplace's output, an urgent load into a workplace, a site, a roof, a
pickup, an urgent or plain haul). Neither is saved: a loaded game fills them in at the next
choice. `Game::explain(npc)` puts them into lines - interruptions (fleeing, the bucket line,
talk, a break, no way found) by their state, a trade's own work by state and job, the rest by the
reason, with names and figures from the game; `idle_why` lists why a free hand has nothing to
do. The UI's watched villager (`Session::watched`, any villager clicked) shows them as a note,
titled by `Game::who` (`Kind::worker` for a trade), with what they have with them from `Game::carried_by`.

## Free hands and full stores (2026-11-20)

A free hand's odd jobs (`step_npc`, after `claim_errand` finds nothing): wood and stone while
the stock is under `Game::odd_job_aim` (twice the plan's target, at most the stores' capacity),
food while short, hay while short; no cap on fellers. `find_tree`/`find_stones` look only within
the field of the hub they stand at; when nothing is found there, `odd_job_hub` tries the hall and
the two nearest forester's huts, and they walk to the first with some in reach (`ToStore`,
`Npc::reason` Fell or Stones) and pick from there on arrival - no jump. `settle`'s
`store_wanted` finds the first good, in `Cargo` order, whose stores are nine tenths full or that
waits at a maker with no room, and founds a storage yard beside its makers, or a barn for what
a yard does not keep (`afford` keeps it to one site of a kind at a time). And a building placed where people
are camped (`State::Camp`) moves them off its footprint without breaking their camp.

## Goods flow over days (2026-11-21)

`Game::flow` counts what comes into the stores and what is used, per good, today; at dawn it
becomes `flow_yesterday` and is pushed onto `Game::flow_days` (the latest first, `FLOW_DAYS`
kept). `Game::flow_per_day(cargo, k)` gives the average a day (k 0: in, 1: used) and the trend:
the latest half of those days against the half before. The top bar's goods table
(`Session::draw_goods_table`) shows both as PRODUCTION and CONSUMPTION, the trend as an arrow
(`draw_trend`); the food's table adds a TOTAL row (`None` for its cargo), summed, without arrows.

The top bar's arrows (2026-11-23, `ui::arrows_item`) are the goods plaque's last item, from
`Game::arrow_count` (`war.rs`): the count's (`Game::count`) `Cargo::Arrows` and `Cargo::WoodArrows`
in arrows (sheaves times `ARROW_SHEAF`), of them those at towers, arrow supplies, garrisons and camps, the
bow soldiers' `arrows` and `iron_arrows`, and the bolts - all stores and those at the ballistas.
`ArrowCount::quivers_each_tenths` divides by bowmen times `ARROWS_CARRIED`. The plaque layout
in `Session::draw_hud` keeps the goods plaque's last item whatever the width: the items before it are
dropped first. `Session::top_arrows_x` is where it was drawn, for `--scenario ui`'s shot.
Pointed at, it shows the goods table (`Tip::Goods`) of arrows, wooden arrows and bolts, as any
other good does.

### Towers manned at need (2026-11-26)

`Game::alarm` is `war(ALARM_REACH) == Battle`, looked at every 50 ticks; while it holds,
`night_duty` is true for every guard, a guard's doze (bed or tent) is broken, and `rounds` sends
them to the towers. `war::call_up` (every 20 ticks with the dead about) sets `Npc::up` on the
grown villagers nearest a tower's door within TOWER_CALL when a flyer is within FLYER_CALL of it,
and routes them there (`State::ToLoiter`); `on_tower` counts them, `take_fright` passes them by,
and `decide` keeps them there till `up` is cleared (no flyer within FLYER_CALL * 1.5). Founding:
`settle` calls `found_tower` from `years_in >= 0.75` while towers < houses / TOWER_HOUSES:
anchored on the four homes (any tier) with most homes within 80 px, out to 140 px (the thick of
a town has no room within 50), the spot nearest them first, none within TOWER_APART of a tower.

### The bottom bar: the build menu's tabs and the minimap (2026-12-02)

`Layout::tabs` lays the tabs out on one row and says whether the minimap stands beside them:
named tabs left of the minimap; else named across the whole width; else `TAB_BARE` (picture and
key, the name in a tip drawn by `draw_hud`) beside, then across; in rows only as a last resort.
`Session::bar` gives the tabs and the minimap's rect together - in the corner, or just above the
tabs' panel - and every caller that kept clear of either asks it (`minimap_rect`, `card_foot`,
the order menu, `dock_y`, `list_layout`'s `map_x`). The minimap's side is `Session::map_side`,
shown as `map_side()` (MINIMAP_MIN to MINIMAP_MAX, no more than a third of the screen's height);
`map_grip` is its top left corner, where a press starts `map_drag` and the drag sets the side
from the press, the bottom right kept. The window's loop writes a new side to `settings.txt`
(`Settings::minimap`) once the corner is let go; a session takes it from there when it starts.

### The build menu's tip (2026-11-26)

A building pointed at in the build menu gets a tip of `MenuTip` rows: its name, its costs by
icon (`Cost`), what it makes as its card's recipe band (`Band`, from `npc::recipes`), then words.
A building that brings goods in rather than making them (forager, hunter's lodge, fishery, hay
cutter, sheep and pig farms, farm) has no recipe: `ui::gathered` gives its band instead - each
good and how much a trip or a head, a farm's crops by icon alone (figure 0 is drawn without a
number) - so the harvest tab's tips read as the resources tab's (the owner, 2026-11-26). A
garrison's band is `ui::hired`: for each arm it raises - swordsmen and bowmen - the people picture (the villager a recruit is), `war::kit`
and a bowman's `ARROWS_CARRIED` > the troop (the owner, 2026-12-01). A band's icon is a
`BandIcon`: a good, one of the top bar's pictures (`art::pic_large`) or a troop
(`art::troop_icon`: `assets/ui/troops/`, in `Arm` order, made 64x64 from
`tools/troop_icons.txt`, the command at its top). The stone quarry's, coal mine's and iron
mine's tips are their costs and band alone, no words, and no tip says "USES TOOLS" (the owner,
2026-11-29: the building's card tells of its tools).

The words are one short line a building, `kind_makes`, none where the pictures say it all (the
owner, 2026-12-04; up to 378 letters before, and tips as wide as the screen over the list). A
tip is no wider than the room beside the list. What a tower does in full is in `military.md`.

### Site felling and the slower game (2026-11-26)

`Game::clear_site` brings a site's tree down with `fell_to_ground` (as `chop` does), keeps the
stump in `n.tx`, `n.ty`, and cuts it up there after `fell_ticks`: `World::felled_at`
finds a felled tree at its stump on any ground (`trunk_at` counts only open ground, so it misses
one on a site); `site_wood` gives the wood to the site. `immigrate` sends one group a day
(`GROUPS_PER_DAY`) and only the population lock holds it; `gather_settlers` no longer skips a town with
more dead than living. `why` calls an idle hauler NotWanted, as a hay cutter with no want of hay.
