# Icons everywhere: tooltips, popups, menus (plan)

Status: research, 2026-11-26. The owner asked to "check for things that can be converted from
text to icons, check all modals popups tooltips and so on, research what can be done with
icons". It follows [icon-cards-plan.md](icon-cards-plan.md), which did the building cards and
the big panels. This one covers everything else.

How it was surveyed:
- Every screenshot was read: the `ui` scenario (107 shots) and the `menus` scenario (13), at
  `main` 9d985f29.
- The art already in `assets/ui` and the bubble icons in `render/bubbles.rs` were listed.
- The panel and card pieces in the code were read (`army.rs` `Look`, `card.rs` `Row`).
- A PixelLab key is set on this machine, so new icons can be generated.

## Done so far

- 2026-11-28, with the art there was: the wave timer (skull + `15D`), the status overlay's
  plaque (four signs, the one shown lit), the company panel's figures (soldiers, shoots,
  engages on one line), the garrison panel's soldiers and free hands. The plaque's overflow
  under "Bugs" is fixed by it.
- 2026-11-28, the windows' places ("Panels over the side buttons", the work order under the
  minimap): `gameplay.md`, "Where windows open".

## The rule (as before)

**Pictures, figures and bars on screen; the words in hover tips.** Nothing is lost: each icon
carries the line it replaces. These stay words:
- help (F1), a reference;
- sentences that explain a why: build tips like "Ranges far out: No game is left where the
  forest is cut", and a villager's "Doing" and "Why";
- confirmations ("Quit to the title? What is not saved is lost");
- the loading lines.

## What icons can do here (the toolkit)

Most of these need no new art. The engine draws them now, or can with a little code.

| Technique | What it replaces | Exists today | New work |
|---|---|---|---|
| **Icon + figure, words in the tip** | "Label 12" rows | `Look::Icon/Pic/Small/Tab`, card rows, `Tip::Lines` | none |
| **Pips** (small figures, filled or hollow) | "Workers 4/4", "10 of 10", "Up to 3 builders" | card `Row::Pips` | use them in tips and panels |
| **Sign** (the 6 status pictures) | "Nearly full", "Unhappy", "Cold" | `assets/ui/status` | none |
| **Red slash over an icon** | "Out of iron ingots", "Too old to load" | no | a code overlay on any icon |
| **Corner badge** (count, +/-) | "Farm (5)", "x2" | no | a code overlay |
| **Trend arrow** (green up, red down) | "Rising since yesterday, from 75", "Yesterday +22" | colours only | a code glyph |
| **Time marks** (clock or calendar plus a figure) | "leaves in 95 hours", "lasts 6 days", "in 2 s" | no | a clock glyph (code); a calendar (art) |
| **Compass arrow + distance** | "from the north-east", "690 px south" | no | a code glyph, 8 ways |
| **Season marks** | "from autumn", "not in winter", "spring in 28" | no | 4 small icons (art), struck through for "not" |
| **Key caps and mouse glyphs** | "Click to mark - q/e to turn - F to flip", "Tab:", "Esc closes" | no | code-drawn caps with the bound key's letter (follows key bindings) |
| **Icon buttons** | "Hold" "Guard" "Attack" "Join" "Disband", "Accept" "Clear" | plank buttons with words | icons (art) with the word and key in the tip |
| **Lit / dim icon row** (mode chooser) | "Trouble - tab: Hauling" plaque | no | 4 icons, the current one lit |
| **A before B** (icon, arrow, icon) | "Build a brewery before a tavern" | the recipe strip draws in > out | reuse it |
| **Thumbnails drawn by the game** | new game's Valley / Passes / Open land | the map atlas (`headless::atlas`) | a small atlas of a sample seed, made at startup |

## Where (the survey, by window, most text or most seen first)

1. **Top bar hover tables** (food, arms, arrows, goods; seen all the time):
   - The row names ("Hemp", "Swords" ...) sit beside icons that say the same, so the names go into the tips.
   - The headers Available / Yesterday / Production / Consumption could become a crate, a calendar 1, hammer up and mouth down; the words go in the header tips.
   - The footers "Lasts 6 days - spring in 28" and "Honey: In stores 20, where made 4" become clock + "6D", spring + "28", crate + "20", cart + "4".
2. **Status overlay plaque** (held R):
   - "Trouble - tab: Hauling" runs past both ends of the plaque.
   - Four mode icons in a row with the current one lit (warning / contentment / carts / hammer), plus a Tab key cap.
3. **People tip** (top bar): seven "label number" lines become icon + figure rows: people / child / soldier, trend +22, hammer, bed, traveller, wagon, skull. Needs art for child, traveller and wagon.
4. **Build menu tips** (every building pointed at in the list):
   - "Up to 3 builders" becomes hammer pips; "Work for 4" becomes people pips; "Houses 2 adults" becomes bed + 2.
   - "Uses tools: up to 50% faster ..." becomes tools + "+50%" + clock "16D".
   - "Uses fuel from autumn" becomes wood + autumn.
   - "Makes 2 barrels from 1 wood ..." lines repeat the recipe strip, so they go.
   - The why-sentences stay.
5. **Company panel** (picked company):
   - Order buttons become icons (hold, guard, attack, join, disband).
   - "10 of 10" becomes pips.
   - "Shoots 90 px" and "Engages 500 px round its post" become small range rings in their colours + the figure.
6. **Store cards**:
   - "Nearly full: Bows, arrows, shields and more" becomes the full sign + the goods' icons.
   - The Capacity tip (it repeats the bar) goes.
7. **Trade panel**:
   - Sell / Buy become arrows; Has / Price columns become crate and gold.
   - "leaves in 95 hours" becomes trader + clock "95H".
   - "No trading post - the trader asks 30% more" becomes the trading post struck + "+30%".
   - "You pay 65 gold - now" becomes gold + 65 + a down arrow.
8. **Game over**: 13 "label number" rows become icon + figure: people, wagon, cradle, necromancer, skull, fire and damaged signs, cold sign, bowl (starved), old age, sword+skull.
9. **Contentment tip**: the faces the town panel already has, and a trend arrow.
10. **Garrison panel**: "> Swordsmen" / "> Bowmen" become unit icons; "15 without work" becomes the no-work picture + 15; "Move rally point" becomes a flag.
11. **Toasts**:
    - The trader toast shows a green tick, so it needs a trader icon.
    - "The dead have come / from the north-east" becomes the necromancer + a compass arrow.
    - "Starved" becomes a bowl.
12. **Wave plaque and its tip**: "Wave in 15 days" becomes skull + "15D"; the tip becomes calendar "20" + compass E.
13. **Where-made panel**: "Fishery - 33 - 690 px south" becomes the building icon + 33 + compass S + 690.
14. **Settings, key bindings, title/game menus**:
    - A small icon beside each label: pixel grid, screen, disk, speaker, burst, tree, note; pause/speed triangles; rotate/flip; the side buttons' pictures.
    - The words stay; the icons are added beside them.
15. **New game**: map thumbnails for Valley / Passes / Open land, made by the game's own map maker; the description lines stay.
16. **Build list**: "Farm (5)" becomes the building icon with a corner count badge.
17. **Hint line**: "Click to mark - q/e to turn - F to flip" becomes mouse + Q/E caps with a turn glyph + F cap with a flip glyph.

## New art needed

Code-drawn, no PixelLab:
- red slash overlay, corner badge, trend arrows;
- clock, compass arrow, range ring;
- key caps and mouse;
- lit/dim frames;
- sell/buy arrows;
- map thumbnails.

PixelLab, 32 px, in the style of `assets/ui/top`. About 2-3 generations each, so about 60 in all:

| Icon | Used in |
|---|---|
| calendar | wave tip, statistics' past year, saves, game over |
| hold, guard, attack, join, disband | company panel, war panel, garrison rows |
| swordsman, bowman (rider types later) | garrison hire, war panel, company titles |
| rally flag | garrison panel |
| trader | toasts, trade panel |
| traveller, wagon | people tip, game over |
| child, cradle | people tip, game over |
| bowl (starved), old age | game over, people tip, toast |
| padlock open/closed | town panel population lock |
| work order (list) | town panel |
| upgrade chevron | mine card |
| spring, summer, autumn, winter | build tips, food table |
| pixel grid, screen, disk, speaker, burst (effects), tree (ambience), note (music), keyboard | settings, key bindings, menus |

## Bugs seen on the way (fix first, no icons needed)

- **Status plaque:** its text runs past both ends (all four modes). The icon row in 2 above fixes it.
- **Goods hover table:** it runs off the right edge of the screen. Its right half has no Consumption column, and it covers the wave plaque and minimap.
- **Arrows hover table:** it covers the wave plaque.
- **Work order list:** it runs under the minimap ("31. Town pla").
- **Weaponsmith build tip is out of date:**
  - it says "A shield from 2 wood", but a shield also takes an iron ingot (since 2026-11-25);
  - it does not mention the wooden spears and wooden shields it now makes.
- **Typo:** "with one a worker" in the build tips' tool line.
- **Store-card Capacity tip:** it covers the Logistics heading, and in a yard the "Nearly full" line.
- **"0/217200" in a held card's tip:** a figure that looks wrong; to check.
- **Trader toast icon:** it uses the green tick meant for done things.
- **Capitals:**
  - "1ST", "2ND", "3RD", "X1", "8192 X 8192", "2 S" come out in capitals.
  - The font's sentence case misses ordinals and the times sign.
- **Help columns:** the second column starts at a different x on every line.
- **Panels over the side buttons:**
  - the company, garrison and build-tip panels cover the left side buttons;
  - the build list's row icons are drawn under them.
- **Windows behind windows:** behind the game menu, confirm and saved boxes, the start window's frame shows through.

## Phases (proposed)

1. **The bugs above.** No art. One PR.
2. **With the art there is.**
   - Top tables: names and headers into tips.
   - Store "nearly full" as sign + icons.
   - Contentment tip faces.
   - Game over rows using the top pictures and status signs.
   - Build tips' pips and recipe repeats.
   - Build list count badges.
3. **Code-drawn glyphs**, and where they go:
   - slash, badge, trend, clock and compass on the hint line, wave plaque, trade, ranges and where-made rows;
   - the status plaque's mode row.
4. **PixelLab icons** (about 60 generations), and where they go:
   - company, war and garrison panels, toasts, people tip;
   - game over's remaining rows, settings, key bindings and menus.
5. **New game map thumbnails.**

Each phase: a test per window that its icons carry the replaced words in their tips (as the
icon-cards phases did), and the `ui` / `menus` shots looked at.
