# Cards and windows: icons instead of text (plan)

Status: plan, 2026-11-23. The owner asked to "check for cards/windows with a lot of text, plan how
to replace those cards with icons and faster to overview data". The owner's answers are at the
end; all phases are to be built, a PR each. Built: phase 0 (hover tips on pinned cards, the
food table's fix); phase 1 (workplace cards: pips, signs, the 7-day chart, marks, the star for
priority, goods as icons; the star moved left of the title, clear of the close X); phase 2
(house and site cards: people pips, roof and face marks, trouble signs, the hammer bar, the
rank star); phase 3 (the town screen as a card: icon marks, the work bar); phase 4 (the war panel's figures
as marks with tips; the garrison and company panels were already short, with goods icons, and
are left as they are); phase 5 (trade goods as icons with tips, the deal's account in one line;
statistics as a tally line a good with seven day bars); phase 6 (the town plan's groups as goods
icons, its figures with tips, the zones by the build menu's tabs). All phases are built; help
(F1) keeps its words, as planned.

## Survey (the `ui` scenario, `main` at e222a7f)

Ranked by how much text they hold and how often they are opened:

| Window | Where | Text today | Already icons |
|---|---|---|---|
| Workplace card (mill, mine, carpenter, arrowsmith, charcoal burner, ~30 kinds) | `card.rs` `work_card` | Sections WORK, STATISTICS (`X YESTERDAY`, `X PAST YEAR`, `THE TOWN PLAN WANTS`, `YOU ALLOW`), PRODUCTION, NEEDS. Problems as red lines (`OUT OF CARTS`, `NOBODY WORKS HERE`, `OUT OF IRON INGOTS`). A full-width `PRIORITY: OFF` bar. | The recipe row (in > time > out, progress ring), goods icons in PRODUCTION/NEEDS |
| Town overview (Tab / the town hall) | `ui.rs` `draw_people` | 25 label/number rows: people, travellers, children, work groups, houses by mood and tier, yesterday, this year, food, harvest, fuel | None |
| War panel | `ui.rs` `war_lines` | 15-20 rows: soldiers, spare, next raid, the dead, out, under arms, raids, losses, map, alerts, spawn point, companies | None (the war map draws alert glyphs, the panel spells them out) |
| Trade panels (draft, deal) | `army.rs` `trade_panel` | Two tables of goods by name with Has/Price/Sell/Buy columns, then 2-3 sentences | Small goods icons beside the names |
| Statistics panel | `ui.rs` `draw_stats` | A table: good name, in store, yesterday, past year | None |
| Construction card | `card.rs` `site_card` | `UNDER CONSTRUCTION`, `BUILDERS 0/3`, `BUILT 99%`, `PRIORITY`, `MATERIALS REQUIRED` (`LEFT OF TOTAL` until 2026-12-01), `WAITING FOR ...` | The materials' icons |
| House card | `card.rs` `home_card` | `GROWN-UPS 1/2`, `CHILDREN 0/3`, `TIER 1 - THATCH`, `HOUSEHOLD HAPPY 80`, `WANTS ...`, `UNHAPPY FOR ...`, `NO FOOD`, `COLD` | Its pantry's goods |
| Town plan panel | `army.rs` `plan_panel` | Per zone: `FOOD 20%`, then `663/1683 -10 WORK 0/0` under each slider | The sliders |
| Garrison panel, company panel | `army.rs` | Fairly lean: `0 OF 60 HOUSED - ROOM FOR 60`, `28 WITHOUT WORK`, `GUARD - AT ITS POST` | Arms with counts, order buttons |
| Help (F1) | `ui.rs` | 18 lines of keys and actions | None. It is a reference: words belong there. |

Store cards (town hall, storage yard, garrison storage) are already the target style: goods icons
in groups with a figure and a small bar. Hover notes (`House / Grown-ups 1/2 / No food`) and the
top bar's tables are short and fine.

**A bug seen on the way** (fixed in phase 0): the food table (`top_food`) lost the start of its
last lines (`asts 9 days - spring in 28`, `lick: Where it is made`). It was centred under the
mouse and the left-hand side buttons were drawn over it; it now stays clear of them. (The
plank above the trade panel in `trade_deal` is not a bug: it is the "a trader has come" notice,
under the panel since the panels at the right open below the wave timer.)

## The rule

**A card shows pictures, figures and bars; the words go in hover tips.** Nothing is lost: every
icon, pip and bar carries the line it replaces, shown on hover. Red and amber keep their meaning
(a problem, nearly full). Section headings (`WORK`, `STATISTICS`, `PRODUCTION`, `NEEDS`) stay,
as the owner chose, with the rules between the parts; the parts are always in the same order, so
the eye learns where to look.

## The pieces (phase 0, shared by all)

1. **Hover tips on cards and panels.** Cards have none today. Each drawn piece records its
   rectangle and a tip (one or more lines). The card, panel and top bar share one tip drawer
   (the top bar's `Tip::Lines` box).
2. **New rows in `card::Row`**, each a one-line, fixed-height strip:
   - `Pips { filled, of, kind }`: people as small figures, a filled one per worker, builder,
     grown-up or child, hollow for a free place. Over 8, a figure and `x12`.
   - `Signs(Vec<Sign>)`: a strip of the status signs (`assets/ui/status`: no workers, fire, full,
     cold, damaged, unhappy). Also a good's icon crossed out in red for "out of X". Each carries
     its old line as its tip.
   - `Flow`: the recipe row grown to carry PRODUCTION and NEEDS. Each input's icon gets a bar
     under it (stock against a day's need, red when short). The output icon gets its stock bar
     and per-day rate. The progress ring stays.
   - `Days`: a 7-day bar chart of output from `made_days` (already a whole year per building),
     yesterday's bar lit, the year's total at the end in small figures. It replaces `X YESTERDAY`
     and `X PAST YEAR`.
   - `IconFigures(Vec<(Icon, String, colour, tip)>)`: icon + figure pairs in a row, as the top
     bar's. Used for the town plan's wants, the overview, the war panel's losses.
3. **Priority as the star** in the card's title bar (gold when on, a click toggles; since
   2026-12-06 nine pixels, outlined dark and shaded from the top left - `card::draw_star`, the
   small star by a starred site's place in the order the same), not a
   full-width bar. A pinned site already has this star for "built first" (`star_at`,
   `Command::Star`); a workplace's priority ("first, always full") means the same, so it gets
   the same star (`Command::Prioritise`).
4. **Small icons drawn in code** (as `art::CHECK` and `CROSS` are): a figure (grown-up, child,
   hollow), a sun (yesterday), a planner's ring (the plan wants), a hand (you allow), roof
   tiers (thatch, shingles, tiles), three faces (happy, content, unhappy), a compass arrow, the war
   map's four alert glyphs (taken from `render::war_alerts`), fallen, burnt and smashed. Bigger or
   finer pictures can come from PixelLab later, as the build menu's did.

## Phases, most seen first

Each phase is one PR with screenshots before and after (the `ui` scenario), and the hover tips
checked with the mouse placed on each piece.

1. **Workplace cards** (about 30 kinds share the code). New order: title and priority star; workers as pips
   with - and +; the `Flow` row; the signs strip (only when there is a problem); the `Days` chart;
   the plan's wants as `planner-ring 2/2` and `hand 1`. Orders (carpenter, smiths) keep their rows,
   which are already icon rows, without the heading. Expected: the mill's card goes from about 15
   rows to about 6.
2. **Construction and house cards, and the hover notes.** Site: a progress ring with the %,
   builders as pips, materials as icons with bars, the star, `waiting for` as a crossed-out good.
   House: grown-ups and children as pips, the roof tier icon, a face and the figure, wants as
   goods icons in red, problems as signs. The hover note shows the same pip row as its card.
3. **Town overview.** Six blocks of icons and bars instead of 25 rows:
   - People: a figure, children and travellers as icon figures.
   - Work: one stacked bar (building, carrying, idle), with the war and work order as icon
     buttons.
   - Houses: a stacked bar by face (happy, content, unhappy) and one by roof tier.
   - Yesterday: goods icons with green or red changes.
   - The year: people +36 and food-lasts as a meter.
   - Winter: fuel against what winter needs as a meter.
4. **War panel, company and garrison panels.**
   - Top line: soldiers by arm as icon figures, and who can be spared.
   - Next raid: skull, days and a compass arrow, as the wave timer.
   - Losses as four icons.
   - Alerts as the war map's glyphs with counts.
   - Companies as rows: arm icon, a strength bar, the order's icon.
5. **Trade panels and statistics.** Goods by icon (name on hover), column heads as icons (a
   crate for has, a coin for price). The deal's sentences go into a hover tip on a coin icon.
   Statistics: icon rows with the `Days` chart per good instead of three columns.
6. **Town plan panel.** A zone icon per slider, and under it one icon-figure strip (stock, change,
   workers) instead of `663/1683 -10 WORK 0/0`.

Help (F1) keeps its words: it is the one place for them. At most it gets key caps drawn as
small boxes.

## Tests (the 80%)

- One test per new row type: it lays out at its fixed height and its hover tip comes back from
  its rectangle.
- `ui` scenario screenshots for every changed card (existing names, so the before and after can
  be compared), plus one with the mouse on a sign showing its tip.
- The existing card tests (`order_at`, `button_at`, `toggle_at`, workers' - and +) must still
  find their targets in the new layout.

## Open questions (recommended answers first)

1. **Words in hover tips: on every icon, pip and bar?** Recommended: yes. Without them, new
   players cannot learn what the icons mean.
2. **Section headings (`WORK`, `STATISTICS`, `PRODUCTION`, `NEEDS`): drop them?** Recommended:
   drop them, keep thin rules, fixed order.
3. **Small icons drawn in code, or PixelLab?** Recommended: in code for the 6-10 px glyphs
   (faces, pips, arrows). They need to be crisp at that size, and PixelLab does poorly
   below 16 px. PixelLab only if a glyph reads badly.
4. **Order: workplace cards first?** Recommended: yes. They are the most opened, and 30 kinds
   share one code path.
5. **Statistics: keep the table, or move to per-good day charts?** Recommended: day charts (the
   data is there for buildings; per-good town history needs a new daily store record - one
   `[u32; YEAR_DAYS]` per good, small).

## The owner's answers (2026-11-23)

1. Words in hover tips on every icon, pip and bar: **yes**.
2. Section headings: **kept** (`WORK`, `STATISTICS`, `PRODUCTION`, `NEEDS` stay above the new
   rows; the rules too).
3. Small icons: **drawn in code**.
4. Order: **all phases in one go**, a PR each, merged as they finish.

## Follow-up: production blocks (2026-11-24, built)

The owner's: a production building as blocks of inputs > output > progress ring, each good as
"icon cost here/most" - total information, since a workshop keeps a most of each good, not shared
space (its input a day's work, `input_target`; each supply its keep, `haul::supplies`; its output
15, one product at a time). Cost in gold, here/most in white (red short of a batch, amber full or
the town's stores full); inputs stacked one above the other (`extras_of`: a sword's iron and coal,
an arrow's iron, a coat's wool, a brewery's barrel); the batch's time moved into the tip. The
PRODUCTION/NEEDS grids are dropped on workshops and mines (what is left, one grid without names);
farms and hunters keep theirs (their own case). Mines: output and dig batch. Tools: a block of
their own, ring = the next tool's wear, "+N%" = how much faster its people work.

