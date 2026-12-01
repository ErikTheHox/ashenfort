#!/usr/bin/env bash
# Makes the trailer and the website's short loop, into a folder (default shots/trailer):
#
#   tools/trailer.sh [OUT] [GAME]     GAME: the built game (default: cargo's release build)
#
#   1. The game films itself:  ashenfort --headless --scenario trailer --out OUT
#      -> OUT/trailer-silent.mp4 (1920 x 1080, 60 frames a second, no sound; the master)
#         OUT/shots.txt (each shot's name, start and length in seconds)
#   2. The game's own music is laid under it (assets/audio/music): the title's tune, the
#      battle's from where the dead come, a winter's day at the end, each faded into the next;
#      and over it the cannon's shots and its shells' bursts where the film shows them
#      (OUT/sounds.txt: assets/audio/sfx/cannon.ogg and blast.ogg, as loud as the game plays
#      them there, SFX_DB under the music; since 2026-11-30, the owner's).
#      -> OUT/trailer.mp4 (H.264 and AAC, for every browser), OUT/trailer.webm (VP9 and Opus)
#   3. OUT/poster.jpg (the picture a page shows before the trailer plays), and
#      OUT/loop-attack.mp4 / .webm: the dusk attack and the fires, 960 x 540 at 30 frames a
#      second, silent, to play over and over behind a page's top.
#
# Needs ffmpeg (with libx264, libvpx-vp9, libopus). The game is deterministic: the same film
# from the same build. Watch it through before it goes on the site. With AF_KEEP=1 the game
# is not run again: OUT/trailer-silent.mp4 and OUT/shots.txt as they are.
set -euo pipefail
cd "$(dirname "$0")/.."
OUT="${1:-shots/trailer}"
GAME="${2:-$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')/release/ashenfort}"
command -v ffmpeg >/dev/null || { echo "ffmpeg not found" >&2; exit 1; }
FF=(ffmpeg -hide_banner -loglevel error -y)

if [[ "${AF_KEEP:-0}" == 0 ]]; then
    [[ -x "$GAME" ]] || { echo "the game is not built: cargo build --release" >&2; exit 1; }
    "$GAME" --headless --scenario trailer --out "$OUT"
fi
[[ -f "$OUT/trailer-silent.mp4" && -f "$OUT/shots.txt" ]] || { echo "no film in $OUT" >&2; exit 1; }

# A shot's start, and the film's end (seconds).
start() { awk -v n="$1" '$1 == n { print $2 }' "$OUT/shots.txt"; }
len() { awk -v n="$1" '$1 == n { print $3 }' "$OUT/shots.txt"; }
calc() { awk "BEGIN { printf \"%.3f\", $* }"; }
END="$(awk '{ e = $2 + $3 } END { printf "%.3f", e }' "$OUT/shots.txt")"

# The music: the title's tune till the dead come, the battle's from a second before them
# till the snow, a winter's day from there to the end.
BATTLE="$(calc "$(start horde) - 1.0")"
SNOW="$(calc "$(start snow) - 0.5")"
M=assets/audio/music
# The cannon and its shells: one copy of the sound for each time it is heard (`sounds.txt`:
# seconds, name, dB, pan), each set at its time, as loud and as far across as it was seen.
SFX_DB=-4
SFX_IN=(-i assets/audio/sfx/cannon.ogg -i assets/audio/sfx/blast.ogg)
sfx=""; heard=()
for name in cannon blast; do
    n=$(awk -v n="$name" '$2 == n' "$OUT/sounds.txt" 2>/dev/null | wc -l)
    [[ "$n" -gt 0 ]] || continue
    input=$([[ $name == cannon ]] && echo 4 || echo 5)
    sfx+="[$input:a]asplit=$n$(seq 0 $((n - 1)) | sed "s/.*/[${name}&]/" | tr -d '\n');"
    k=0
    while read -r t _ db pan; do
        l=$(calc "($pan > 0) ? 1 - $pan : 1"); r=$(calc "($pan < 0) ? 1 + $pan : 1")
        sfx+="[${name}$k]volume=$(calc "$db + $SFX_DB")dB,pan=stereo|c0=$l*c0|c1=$r*c1,adelay=$(calc "$t * 1000"):all=1[h${name}$k];"
        heard+=("[h${name}$k]"); k=$((k + 1))
    done < <(awk -v n="$name" '$2 == n' "$OUT/sounds.txt")
done
"${FF[@]}" -i "$OUT/trailer-silent.mp4" -i $M/title.ogg -i $M/battle.ogg -i $M/winter_day.ogg "${SFX_IN[@]}" -filter_complex "$sfx
  [1:a]atrim=0:$(calc "$BATTLE + 2.5"),afade=t=in:st=0:d=0.6,afade=t=out:st=$(calc "$BATTLE - 0.5"):d=3[a1];
  [2:a]atrim=0:$(calc "$SNOW - $BATTLE + 2.5"),afade=t=in:st=0:d=1.5,afade=t=out:st=$(calc "$SNOW - $BATTLE - 0.5"):d=3,adelay=$(calc "$BATTLE * 1000"):all=1[a2];
  [3:a]atrim=0:$(calc "$END - $SNOW"),afade=t=in:st=0:d=2,afade=t=out:st=$(calc "$END - $SNOW - 2.2"):d=2.2,adelay=$(calc "$SNOW * 1000"):all=1[a3];
  [a1][a2][a3]${heard[*]// /}amix=inputs=$((3 + ${#heard[@]})):normalize=0:duration=longest,alimiter=limit=0.9[a]" \
  -map 0:v -map "[a]" -c:v libx264 -preset slow -crf 23 -pix_fmt yuv420p -c:a aac -b:a 160k -t "$END" -movflags +faststart "$OUT/trailer.mp4"
"${FF[@]}" -i "$OUT/trailer.mp4" -c:v libvpx-vp9 -crf 34 -b:v 0 -row-mt 1 -c:a libopus -b:a 96k "$OUT/trailer.webm"

# The poster: the title, its words full.
"${FF[@]}" -ss "$(calc "$(start title) + 3.0")" -i "$OUT/trailer-silent.mp4" -frames:v 1 -q:v 3 "$OUT/poster.jpg"

# The loop: the dusk attack and the fires (no words on them), half the size, half the frames.
"${FF[@]}" -ss "$(start dusk)" -t "$(calc "$(len dusk) + $(len fires)")" -i "$OUT/trailer-silent.mp4" -an \
  -vf "scale=960:540:flags=neighbor,fps=30" -c:v libx264 -preset slow -crf 25 -pix_fmt yuv420p -movflags +faststart "$OUT/loop-attack.mp4"
"${FF[@]}" -i "$OUT/loop-attack.mp4" -an -c:v libvpx-vp9 -crf 36 -b:v 0 -row-mt 1 "$OUT/loop-attack.webm"

echo
ls -la "$OUT" | awk 'NR > 1 && $9 !~ /^\.+$/ { printf "  %8.1f MB  %s\n", $5 / 1048576, $9 }'
echo "the film is $END s long"
