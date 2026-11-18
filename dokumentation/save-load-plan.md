# Save and load, the menus and the loading screen (plan)

Status: phase 1 (the loading screen and the title menu) and phase 2 (save and load: CONTINUE,
LOAD, the autosave) done 2026-11-18; phase 3 (the Esc menu with SAVE, settings and key
bindings) next. The autosave is made at midnight, as the day number changes, not at dawn.

The owner's ask (2026-11-18): save and load; a menu opened in the game by Esc when Esc has nothing
else to close, with settings and key bindings in it; and a loading screen while the game starts.

## The owner's answers

- **One save and one autosave.** The autosave is written at dawn each in-game day.
- **Older saves are refused.** Each save carries the game's version; a save from another version is
  listed but will not load. Kinds and goods can keep changing freely.
- **A title menu first:** Continue (the newer of the save and the autosave), New game, Load,
  Settings, Key bindings, Quit. The loading screen shows while a new world is made or a save loads.

## The design

- **The world in a save.** The map is 16384 x 16384 pixels in five layers (about 1.3 GB), and
  most of it is never touched. A save keeps the world's seed and only the 64 x 64 chunks that
  differ from the freshly generated map: at generation, each chunk's layers are hashed; at
  saving, chunks whose hash has changed are written. Loading regenerates the map from the seed
  (behind the loading screen) and lays the saved chunks back on.
- **The rest of the game** is written with `serde` (derive) in a compact binary format,
  compressed. Caches that can be rebuilt (the cost grid, flow fields, the map-wide fields, the
  renderer's chunk caches) are not saved; they are rebuilt after loading.
- **Files** go in the player's own folder (Windows `%APPDATA%\FinalDefense`, elsewhere
  `~/.local/share/final-defense`): `save.fd`, `autosave.fd` and `settings.txt`.
- **Esc:** first it does what it does now: dropping a tool, closing a panel or a card. Only when
  there is nothing to close does it open the menu. The menu pauses the game: Resume, Save,
  Load, Settings, Key bindings, Quit to the title, Quit. Esc closes it again.
- **Settings:** pixel size (F2 today), fullscreen (F11), autosave on or off. Kept in
  `settings.txt` with the key bindings.
- **Key bindings:** every key the game reads (today's list in `app.rs`), shown with its key.
  Click one, press a new key; a key already taken is swapped. A reset puts the defaults back.
- **The loading screen:** the world is made on a background thread while the window shows the
  title, what is being made and a bar that fills.

## Phases (one PR each; tests, docs, screenshots)

1. **Loading screen and title menu.** The world made on a background thread with its stages
   reported. The title menu with New game and Quit; Continue and Load once phase 2 is in.
2. **Save and load.** Serde through the sim, the chunk hashes, the files, the version check, the
   daily autosave, rebuilding the caches. Tests: a game saved and loaded matches the one it was
   saved from, buildings, people, stock and the changed world alike, and goes on running; a save
   from another version is refused.
3. **The Esc menu, settings and key bindings,** kept in `settings.txt`. Tests: Esc closes a
   panel first and only then opens the menu; a key rebound is used, and kept across a restart.
