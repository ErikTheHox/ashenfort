# A bigger start, clearing sites, and a leaner interface (plan)

Status: research 2026-11-18; the owner's choices in (end of this file). Phase 1 (the start and
clearance) built 2026-11-18.

The owner's ask (2026-11-18): start with 50 people; placing a building no longer cuts down its
trees - clearing them is work someone has to do; look at how Banished, Timberborn and Kingdoms
and Castles present their buildings; overhaul the interface - "this is not a text game but a live
game": minimal text, no description at all for some buildings, colours for what was gained and
lost in a day; find what can be simplified.

## What the other games do

- **Banished.** A building's site must be cleared of trees and rocks before it can be built;
  when a building is placed on trees, labourers fell them by themselves and the logs are left
  lying ([Banished wiki, Forest](https://www.banished-wiki.com/wiki/Forest);
  [Buildings and Construction](https://banished.fandom.com/wiki/Buildings_and_Construction?oldid=3135)).
  Any idle worker helps fell trees marked for it
  ([Harvesting trees](https://banished.gamepedia.com/Harvesting_trees?oldid=2644)). A building's
  window hangs over the building and follows it; it can be pinned.
- **Timberborn.** The building panel is mostly controls and pictures: pause, distance to the
  district centre, occupancy, status icons; for a workshop its efficiency and its recipe
  ([wiki, User Interface](https://timberborn.wiki.gg/wiki/User_Interface)). Problems show as
  round icons *over the buildings in the world* - no power, no workers, unreachable, flooded,
  storage full ([status guide](https://timberborn.org/articles/status-effects-conditions-guide)),
  and hovering one gives the one line that explains it. (Players ask for ways to hide those
  icons, and complain about big tooltips covering the map: icons must stay small.)
- **Kingdoms and Castles.** I found no first-hand description of its interface; its building
  pages list a role, a cost, workers and an unlock, which matches what its panels show - a few
  numbers and icons, one line of text.
- **The pattern** across them: detail in layers - the world itself first (the building, its
  icon over it), a glance on hover (a few numbers), everything on a click. Text only where a
  picture cannot say it.

## Where our interface is text

From the `ui` scenario's shots (`--scenario ui`):

| Piece | Today | Proposed |
|---|---|---|
| Top bar | Icons and numbers (good) | Each good's change since yesterday beside it, green for more, red for less; people the same |
| Hover note (every building) | Name, a red status sentence, "NOT NEEDED NOW 0/2", "WOOD: 31 THIS YEAR, 0 LAST YEAR", goods, "CLICK TO PIN" | Name; workers as little figures (filled, empty); one status icon; goods as icon and number. The year's figures and the hint go |
| House note | Five lines: grown-ups and children, pantry, holds, fuel days, kitchen garden | Figures for grown-ups and children; three small bars - pantry, water, fuel - with their icons. No sentences |
| Pinned card | Like the note, bigger, with the store's settings | The same pictures; the store's settings stay (they are controls) |
| Status | A red line in the note, only when pointed at | A small icon over the building in the world (no workers, nothing to work on, full - waiting for carriers, unreachable, on fire, broken), as Timberborn does; pointing at it gives one short line |
| Build menu | Name, key, count; hovering gives two sentences | Name, key, count; hovering gives the cost (wood, stone) and the jobs as icons, and what it makes. One short line only where a picture cannot say it (drain mill, logistics center, chamber of war, moat); none for house, well, farm and the like |
| Town plan | Sliders with "493/1098 -54 WORK 0/0" | A bar of stock against aim, the day's change green or red, the workers as figures |
| Town screen (Tab) | A numbered list of trades in words with counts | Each trade's icon with its workers as figures; the order shown by place, not numbers |
| War panel | Fourteen rows of text | The next raid as an icon with days to go; soldiers, the dead on the map and companies as icons with numbers; the companies list stays |
| Help (F1) | A wall of key text | A small card of keys only |
| Messages | Long lines ("YOUR PEOPLE BUILD ONLY WHAT YOU MARK FOR 40 MORE HOURS") | Short, with an icon |

Colours: green for a gain, red for a loss, the paper's ink for what is steady.

## Clearing sites

- Placing a building no longer fells its trees (`Pose::clear_ground`, `Piece::clear`): the
  site is marked, and its trees stand.
- **Clearance** is work: villagers go to each tree on a site and fell it with an axe (the felling
  that already exists, `find_tree` / `State::Chop`, with site trees first); the logs lie on the
  site (`Building::felled`) and are its first timber, as now.
- Building waits until the site is clear (`can_build`); a site shows its trees marked.
- Walls and moats the same, along their line.

## The start

`START_SETTLERS` 50 grown-ups and `START_CHILDREN` 8 (were 32 and 6). Food 1,000 (the most the
town hall holds: about 17 days for 58) and water 180.

## Phases (one PR each)

1. **The start and clearance.**
2. **Numbers in colour:** the top bar's daily changes, the town plan's. *Built 2026-11-19:*
   each figure green up, red down since yesterday (`Game::daily`), the town plan's change green
   or red; and the town's contentment on the bar, with its trend and why.
3. **Status over buildings:** the icons in the world (PixelLab for the icons), the notes' status
   line gone. *Built 2026-11-19 as an overlay, the owner's choice: shown only while R is held
   (`Action::Status`), the world dimmed under the signs (`ui/status.rs`); six signs from PixelLab
   (`assets/ui/status/`, `tools/status_icons.txt`) and the goods' icons for what is short. The
   cards keep their problem line.*
4. **Notes and cards in pictures:** workers as figures, bars, icons; the year's figures and hints
   gone; houses.
   *Built by session 52ae4a4a (2026-11-18), at the owner's ask, from his reference screenshots:
   the clicked card as label and value rows, rules between sections, goods as icon and number,
   no hints or year figures; the hover note only the name, its first figure and a problem
   (`gameplay.md`, Building cards). Workers stay as figures "1/2" rather than little people.*
5. **The build menu and the panels:** costs and jobs as icons, descriptions only where needed;
   the town screen, the war panel, help and messages shortened.

## The owner's answers (2026-11-18)

- **The start:** 50 grown-ups, plus 8 children.
- **Clearance:** builders and idle villagers (whoever takes up the site).
- **Descriptions:** icons - cost, jobs, what it makes - and one short line only where a picture
  cannot say it.
- **Order:** as planned.
