# UI art

**Since 2026-11-20: the owner's component library.** `component-library.png`
is the owner's mock-up (made with ChatGPT): dark wood with a gold trim, cream
writing, its palette, buttons in four states, fields, sliders, toggles,
dialogs, badges. It is a painting, not pixel art (soft, off the pixel grid),
so it is not cut up: the pieces are drawn in code in its look and palette
(`render::art`, `art::pal`; see `architecture.md`, UI art). The parchment
and its dark ink are gone. `style.png` (`--scenario style`) shows the pieces
as built. Built in phases (owner's choices, 2026-11-20: drawn in code, dark
wood everywhere, all four phases, the 5x7 font kept - then replaced by a
PixelLab font, see below):
1. Palette, panels, notes, buttons with hover / pressed / disabled, recesses
   - built.
2. Widgets: sliders, toggles, checkboxes in the settings; a Yes/No
   confirmation before quitting; notices as toasts; the stepper; a dropdown
   (the pixel size) - built.
3. The HUD in the new trim (its layout was built from the owner's first
   mock-up, PR #194): the top bar's figures and the clock on inset plaques
   with a gold rim (`art::plaque`), the build menu's board likewise, the
   minimap in a framed board with gold corners - built.
4. Status badges: `art::badge_box` and the OK (green, a check), danger
   (red, a cross) and info (blue, an "i") signs; a count on a gold-rimmed
   plaque (`count_badge`) beside the war button - how many of the dead are
   on the map; the status overlay's signs (held R) on dark plates ringed in
   red (fire, knocked down) or gold - built.

## Before: oak, iron and parchment (2026-11-17)

The UI's boxes were painted pieces made with PixelLab (2026-11-17): style
sample 2 of `styles.png` chosen by the owner, the rest generated in its
colours (`pieces.png`). Those PNGs were taken out on 2026-11-20.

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

The text (since 2026-11-20) is a PixelLab font: `generate-font-pro`, "bold
medieval fantasy game UI font, clean and very readable, sturdy even strokes,
warm and friendly", Bold, 12 px, seed 1 (15 generations). Four were made and
compared (`fonts/`: A bold 12, B bold 16, C serif 16, D rustic 12); the owner
chose A, drawn at two screen pixels a font pixel. `tools/font_atlas.py` turns
its atlas (`assets/ui/font/a_bold12.png`) into the game's glyph table; the
marks it lacks keep the old hand-drawn 5x7 (`tools/font5x7.py`). Å Ä Ö å ä ö are made by
`tools/font_atlas.py` from its own A, O, a, o and the i's dot (`EXTRA`, 2026-12-01), for the
website's Swedish headings; the game's text is ASCII and does not draw them. Shown in
sentence case: "People 41", "Where the food is made"; keys and figures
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
- `ui_card_carpenter.png` - a carpenter's card with its ORDER rows: 3 carts ordered, a horse
  carts figure being typed (2026-11-21).
- `ui_pinned_arrowsmith.png` (in a `ui` run) - an arrowsmith's card with its ORDER rows, four bows ordered.
- `ui_pinned_leatherworker.png` (in a `ui` run, since 2026-12-16) - a leatherworker's card wheeled down to its ORDER row, six leather armours ordered.
- `ui_start.png` - the first screen.

How the pieces are made and drawn: `dokumentation/architecture.md`, "UI art".

`fonts/` holds the four candidate fonts as sample text (2026-11-20, made with
`tools/pixellab_font.py`), the chosen one A.

## The kit from the mock-up (2026-11-20)

`kit.md`: UI parts made by PixelLab from the owner's mock-up (`mockup.png`) - tab, chosen tab, square button, plaque frame, picture frame, field frame - in `assets/ui/kit/`, a preview in `kit.png`.

## The library's frame (2026-11-20)

Windows, notes and the minimap are framed in the component library's own frame
(`component-library.png`, *Frames & Corners*), cut from it as `assets/ui/library/frame.png`:
copper-wood sides, a brass plate and a rivet at each corner (its large top-left plate mirrored
into all four). `art::library_frame` stretches it round any box with its corners whole, drawn in
the UI's fine pixels (3 to an art pixel for a window and the minimap, 2 for a note) and clearing
the dark ground the cut picked up; only its ring and plates are drawn, the window's planks or
the map show within. The minimap's colours follow the library's map: bright grass, a dappled
forest, tan fields, blue water.
