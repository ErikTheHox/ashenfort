# Music and sound (research and plan)

**Since 2026-11-28 every sound and tune is Stability AI's Stable Audio, not ElevenLabs'** - made
again from the same words, because ElevenLabs' terms keep its files out of a public repository
(the last section, *Sound that can be given away*). What follows is as it was written.

Status: research 2026-11-18; the owner's choices in (end of this file). Phase 2 (town life)
built 2026-11-18: five ambience beds (`amb_town_day`, `amb_town_night`, `amb_forest_day`,
`amb_forest_night`, `amb_river`), looped all the time on an ambience track and faded each frame
to what fills the screen (people and buildings, trees, water, sampled on a 9 x 9 grid) and the
hour (dusk and dawn between), quieter zoomed out; the strokes of work drawn on screen
(`Renderer::beats`: axe, hammer - an anvil at a smith's - saw, scythe, spade, fork); animals by
the town; an ambience volume. The builders' cheer only for the first building of each kind - and
since 2026-11-20 not at all (the owner: "the cheering when finishing needs to stop"; the crowd,
hearts and flag round a finished building are still seen).
Phase 3 (music) built the same day: `town_day` and `town_night` (2.5 min each, ElevenLabs music,
prompts in `tools/music.txt`), streamed on a music track, a 6 s fade from one to the other when
the hour turns, none out of a game; a music volume. The threat and battle tunes (two each,
2026-11-19): from the raid's horn while the dead march in, and while they are close to the town
or its soldiers; back to the town's 20 s after (`architecture.md`, Sound). Since 2026-11-25 (the owner's) the battle's tune fades out the moment the battle is over, with quiet after it till then. Since 2026-12-05 (the owner's: "when enemies disengage make the battle music stop") the battle is its blows, not the dead's nearness: its tunes start with the first blow between the dead and the town, and 5 s after the last they fade out over 5 s (`battle-music-fade-plan.md`); the threat's play while the dead march in and muster. Since 2026-11-24 (the
owner's choice, all of what was offered): two more night tunes (`town_night_2`, `_3`), two for
winter days while snow lies (`winter_day`, `_2`), the title menu's (`title`; since the title's
scene, also 2026-11-24, not played: the title plays the inn's, the owner's choice) and an inn's of an
evening (`tavern`); and the sounds `amb_tavern`, `amb_wind_winter`, `pig`, `horse` and `march`
(three takes each). None of them has been listened to yet: the owner's pass on Windows (F8) is
still to come.

Changed 2026-11-19 at the owner's ask ("the early game's sounds: no music; doors, a voice and
a single walker that sound bad - better music in their place"): the town's day and night beds
(voices, footsteps, doors), the tavern's and the gate's sounds are gone; birds, the river, work
and animals stay. Rain (`amb_rain`) plays over everything, as hard as it falls. The four day
tunes are new - soft and melodic: lute, recorder, harp - and the music sits 4 dB higher
(`MUSIC_GAIN_DB`), its volume 8 by default (was 6): it had played some 10 dB under the beds.

Tuned 2026-11-18 at the owner's ask ("slightly too many hammer noises", "animal noises do not
fit when there really are no animals", birds "half them in strength", "some town music is
wanted, just medieval tunes", hammers "decrease the speed and repetitiveness"):
- **Work:** one stroke at a time, the nearest the middle of the screen, then 0.5 to 1 s of none
  (`WORK_GAP`), 2 dB quieter; the hammer has four takes (`hammer_1` to `hammer_4`). A start of
  50 builders is a steady knocking, not a din.
- **Animals:** only where one is drawn: cattle or sheep by a farm keeping them (zoom 1 or 2), at
  most one every 12 to 24 s (`ANIMAL_GAP`), 10 dB quieter at night (`NIGHT_ANIMAL_DB`). No hens
  or dogs: the owner, the same day, "we don't have dogs right now, same for chickens" - `hen_1`
  and `dog_1` are gone, and the town's day bed was made again without its hens.
- **Night:** the town's night bed 6 dB quieter, the forest's (crickets, an owl) 12 dB.
- **Birds:** the forest beds 6 dB quieter (`BED_DB`), and as loud as the share of trees on
  screen - no forest, no birds (the old floor of 8% is gone).
- **Music:** three more day tunes, `town_day_2` (lute, recorder, hand drum), `town_day_3`
  (fiddle, hurdy-gurdy) and `town_day_4` (harp, wooden flute), plain background medieval; the
  day's tunes are taken in turn, 8 s of quiet between (`MUSIC_QUIET`, was 25).
Phase 1 built 2026-11-18: kira, the effects track and its volume, `Game::sounds`, and 24 effects (16 noises,
most in two takes) generated with ElevenLabs. The work sounds (axe, hammer, saw at the
animation's beat) move to phase 2, with the ambience. The key is restricted to sound effects
and music, so `tools/elevenlabs.py balance` is refused (it needs `user_read`).

The owner's ask (2026-11-18): research how to add music and sound effects to the game; paying
for AI APIs is fine.

## Where the game stands

- No audio at all. macroquad's `audio` feature is off (`Cargo.toml`). Even on, macroquad's
  audio is minimal: load a whole file, play it (looped or not) at a volume, stop it. No panning,
  no pitch, no crossfades, no streaming.
- The window (`app.rs`) is the only code that touches the platform, and it already has a
  settings file (`settings.rs`) and a settings page, where volume sliders would go.
- The sim has no event queue: the renderer reads the game's state each frame. Sounds that come
  from moments (a blow, an arrow loosed, a wall falling) need the sim to note them.

## The AI services

| Service | Music | Sound effects | Price | Licence for a game | Notes |
|---|---|---|---|---|---|
| **ElevenLabs** (Eleven Music, Sound Effects) | Yes, instrumental or with vocals, 3 s to 5 min a track; *composition plans* (up to 30 sections, each with its own text, length and styles); *inpainting* (reuse a slice of a stored track, e.g. to make a seamless loop); stem separation (2, 4 or 6 stems) | Yes, 0.5 to 22-30 s, a `loop` option for ambience | API: music $0.15 a minute, sound effects $0.12 a minute (pay as you go) | Commercial use on paid plans; trained on licensed music; film, TV and *large studio* games need Enterprise | One account and one key for both; the strongest tools for game music (sections, loops, stems) |
| **Google Lyria 2** (Vertex AI) | Instrumental only, 30 s clips, 48 kHz WAV | No | $0.06 per 30 s | Google Cloud generative AI terms; SynthID watermark | Clips too short for whole tracks; needs a Google Cloud project |
| **Stable Audio 2.5** (Stability AI) | Yes, up to about 3 min | Yes, good at sound design | Roughly $0.08-0.20 a generation (reports differ) | Commercial use under the API terms | A strong second choice for effects |
| **Mubert** | Generated streams and loops, a loop mode | No | Subscription | For products | Built for live adaptive music, which needs a connection at run time: not for us |
| **Suno** | The best-known for songs | - | No public API (partner program only, by invitation) | Unclear for games | Out |
| **Udio** | - | - | - | - | Out: downloads and stems disabled since its 2025 settlement |

**Recommendation: ElevenLabs for both.** It is the only one with a self-serve API that covers
both, it has the tools game music needs (sections, loops, stems), and it costs little at our
scale (below). Stable Audio is the fallback for an effect ElevenLabs does badly.

**Nothing is generated while playing.** Every track and effect is generated once, by a script,
listened to, and committed - as the art is with PixelLab. The game ships the files and needs no
connection or key.

## What it would cost

| What | Amount | Generated (with retries) | Cost |
|---|---|---|---|
| Music: about 10 tracks of 2-3 min | ~25 min kept | ~100 min | ~$15 |
| Effects and ambience: about 70 sounds, 3 variants each | ~210 clips, ~5 s | ~20 min | ~$3 |

Under $25 for the whole first set; a paid ElevenLabs plan (from $6 a month) covers the commercial
licence.

## How it would work in the game

- **The player:** [`kira`](https://docs.rs/kira) (0.12) in place of macroquad's audio. Mixer
  tracks (music, effects, ambience) with their own volumes; tweens for crossfades; streaming
  for music (not decoded into memory whole); a spatial track for panning by where on screen a
  sound comes from. Built on `cpal`: WASAPI on Windows (pure Rust, so the Windows cross-build
  needs nothing more); on Linux it needs `libasound2-dev` to build - on the VM and in WSL. With
  no sound device (the headless runs, the tests) the game runs silent.
- **The files:** Ogg Vorbis, loudness-matched (`ffmpeg` with `loudnorm`), built into the exe as
  the art is (`include_bytes!`): about 25-30 MB of music at 96-128 kbps, a few MB of effects.
  Descriptions kept in `tools/sounds.txt` and `tools/music.txt`, a `tools/elevenlabs.py` like
  `tools/pixellab.py`, the key in `ELEVENLABS_API_KEY` (never printed).
- **Sounds from moments:** the sim notes them in `Game::sounds` (where, what; not saved, emptied
  every frame): a blow, an arrow loosed, a bolt, a hit, a wall section falling, a building
  finished (the cheers already noted), a fire catching, a raid setting out (a horn), a giant's
  club. The window plays those on screen, louder the nearer the camera is (zoom), panned by
  where they are.
- **Sounds from what is seen:** each frame the window samples the villagers in view at work and
  plays the work's sound on the animation's beat - an axe, a hammer, a saw, the anvil, a scythe -
  at most a few at once, the nearest first.
- **Ambience** from the camera and the world: forest birds by day and crickets by night where
  trees fill the view, water near rivers and the sea, the bustle of the town where people are,
  wind, rain and thunder with the weather, fire where buildings burn. Layers faded in and out.
- **Music by state:** title; peace by season (four tracks) and by night; *threat* when a raid
  is due today or the dead are on the map; *battle* while soldiers fight; *giants* when one is
  near the wall. Crossfades of a few seconds, never cut mid-phrase.
- **Settings:** a master volume (2026-11-25) over the music, effects and ambience volumes, and mute, on the settings page and in
  `settings.txt`.

## A first sound list

- **Work:** axe on wood, tree falling, hammer on timber, saw, anvil, bellows, grindstone,
  scythe, spade, well rope, millstone, bread oven, hay fork, cart wheels and a horse's hooves.
- **Town:** a building finished (a small cheer), a door, a bell for the start of a raid, the
  tavern's murmur at night, children playing, cattle, sheep, a horse.
- **War:** bowstring and arrow, arrow striking bone or wood, sword on bone, spear thrust, a
  skeleton's rattle and its blow, a soldier falling, the company's horn, the ballista's wind and
  thump, a bolt striking, a giant's step, roar, club on a palisade, a wall section falling,
  a building smashed, fire catching and burning.
- **Ambience loops:** forest day, forest night, river, sea, wind, rain, storm, town by day,
  town by night, a burning building.
- **Interface:** a button, a panel opening, a building placed, a refusal, saving.

## Building sounds (ideas, 2026-11-18)

The owner asked to think about sounds for buildings. The rule as for work: heard only zoomed in,
from a building on screen that is working now (staffed, with what it needs), one at a time, now
and then - a town of busy buildings must not become a din.

- **Mill:** the sails' slow wooden creak in the wind; a watermill's wheel splashing.
- **Drain mill:** its wheel and a gush of water through the sluice.
- **Mines:** a pick on rock deep down, the headframe wheel creaking, an ore cart's rumble.
- **Smelter and charcoal burner:** the furnace's low roar and the bellows; the kiln's crackle.
- **Smithy and weaponsmith:** the anvil (as now), plus a hiss of quenching now and then.
- **Bakery:** the oven door and the crackle inside; at dawn, the busiest hour.
- **Brewery:** bubbling vats, a barrel rolled.
- **Tavern:** at night, murmur, mugs and a lone fiddle - the only music in the world itself.
- **Market:** voices haggling by day.
- **Well:** the rope and a bucket splashing, when someone draws water.
- **Dock:** rope creaking, oars, water against the planks.
- **Gate:** creak and chains as it opens and closes.
- **Chamber of war:** a drum while it recruits.
- **Graveyard:** a single bell toll at a burial.

Recommended first: the mill, the mines, the tavern at night and the gate. Each is tied to
something seen moving or happening, which is what makes a sound feel right.

*Built 2026-11-19 (the owner: "do ... 7"):* every 7 to 14 s (`BUILDING_GAP`), zoomed in a little
(view 2 or nearer), the building nearest the middle of the screen of these is heard, 6 dB under
full: a mill or drain mill with hands at work (`mill_1`, sails and gears), a mine being worked
(`mine_1` a pick; `mine_2`, its cart, removed 2026-11-23), the tavern by night (`tavern_1`: voices, mugs, a
fiddle), a gate someone is within 8 px of (`gate_1`: creak and chain - the gates themselves
never shut). Generated with ElevenLabs, levels and spectrograms checked.

## Phases (one PR each)

1. **The player and effects:** `kira`, the mixer and volumes, the settings, `Game::sounds`, the
   moments above, and the first effects generated.
2. **Ambience and work sounds:** the layers from the camera and the world, the work at the
   animation's beat.
3. **Music:** the tracks, the states and crossfades, the title menu's theme.

## The owner's answers (2026-11-18)

- **Service:** ElevenLabs for both.
- **The music's feel:** sparse, cold medieval folk - a fiddle, a drone, a frame drum, low
  strings - turning to drums and brass for raids.
- **Where to start:** effects and ambience first; music after.

## The questions as asked

1. **Service:** ElevenLabs for both (recommended), or a mix.
2. **The music's feel:** for example sparse, cold medieval folk - a fiddle, a drone, a frame drum,
   low strings - turning to drums and brass for raids; or dark ambient; or full orchestral.
3. **Where to start:** effects and ambience first (recommended: the game feels alive at once,
   and the plumbing is the same), or music first.
4. **A key:** an ElevenLabs API key in `ELEVENLABS_API_KEY` on the VM (and WSL if generated
   there), set as `PIXELLAB_SECRET` was.

## Sources

- ElevenLabs: [API pricing](https://elevenlabs.io/pricing/api),
  [Music API](https://elevenlabs.io/eleven-music-api),
  [composition plans](https://elevenlabs.io/docs/eleven-api/guides/how-to/music/composition-plans),
  [inpainting](https://elevenlabs.io/docs/eleven-api/guides/how-to/music/inpainting),
  [stems and loops](https://elevenlabs.io/blog/eleven-music-new-tools-for-exploring-editing-and-producing-music-with-ai),
  [sound effects](https://elevenlabs.io/docs/overview/capabilities/sound-effects).
- Google: [Lyria 2 on Vertex AI](https://docs.cloud.google.com/vertex-ai/generative-ai/docs/model-reference/lyria-music-generation).
- Stability AI: [Stable Audio 2.5](https://stability.ai/news/stability-ai-introduces-stable-audio-25-the-first-audio-model-built-for-enterprise-sound-production-at-scale),
  [pricing report](https://www.usagepricing.com/blueprint/activity/stability-ai-2026-10-23-stable-audio-api-price-cut).
- Suno: [partner program](https://www.digitalmusicnews.com/2026/07/03/suno-is-opening-an-api-partner-program/).
- Game music services compared: [cinevva](https://app.cinevva.com/guides/ai-music-generators-games).
- Kira: [docs.rs](https://docs.rs/kira/).

## Town sounds: research (2026-11-20)

The owner's ask: how other games make a town sound alive, after the town's own beds (voices,
footsteps, doors) sounded bad and repetitive and were taken out.

**What others do**
- *Banished* plays plain mono or stereo samples tied to actions - an axe on a tree, a hoe in
  the soil - panned and set in volume by where they are; weather mutes and muffles the mix
  (a snowstorm: the wind comes forward) ([Shining Rock, 2013](https://shiningrocksoftware.com/2013-09-25-audio/)).
- *Manor Lords*: from up close you hear the firewood crackle, livestock in the fields, the
  villagers about their work, and workers talking at their worksites; you can almost tell by ear
  whether the village thrives; winter is sparse and quiet ([GameGeeker](https://gamegeeker.com/games/manor-lords/review?market=PL), [PC Gamer](https://pcgamer.com/games/city-builder/a-medievalists-take-on-manor-lords-it-represents-medieval-peasants-and-their-lives-more-fully-than-most-games)).
- *Farthest Frontier*: wind, birds, water and an axe where they should be - "no more, no less"
  ([GameGeeker](https://gamegeeker.com/games/farthest-frontier/review?market=US)).
- *Crusader Kings III*: one map-wide ambience parameter instead of hundreds of emitters
  ([dev diary](https://forum.paradoxplaza.com/forum/threads/crusader-kings-iii-dev-diary-54-a-sound-plan.1465030/post-27409650));
  *Cities: Skylines II* weighs distance and the number of sources against the camera
  ([Paradox](https://paradoxinteractive.com/games/cities-skylines-ii/features/sound-music)).
- Detail sounds (a voice, a door) do not belong in a looping bed: the ear learns them and the
  loop shows; play them as separate events at random times instead ([Splice](https://splice.com/blog/audio-soundscape-for-video-games)).
  Repetition tires the ear - vary the takes, the timing and the pitch ([A Sound Effect](https://asoundeffect.com/game-audio-immersion/)).
- A crowd's size is not well told by volume alone: more voices, not a louder one
  ([Prototype's New York](https://www.gamedeveloper.com/audio/dynamic-game-audio-ambience-bringing-i-prototype-i-s-new-york-city-to-life)).
- Close sounds plain, far ones a little exaggerated in distance (muffled, diffuse); and test
  them in the game, not alone ([Designing Sound](https://designingsound.org/2012/12/creating-the-spaces-of-ambience)).

**What this means here (recommended, not built)**
1. No town bed with words, steps or doors in it again. Keep the beds to what has no detail:
   birds, river, rain, wind.
2. The town is heard through what is seen doing something, as now (work strokes, animals, a
   mill, a mine): one at a time, near the middle of the screen. Add more acts the same way -
   a cart's wheels on a road, a door shut by someone going in - each with four or more takes,
   pitch varied a little, and a gap of 10-20 s between any two of a kind.
3. A murmur only where a crowd is seen: by the market, the tavern, the hall, with many villagers
   on screen and zoomed in - indistinct, no words (ElevenLabs: "distant indistinct murmur of a
   crowd, no words"), muffled, more of it with more people rather than louder.
4. Zoomed out: only the beds and a faint, muffled murmur; zoomed in: the details. Winter and
   night sparse; rain muffles everything under it.
5. Each new sound tried in the game, at x1 and x8, before it stays.

**Built (2026-11-20, the owner: "go for town sounds, make it little lower than earlier tests,
background music is wanted").** All five, the music untouched: the crowd's murmur in two beds
(few and many voices, low-passed to sound far off), carts and horse carts rolling and doors shut
as single sounds with four takes each and 10-20 s gaps, all well under the old town beds; zoomed
out only a faint murmur; night, winter and rain quieter. The bed levels had slipped a place when
the town beds were taken out (#168: birds at full, river and rain 6 and 12 dB down) and are set
by name again. Not yet tried at x1 and x8 by ear (no sound device on the VM): the owner's to
judge.

## The saw (2026-11-20)

The owner liked the saw ("strong and fits the game"): it is heard on building sites too - a
builder's stroke one time in four (`SAW_SHARE`) - as at a carpenter's, but at most every 6 s
(`SAW_GAP`) and 2.5 dB (25%) quieter (`SAW_DB`); otherwise the hammer. (Replaced 2026-11-23,
below.)

## The owner's listening pass (2026-11-23)

The owner listened with the sound list (F8) and judged the effects:

- **Hammers all bad**, so `hammer_1..4` are gone. **Building sites** are a looped worksite bed,
  `amb_worksite` (mallets at different paces, a saw, timber set down, a call now and then; at
  `BED_DB` -12). Its level is the square root of builders seen at their place on a site over
  `WORKSITE_FULL` (4), so one builder alone is still heard (about -30 dB). It is quieter zoomed
  out (1/view, at least a fifth) and in rain and winter. Builders on sites play no strokes
  (`Renderer::beats` leaves them out).
- **Workshops** (a carpenter's sawing and hammering at the cart): the saw, not a hammer (the
  owner: "for workshops, saw sounds more than hammers"). It plays at most every `SAW_GAP` (6 s),
  with no sound between. Smiths still play the anvil.
- **Anvil good.** `blade_1/2` sounded like an anvil, so they are now `anvil_3/4` (four anvil
  takes). New `blade_1/2` (a skeleton's hit) are a dull hit on flesh and cloth, with no metal.
- **Axe:** `axe_1` was bad. It is remade, and `axe_3` is added (three takes).
- **Bow:** `bow_1/2` are remade as a plain bowstring release (no whoosh, no impact).
- `falls_2` (armour clank) and `mine_2` (the ore cart) are removed. The mine plays `mine_1`, the
  repeated pick strikes the owner liked.
- **Spade:** `spade_1` is remade as loose dirt lifted and tipped.
- **Fire:** a new looped bed, `amb_fire` (roaring flames, crackling and popping timber, a beam
  cracking; `BED_DB` -4). Its level is the square root of buildings seen burning over
  `FIRE_FULL` (3), quieter zoomed out, not muffled by rain. The `alight` one-shot still plays
  when a fire catches.

The new files have been checked only by their levels (the blades have almost nothing above
3 kHz: -54 and -46 dB, against -25 dB for the anvil). Nobody has listened to them yet; the owner
is to judge with F8.

- **Removed, 2026-11-25** (the owner: "they are just bad"): `axe_3`, `bow_2` and `spade_1` - files
  and their lines in `tools/sounds.txt`. Axes keep two takes, the bow one; digging is silent until
  a better spade is made.

## Sound that can be given away (2026-11-28)

**Why.** The game is to be open source, its repository public. ElevenLabs' terms allow its
sound in the game but not as files anyone can take (`ASSETS.md`), so the 84 files cannot lie
in a public repository. (Packing them into one file that the source unpacks changes nothing:
the files are still given out on their own. A pack kept private, built into the official
builds only, would do - but then nobody else can build the game with its sound.) The owner
asked which makers of sound allow it.

**What their terms say** (read 2026-11-28; "silent" means standalone files are not forbidden,
which is less than being allowed in so many words; nothing here is a lawyer's word):

| Source | What | The files given away | Cost |
|---|---|---|---|
| Stable Audio 3.0 (Stability AI, the API) | music and effects | yes: what is made is assigned to the maker; silent on standalone files | 8 credits ($0.08) a generation, any length |
| Stable Audio's open models, run at home (3.0 Small and Medium, a Small for effects) | music and effects | yes: "You own any outputs" (the Community License; free under $1M revenue) | none |
| ACE-Step, YuE (open models, run at home) | music | yes (MIT, Apache-2.0; no service's terms) | none |
| AIVA Pro | music | the copyright is the user's, but no "large scale upload or licensing to any third party" | about EUR 49 a month |
| Sonilo, Mirelo | effects | on paid plans | $12 to $20 a month |
| Kenney, Freesound (CC0 only), OpenGameArt (CC0 only) | recorded sounds | yes (public domain) | none |
| incompetech | music | yes, with credit (CC BY 4.0) | none |
| SFX Engine, Beatoven.ai, Udio, Mubert, Soundraw, Loudly, Pixabay, Sonniss | | **no** - as ElevenLabs | |
| Suno, Adobe Firefly, MusicGen and AudioGen, OptimizerAI | | unclear | |

**The trial** (the owner's key in `STABILITY_API_KEY`; `tools/stability.py` reads the game's
two lists). Seven sounds made from the game's own words - the title's tune, the horn, a sword,
an axe, thunder, the forest loop, a cow - beside the game's own on a page
(`shots/audio-trial/index.html`, not committed). The owner, having listened: "All sounds in
audio-trial\new are flawless, cant tell it is a different engine i like it". (The spectrograms
had made the horn and the cow look duller than ours: a spectrogram is not hearing.)

**The switch (2026-11-28).** All 84 sounds and tunes made again with Stable Audio 3.0 from
the same words, each as loud as the file it took the place of; the ElevenLabs files are out of
the repository (and since the same day out of its history: `ASSETS.md`), `tools/elevenlabs.py` with them. The
page in `shots/audio-trial/` plays every old sound beside its new one; in the game F8 does.
The owner has heard seven of them; the other 77 are to be heard, and any that fails made again
(`python3 tools/stability.py batch NAME`: other luck, 8 credits).

- **Words the service refuses.** Its moderation would not make nine of the war's and the
  fire's sounds as they were worded (a club slamming down, a bolt into a body, a person
  falling dead, a ballista firing, a house on fire - and, it seems, "boom" and "hard"). They
  are asked for by what is heard: a log falling onto planks, a sack dropped on earth, a pole
  into wet sand, a bonfire (`tools/sounds.txt` has the words used). Refused requests cost
  nothing; the tool tells them and goes on.
- `anvil_3` and `anvil_4` had no words (they were blades that sounded like anvils): they have
  words of their own now.
- `saw_1` is made with `--whole`: a saw goes back and forth, which the tool would else take
  for a second blow.

**Where a sound comes from stays with it** (the owner, 2026-11-28: Stability's terms forbid
knowingly removing "any watermark, content credential, provenance information" it applied).
What the API sends is a WAV signed with Content Credentials (C2PA): made by a trained model,
`stable-audio`, publisher Stability AI, signed by Stability's certificate. Turning it into an
Ogg drops that, and an Ogg cannot hold credentials (`c2patool`: "type is unsupported"). So:

- **Beside every `NAME.ogg` a `NAME.c2pa`** (C2PA's own way for files that cannot hold them),
  written by `c2patool`: what was done to the file here (cut, faded, levelled, turned into
  Ogg), and the API's file as what it was made from - Stability's credentials whole inside,
  its signature still good. The tool checks each after writing it (the Ogg's hash, Stability's
  manifest inside), makes nothing without `c2patool`, and `python3 tools/stability.py check`
  goes over all of them. They are committed with the sounds (24 kB each).
- **In the Ogg's own comments, in words:** made by a machine, which (`SOURCE`: Stable Audio
  3.0, the seed), from which words (`PROMPT`), what was done to it, the IPTC source type
  `trainedAlgorithmicMedia`, and the name of Stability's manifest.
- **Signed with `c2patool`'s test certificate** (anyone's): that part says only who cut and
  levelled, which nobody need trust; a certificate of the owner's can be given
  (`C2PA_PRIVATE_KEY`, `C2PA_SIGN_CERT`).
- **Not known:** whether Stability also puts a mark in the sound itself (its documents do not
  say). Nothing here tries to take one out; cutting, levelling and Ogg are ordinary editing.
- **In the built game** the sounds are inside the program, without the `.c2pa` files: the
  comments in each Ogg are still there, and the README and `ASSETS.md` say what made the sound.

**What the tool does that the API does not** (all with `ffmpeg`, `tools/stability.py`):

- **Whole seconds.** The API makes whole seconds and rounds down without a word (1.5 s asked,
  1 s made - found when ten sounds came out short): the next whole second is asked for and the
  sound cut to its length.
- **Short sounds.** A sound of a second or less - a blow, played on the stroke of a tool -
  starts where the blow does (10 ms before it first comes within 12 dB of its peak), and should
  a second blow as loud follow once the first has died away, the sound ends before it
  (`--whole` keeps it). The line the tool prints says when it cut.
- **Loops.** There is no loop setting: the sound is made 2 s longer and its end faded over its
  start, so the end runs into the beginning as the sound ran when made.
- **Loudness.** A sound is made as loud (LUFS) as the game's file of its name, so the mix set
  by ear stays (`--like DIR`: as DIR's file of its name); a sound with none before it gets -16
  (effects) or -20 (music). Peaks that would pass 1.5 dB under full scale are limited, and
  the written Ogg read back: more is put into the limiter (6 dB at most) till it is as loud as
  wanted, and it is lowered should a peak still pass full scale. All 84 came within half a
  dB of the files they took the place of; `wall_falls` and `fork_1` only with 7 to 8 dB of
  limiting, which the owner should hear.
- **The seed.** The result does not say which seed it came from, so the tool picks it, prints
  it and writes it in the Ogg's comments; `--seed N` makes the same sound again (it did). What
  the API made is kept in `~/.cache/ashenfort-audio`, so shaping the same sounds another way
  (`again`) costs nothing on the machine that made them.

**Done since (2026-11-28):** the ElevenLabs files taken out of the history, which was written
anew into a repository begun afresh (`website-plan.md`, *Going open source*), and the trailer
made again with the new tunes (`tools/trailer.sh`).
