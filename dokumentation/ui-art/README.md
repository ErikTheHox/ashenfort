# UI art: oak, iron and parchment

The UI's boxes are painted pieces made with PixelLab (2026-11-17), not flat
dark rectangles: style sample 2 of `styles.png` chosen by the owner, the
rest generated in its colours (`pieces.png`).

- `assets/ui/panel.png` - a window: oak frame, round iron bolts at the
  corners, parchment. The war panel, store panel, people panel and help.
- `assets/ui/frame.png` - a thin oak frame round parchment: cards under the
  cursor, the menu card, the top bar's notes.
- `assets/ui/button.png` - an oak plank with iron bands: the top bar and
  the build menu's board (darker), category tabs and speed buttons.
- `assets/ui/bar.png` - a long beam with bolted iron bands: along the top
  of the build menu.
- `assets/ui/slot.png` - an iron-rimmed recess: each building in the menu.

The top bar's own pictures - gold, people, without work, a bed, a homeless
house, a skull - are 64x64 too (`assets/ui/top/`, from `tools/top_icons.txt`,
seed 1), shown, like the goods there, at 32x32: half size, each pixel the most
common colour of a 2x2 patch.

Every good has an icon (`assets/ui/goods/*.png`, 64x64), generated
from the descriptions in `tools/goods_icons.txt` (in the order of the game's
goods; the bow from seed 2, the rest seed 1). The game shows them
at 64x64 screen pixels, one icon pixel to a screen pixel, cropped to what is
painted (`art::goods_icon`). In the top bar each good sits on a small parchment chip,
its number in dark ink; in notes, on the parchment.

The text is a 5x7 pixel font with lowercase and descenders, drawn by hand in
`tools/font5x7.py` (which writes `src/render/font_glyphs.rs`), shown in
sentence case: "People 41", "War - click for the war panel"; keys and figures
(F8, X2, Y1, 606/1100, M) as written.

Pictures (480x270 UI, the default on a 1080p screen):
- `before_war_panel.png` - the war panel as it was.
- `ui_war_panel.png`, `ui_store_hall.png`, `ui_people.png` - panels.
- `ui_larder.png`, `ui_hover_hall.png`, `ui_card.png` - notes and cards.
- `ui_village.png` - the top bar and the build menu.
- `ui_hover_hall.png`, `ui_store_hall.png` - a store's card under the cursor,
  and pinned (every good, the mouse on wood: "Wood 220/300 - gathers (auto)").
- `ui_hover_house.png`, `ui_pinned_house.png` - a house's card.
- `ui_hover_site.png` - a site waiting for wood; `ui_card_mill.png`,
  `ui_card_firepit.png`, `ui_card_woodcutter.png` - working buildings.
- `ui_start.png` - the first screen.

How the pieces are made and drawn: `dokumentation/architecture.md`, "UI art".
