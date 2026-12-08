# The art and the sound: whose they are, and under what

Ashenfort's code is under the MIT licence (`LICENSE`). Its art and sound were generated with
two services, and what may be done with them follows from those services' terms. Read
2026-11-28; this is a reading of the published terms, not legal advice.

| What | Where | Made with | Under |
|---|---|---|---|
| Art: icons, interface pieces, the font (159 PNG) | `assets/ui/` | PixelLab (`tools/pixellab.py`) | **The MIT licence**, with the code |
| The painted world's textures: grass, earth, 11 trees, 76 buildings (89 PNG, 2026-12-04 and -05); the three woods from afar (`forest_*.png`, made by `tools/forest_tiles.py` from those trees); rock, sand, gravel, paving and water (6 PNG, 2026-12-05, made seamless and graded: `painted-plan.md`); a stone wall's, stakes' and a bridge's strips (3 PNG, 2026-12-05, PixelLab's edit by text over the game's own patterns); wheat, potatoes and hemp young, growing and ripe, stubble (10 PNG, 2026-12-05; ripe and growing hemp re-graded the same day); a kitchen garden's single plants, cabbages, berry bushes, greens and tomato bushes (`garden_plants.png`, 2026-12-06, cut by `tools/garden_plants.py` from the garden's tiled picture of 2026-12-05, `tools/garden_rows.png`, whose two leek rows were covered by its own berry and greens rows that morning); the fields' single plants, tufts of stubble and pieces of furrow (`field_plants.png`, 2026-12-06, cut by `tools/field_plants.py` from the crops' and the stubble's pictures above); the oak's, the birch's and the maple's pictures in autumn and in winter (14 PNG, 2026-12-05, PixelLab's edit by text of the summer pictures) and the oak and the birch wood from afar in those seasons (4 PNG, `tools/forest_tiles.py`); snow and ice (2 PNG, 2026-12-05); the two maples repainted green for spring and summer (2026-12-05, PixelLab's edit by text of their own pictures); the barn and the forester repainted over their new plans (2026-12-06, PixelLab's edit by text, `tools/paint_building.py`: the barn's roof one shingled gable, the forester's cutting line under a long shingled roof, its cabin kept), the town hall's north arm 50 of its 512 rows shorter, its stone end moved down to its footprint's edge (2026-12-06, by hand: `buildings/hall_cap.py` in `~/ashenfort-hd`); the tower painted again over its plan, its old roof kept and its new walls graded to the old's colours (2026-12-06, PixelLab's edit by text, `tools/paint_building.py`; `buildings/tower_keep.py` and `tower_grade.py` in `~/ashenfort-hd`); the people's parts, a villager's and a skeleton's (`people.png`, 2026-12-05, PixelLab's edit by text over plans drawn by `tools/people_plans.py`, laid out by `tools/people_atlas.py`: `npc-fidelity-plan.md`); two sheep, two pigs, two cows and two horses in the same atlas (2026-12-06, the same way); five carts - a horse cart, a covered wagon, a fire wagon, a hand cart and a water cart - and a heap of sacks and crates for their loads in the same atlas (2026-12-06, the same way, 60 generations); the soldiers' parts - an iron cap, a hood, a steel sword, a red shield and one of planks, a bow, a spear, a staff, mail and leather - in the same atlas (2026-12-07, the same way, 110 generations); the dead's - a rusted helm, rusted plate and a robe - in the same atlas (2026-12-07, the same way, 30 generations); the dead's beasts - a giant and its club, a hound, one of the bloated dead, a crow with its wings spread and folded - in the same atlas (2026-12-07, the same way, 60 generations); the villagers' tools - a pick, a hammer, a scythe, a saw, a stirring paddle, a fleshing knife, a knife, a peel, a pitchfork - and loads - a sack, a basket, meat, fish, a rolled hide, stone, a bucket, a bundle - in the same atlas (2026-12-07, the same way, 170 generations); a rowing boat empty and with its fisher, one upturned, nets on their poles, a hen, a dog standing and lying - in the same atlas (2026-12-07, the same way, 70 generations); goods lying out - an open crate, a closed crate, a loose heap, a barrel, loaves, iron bars - in the same atlas (2026-12-07, the same way, 60 generations); things by the doors - a bench, a washing line, a hay bale, a trough, a woodpile, a chopping block, a hive, an alehouse's table, a log seat, a smoking rack, an anvil - in the same atlas (2026-12-07, the same way, 110 generations); a charcoal kiln's wood stack and its burning mound, a mushroom farm's two racks of logs (the racks lightened by 1.45) - in the same atlas (2026-12-08, the same way, 40 generations with a single rack not used); a smith's rack of tools, a grindstone, a stand of mail, a yard's rail of planks and a work floor's split rail (darkened to 0.6) - in the same atlas (2026-12-08, the same way, 50 generations); the stone quarry repainted over its new plan as an open pit with a derrick, its tool shed kept (2026-12-06, PixelLab's edit by text, `tools/paint_building.py`, 25 generations); a felled broadleaf's and a spruce's trunk and a stack of logs (`felled.png`, 2026-12-06, PixelLab's edit by text over plans drawn by `tools/felled.py`, which lays out the atlas) | `assets/painted/` | PixelLab (its image generator, by hand; `dokumentation/painted-plan.md`) | **The MIT licence**, with the code |
| Sound effects and music (86 Ogg, each with its Content Credentials beside it) | `assets/audio/` | Stability AI's Stable Audio 3.0 (`tools/stability.py`) | **The MIT licence**, with the code - as far as there are rights in what a machine made |

## The art (PixelLab)

PixelLab's Terms of Service (https://www.pixellab.ai/termsofservice, last updated 2026-10-30):

- 1.3: "You own the copyrights to your creations, permitting usage for both commercial and
  non-commercial purposes with no need for permission."
- 3.3: "You are free to use, modify, and distribute the outputs from our tools for any purpose,
  except for training other models without our explicit permission."

So the art goes under the MIT licence with the code. One thing PixelLab asks of its users,
passed on here as a request: do not use these pictures to train image models.

## The sound and the music (Stable Audio)

**All of it is made by a machine**: generated 2026-11-28 (the cannon tower's shot and burst 2026-11-30) with Stability AI's Stable Audio 3.0
from the words in `tools/sounds.txt` and `tools/music.txt`, then cut, faded and levelled by
`tools/stability.py`. Nobody played or recorded any of it.

Stability's Terms of Service (https://stability.ai/terms-of-service, effective 2026-09-30):

- 4(a): "Subject to your compliance with our Terms, we assign to you all of our right, title,
  and interest (if any) in the Outputs." Nothing in them forbids giving the files out on their
  own, as ElevenLabs' terms do (below). So the sound goes under the MIT licence with the code.
- 3(b)(9) forbids "to represent or imply that an Output ... was human-generated, when it was
  not". It is said here, in the README, and in every file's own comments.
- 3(b)(10) forbids "to knowingly remove, obscure, disable, or circumvent any watermark, content
  credential, provenance information" that Stability applied to mark an output as made by AI.
  Stability signs every file it makes with Content Credentials (C2PA): "created by a trained
  model, stable-audio, Stability AI". An Ogg cannot hold them, so **every `NAME.ogg` has a
  `NAME.c2pa` beside it**: what was done to the file here, and inside it Stability's own
  credentials whole, its signature still good. `python3 tools/stability.py check` reads every
  one against its Ogg (it needs `c2patool`).
- 8(b): outputs are not to be used to train a model that competes with Stability's.

What that asks of whoever takes these files - passed on as requests, as PixelLab's is:

- **Keep each `.c2pa` with its `.ogg`**, and do not strip the comments in the Ogg; if you
  change a sound, say so in credentials of your own that keep these inside (`c2patool`).
- Do not pass the sound off as played or recorded by people.
- Do not train audio models on it.

In the built game the sound is inside the program, not files of its own: there the comments
in each Ogg still say what made it, and the `.c2pa` files stay with the source. The browser
build is the other way: its sound is files beside the game, as they are in the source, and
each Ogg has its `.c2pa` beside it there too (`tools/build.sh web`).

The `.c2pa` files are signed with `c2patool`'s test certificate: that part says only who cut
and levelled the file, which nobody need trust. That the sound is Stability's is signed by
Stability, and a C2PA reader shows it as the file each sound was made from.

## The sound before 2026-11-28 (ElevenLabs): taken out, the history too

Until 2026-11-28 the game's sound was generated with ElevenLabs, whose terms (as of
2026-10-09) allow the output in a game but not as files on their own:

- Sound effects (ElevenCreative Terms, https://elevenlabs.io/creative-terms, Exhibit 4): one
  "may not sell, resell, license, sublicense, distribute, or otherwise commercially exploit
  Output, or any part of it, on a standalone basis, or make Output available as isolated audio
  files or samples" unless ElevenLabs "expressly permits in writing".
- Music (Music Terms, https://elevenlabs.io/music-terms, 4.2): no "Music Library ... made
  available to third parties" without its written authorisation.

None of those files is in this repository, **nor in its history**: on 2026-11-28 the
history was written anew without them (the 110 files, every version of them, taken out of
every commit; the commits, their messages and dates as they were) and put into a repository
begun afresh, the old one kept private. An old commit checked out builds a silent game.
The first trailer played three of the old tunes under its pictures, which those terms allow;
it was made again with the new ones the same day.
