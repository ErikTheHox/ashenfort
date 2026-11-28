# The game renamed: Final Defense is Ashenfort (plan, and what was done)

Status: done in the repository 2026-11-28, and the repository itself renamed the same day
(`ErikTheHox/ashenfort`, at the owner's ask: "can you move the repository to the new name").
The folders on each machine are still the owner's part, at the end. The owner, 2026-11-28: "We are also gonna rename the
game to Ashenfort ... anything that was Final defense will now be Ashenfort."

A look for the name first: no game called exactly *Ashenfort* turned up (the nearest are
*Ashenford*, a small shooter on itch.io, and *AshenForest* on Steam). That is a search, not a
trademark check.

## The owner's choices

- **How far:** everything - the title in the game, the window, the program, the crate, the
  documentation, the website's pictures, and the developer variables (`FD_...` are `AF_...`).
- **The saves folder:** renamed, starting empty. Nothing is carried over from the old one.
- **The repository on GitHub:** first left to the owner; then done for him the same day.

## What was renamed

| What | Was | Is |
|---|---|---|
| The name, wherever it is written | Final Defense | Ashenfort |
| The title menu and the window's title | FINAL DEFENSE / Final Defense | ASHENFORT / Ashenfort |
| The program | `final-defense`, `final-defense.exe` | `ashenfort`, `ashenfort.exe` |
| The package and its library (`Cargo.toml`; every `use` in `src/main.rs`, `src/app.rs`, `src/audio.rs` and `tests/`) | `final-defense`, `final_defense` | `ashenfort` |
| The saves folder (`save::folder`) | `%APPDATA%\FinalDefense`, `~/.local/share/final-defense` | `%APPDATA%\Ashenfort`, `~/.local/share/ashenfort` |
| The variables the headless scenarios and tests read | `FD_SAVE`, `FD_SAVE_OUT`, `FD_TOWN`, `FD_VIEW`, `FD_SPEED`, `FD_SKIP`, `FD_HOUSES`, `FD_WORK`, `FD_LOD`, `FD_FULL`, `FD_NAME`, `FD_ONLY`, `FD_SIZE` | `AF_SAVE`, `AF_SAVE_OUT`, ... the same, with `AF_` |
| The card shown where the site is linked (`card.png`, since in the website's own repository) | Final Defense | Ashenfort |
| The addresses in the plans | `erikthehox.github.io/final-defense/` | `erikthehox.github.io/ashenfort/` |
| Folders in the documentation's examples | `F:\dev\final-defense\dist\...`, `.../cargo-target/final-defense` | the same, with `ashenfort` |

The line under the title stays: *The end of the world, and a town*.

## What keeps the old name, and why

- **`chat-history.txt`:** the owner's prompts are kept word for word, and the merged pull
  requests under the titles they had.
- **`token-usage.csv`:** each row names the transcript it was counted from, by the folder the
  session ran in.
- **Inside a save file:** its first bytes (`FDSAVE`) and its ending (`save.fd`, `autosave.fd`).
  They are the save format's, which has not changed: a save written before the rename still
  loads, and `tests/saves/` still tests that.
- **`tools/carry-old-saves.patch`** and the paragraph on it in [running.md](running.md): it is
  laid on a build from before the rename, which is still called `final-defense`, reads
  `FD_SAVE` and `FD_OUT`, and keeps its saves in `FinalDefense`.

## What it means for saves

A build from now on looks in `Ashenfort` and finds nothing: CONTINUE and LOAD are greyed,
the settings and key bindings are the defaults, the list of longest-held towns is empty. The
old folder is left as it is. To have an old save back, copy `save.fd` (and `autosave.fd`,
`settings.txt`, `scores.txt`) from `%APPDATA%\FinalDefense` into `%APPDATA%\Ashenfort` by hand:
the format is the same.

## The owner's part

1. **The repository's address: done 2026-11-28.** It is `github.com/ErikTheHox/ashenfort`
   (`gh repo rename ashenfort --repo ErikTheHox/final-defense`). GitHub sends the old address
   on to the new one, so the other machines and sessions keep working as they are. To point a
   machine at the new address anyway (done on the ARM64 laptop):
   `git remote set-url origin git@github.com:ErikTheHox/ashenfort.git`.
2. **The folders on each machine** (`C:\dev\final-defense`, `F:\dev\final-defense`,
   `~/dev/final-defense`) are the owner's to rename, with no session running in them. The
   documentation's examples already say `ashenfort`. Two things go by the folder's name:
   - Claude Code keeps a project's sessions and memory by its folder
     (`~/.claude/projects/-mnt-c-dev-final-defense`): a renamed folder starts without them
     unless that folder is renamed to match (`-mnt-c-dev-ashenfort`).
   - `token-usage.py` run outside a session finds this project's transcripts by the folder's
     name. What is already counted stays in `token-usage.csv` either way.
3. **Cargo's build folder** on a machine that set one (`.cargo/config.toml`, git-ignored) can
   keep its old name; it is only a path.
4. **Other sessions** at work when this is merged: a branch cut before it conflicts wherever it
   touches a renamed line (`use final_defense::` in a test, an `FD_` variable). Merge `main`
   into it and take `ashenfort` and `AF_`.
