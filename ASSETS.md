# The art and the sound: whose they are, and under what

Ashenfort's code is under the MIT licence (`LICENSE`). Its art and sound were generated with
two services, and what may be done with them follows from those services' terms. Read
2026-11-28; this is a reading of the published terms, not legal advice.

| What | Where | Made with | Under |
|---|---|---|---|
| Art: icons, interface pieces, the font (135 PNG) | `assets/ui/` | PixelLab (`tools/pixellab.py`) | **The MIT licence**, with the code |
| Sound effects and music (84 Ogg) | `assets/audio/` | ElevenLabs (`tools/elevenlabs.py`) | **Not the MIT licence.** ElevenLabs' terms: in the game, yes; as files on their own, no |

## The art (PixelLab)

PixelLab's Terms of Service (https://www.pixellab.ai/termsofservice, last updated 2026-10-30):

- 1.3: "You own the copyrights to your creations, permitting usage for both commercial and
  non-commercial purposes with no need for permission."
- 3.3: "You are free to use, modify, and distribute the outputs from our tools for any purpose,
  except for training other models without our explicit permission."

So the art goes under the MIT licence with the code. One thing PixelLab asks of its users,
passed on here as a request: do not use these pictures to train image models.

## The sound and the music (ElevenLabs)

Generated 2026-11-18 to 2026-11-24, on a paid plan. ElevenLabs' terms as of 9 October 2026:

- Sound effects (ElevenCreative Terms, https://elevenlabs.io/creative-terms, Exhibit 4): rights
  in the output hold "only in respect of Output combined with other material, and you may not
  sell, resell, license, sublicense, distribute, or otherwise commercially exploit Output, or
  any part of it, on a standalone basis, or make Output available as isolated audio files or
  samples, or as part of any sound, sample, effects, or music library or other collection of
  sounds" - unless ElevenLabs "expressly permits in writing".
- Music (Music Terms, https://elevenlabs.io/music-terms, 4.2): "You must not, directly or
  indirectly, use Output to compile, create, or contribute to a Music Library ... unless
  ElevenLabs has expressly authorized that activity in writing", a Music Library being "any
  collection of Output, in whole or in part, made available to third parties for those third
  parties to use, license, download, or incorporate into their content, whether or not for
  payment".

What follows:

- **In the game: allowed.** The sound built into the program, and the music under the trailer,
  are output combined with other material. The game is free and makes no money, so the terms'
  limits on "Studio Games" do not touch it. No attribution is required on a paid plan.
- **As files anyone can take: not allowed.** They cannot be put under the MIT licence, and on
  the wording of the sound-effects clause not offered as separate files under a notice of their
  own either.
- **While this repository is private, nothing more is needed.** **Before it is made public,**
  one of these, the owner's to choose:
  1. ElevenLabs' permission in writing to keep the files in a public repository of a free game,
     outside the code's licence. To ask their support: may sound effects made on a paid plan sit
     as separate files in such a repository; is a repository holding fifteen tunes a "Music
     Library", and will they authorise it under 4.2.
  2. The files out of the public repository - and out of its history, where every version of
     them is: a history written anew without `assets/audio/`, or a new repository begun from
     today's files. The game builds without them (`build.rs` takes whatever is there, or
     nothing) and is then silent; builds with sound are made from a copy of the files kept
     elsewhere.
  3. Other sound: recorded, bought with a licence that allows it, or CC0.
- Whoever takes this code may build a silent game from it freely, and must bring sound of
  their own.
