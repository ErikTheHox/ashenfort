# The UI kit from the owner's mock-up (2026-11-20)

The owner's mock-up of the interface (`mockup.png`) as the template for PixelLab: each part is
cut from it (`mockup-parts/`), its icon and label painted over with plain wood from the same
piece (`*_clean.png`), then redrawn by PixelLab's Bitforge model starting from that template
(`--init`, kept strongly) with the same piece as its style image (`--style`). Style alone keeps
only colour and texture - its shapes drift (a "button" came back spoon-shaped) - so the template
is what holds the shape. The commands are in `tools/kit_parts.txt`; `tools/pixellab.py
bitforge` takes `--style`, `--init` and `--background` (keep a filled middle) since this date.

| Part | File | Size | Use |
|---|---|---|---|
| Tab / button | `assets/ui/kit/tab.png` | 96x64 | Plank buttons, build tabs |
| Chosen tab | `assets/ui/kit/tab_chosen.png` | 96x64 | The open tab, a chosen button |
| Square button | `assets/ui/kit/square.png` | 48x48 | The left-hand buttons, the gear |
| Plaque frame | `assets/ui/kit/plaque_frame.png` | 192x48 | The top bar's plaques (a frame: its middle transparent) |
| Picture frame | `assets/ui/kit/picture_frame.png` | 128x120 | The minimap, panels (a frame) |
| Field frame | `assets/ui/kit/field_frame.png` | 192x32 | Typed fields (a frame) |

Not yet in the game: today's planks are drawn in code (`art::wood_box`) in the same style. To
use these, each goes in as a 9-slice piece (`art::nine`), fitted down to the UI's pixel size
first, with its corners (the rivets, the plates) kept whole.
