#!/usr/bin/env bash
# A war film of the painted world, with its sound, and the short loop cut from it:
#
#   tools/film.sh NAME [OUT] [GAME]     NAME: war-star, war-giants, war-town, loop-dusk (`ashenfort --film`)
#                                       OUT: default shots/film; GAME: the built game
#
#   1. The game films itself in its window, off screen (needs xvfb-run):
#        xvfb-run ... ashenfort --film NAME --out OUT
#      -> OUT/NAME-silent.mp4 (1920 x 1080, 60 frames a second, no sound; the master),
#         OUT/NAME-shots.txt (each shot's name, start and length in seconds),
#         OUT/NAME-sounds.txt (each cannon shot and burst on screen: seconds, name, dB, pan)
#   2. The game's own music under it (assets/audio/music): the title's tune, the battle's
#      from a second before the dead are seen till the field lies quiet, a day in town to
#      the end, each faded into the next; over it the cannon and the bursts where the film
#      shows them, SFX_DB under the music - no more than one of each every fifth of a second.
#      -> OUT/NAME.mp4 (H.264, AAC), OUT/NAME.webm (VP9, Opus)
#   3. OUT/NAME-poster.jpg (the first shot, its words full), and OUT/NAME-loop.mp4 / .webm:
#      the shot `slaughter`, 960 x 540 at 30 frames a second, silent, for a page's top.
#
# With AF_KEEP=1 the game is not run again: OUT's master and lists as they are. The film
# prints what the town lost: a take that is not a victory is thrown away.
set -euo pipefail
cd "$(dirname "$0")/.."
NAME="${1:?which film: war-star, war-giants, war-town, loop-dusk}"
OUT="${2:-shots/film}"
GAME="${3:-$(cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p')/release/ashenfort}"
command -v ffmpeg >/dev/null || { echo "ffmpeg not found" >&2; exit 1; }
FF=(ffmpeg -hide_banner -loglevel error -y)

if [[ "${AF_KEEP:-0}" == 0 ]]; then
    [[ -x "$GAME" ]] || { echo "the game is not built: cargo build --release" >&2; exit 1; }
    xvfb-run -a -s "-screen 0 1920x1080x24" "$GAME" --film "$NAME" --out "$OUT"
fi
[[ -f "$OUT/$NAME-silent.mp4" && -f "$OUT/$NAME-shots.txt" ]] || { echo "no film $NAME in $OUT" >&2; exit 1; }

# A loop (loop-dusk) is all loop: the whole of it silent, 960 x 540 at 30 frames a second,
# as OUT/NAME.mp4 and .webm, and a picture of it for the page to show till it plays.
if [[ "$NAME" == loop-* ]]; then
    # (A shot named near... is filmed to be seen from half as far: the middle half of it kept.)
    FILTER=""; N=0
    while read -r SHOT AT LEN; do
        FIT="scale=960:540:flags=lanczos"; [[ "$SHOT" == near* ]] && FIT="crop=960:540:480:270"
        FILTER+="[0:v]trim=start=$AT:duration=$LEN,setpts=PTS-STARTPTS,$FIT[v$N];"; N=$((N + 1))
    done < "$OUT/$NAME-shots.txt"
    FILTER+="$(for ((k = 0; k < N; k++)); do printf '[v%d]' "$k"; done)concat=n=$N:v=1,fps=30[v]"
    "${FF[@]}" -i "$OUT/$NAME-silent.mp4" -an -filter_complex "$FILTER" -map "[v]" -c:v libx264 -preset slow -crf 26 -pix_fmt yuv420p -movflags +faststart "$OUT/$NAME.mp4"
    "${FF[@]}" -i "$OUT/$NAME-silent.mp4" -an -filter_complex "$FILTER" -map "[v]" -c:v libvpx-vp9 -crf 45 -b:v 0 -row-mt 1 "$OUT/$NAME.webm"
    # (Its still: the film's first frame, as the loop begins.)
    read -r SHOT AT LEN < "$OUT/$NAME-shots.txt"
    FIT="scale=1920:1080"; [[ "$SHOT" == near* ]] && FIT="crop=960:540:480:270,scale=1920:1080:flags=lanczos"
    "${FF[@]}" -i "$OUT/$NAME-silent.mp4" -frames:v 1 -vf "$FIT" -q:v 3 "$OUT/$NAME-poster.jpg"
    ls -la "$OUT" | awk -v n="$NAME" 'NR > 1 && index($9, n) == 1 { printf "  %8.1f MB  %s\n", $5 / 1048576, $9 }'
    exit 0
fi

start() { awk -v n="$1" '$1 == n { print $2 }' "$OUT/$NAME-shots.txt"; }
len() { awk -v n="$1" '$1 == n { print $3 }' "$OUT/$NAME-shots.txt"; }
calc() { awk "BEGIN { printf \"%.3f\", $* }"; }
END="$(awk '{ e = $2 + $3 } END { printf "%.3f", e }' "$OUT/$NAME-shots.txt")"
BATTLE="$(calc "$(start march) - 1.0")"
QUIET="$(calc "$(start field) - 0.5")"
M=assets/audio/music

# The cannon and the bursts: one copy of the sound for each time it is heard.
SFX_DB=-4
awk '{ if (!($2 in last) || $1 - last[$2] >= 0.2) { print; last[$2] = $1 } }' "$OUT/$NAME-sounds.txt" 2>/dev/null > "$OUT/$NAME-sounds-kept.txt" || true
sfx=""; heard=()
for name in cannon blast; do
    n=$(awk -v n="$name" '$2 == n' "$OUT/$NAME-sounds-kept.txt" | wc -l)
    [[ "$n" -gt 0 ]] || continue
    input=$([[ $name == cannon ]] && echo 4 || echo 5)
    sfx+="[$input:a]asplit=$n$(seq 0 $((n - 1)) | sed "s/.*/[${name}&]/" | tr -d '\n');"
    k=0
    while read -r t _ db pan; do
        l=$(calc "($pan > 0) ? 1 - $pan : 1"); r=$(calc "($pan < 0) ? 1 + $pan : 1")
        sfx+="[${name}$k]volume=$(calc "$db + $SFX_DB")dB,pan=stereo|c0=$l*c0|c1=$r*c1,adelay=$(calc "$t * 1000"):all=1[h${name}$k];"
        heard+=("[h${name}$k]"); k=$((k + 1))
    done < <(awk -v n="$name" '$2 == n' "$OUT/$NAME-sounds-kept.txt")
done
rm -f "$OUT/$NAME-sounds-kept.txt"
printf '%s' "$sfx
  [1:a]atrim=0:$(calc "$BATTLE + 2.5"),afade=t=in:st=0:d=0.6,afade=t=out:st=$(calc "$BATTLE - 0.5"):d=3[a1];
  [2:a]atrim=0:$(calc "$QUIET - $BATTLE + 2.5"),afade=t=in:st=0:d=1.5,afade=t=out:st=$(calc "$QUIET - $BATTLE - 0.5"):d=3,adelay=$(calc "$BATTLE * 1000"):all=1[a2];
  [3:a]atrim=0:$(calc "$END - $QUIET"),afade=t=in:st=0:d=2,afade=t=out:st=$(calc "$END - $QUIET - 2.2"):d=2.2,adelay=$(calc "$QUIET * 1000"):all=1[a3];
  [a1][a2][a3]$(printf '%s' "${heard[@]}")amix=inputs=$((3 + ${#heard[@]})):normalize=0:duration=longest,alimiter=limit=0.9:level=0[a]" > "$OUT/$NAME-filter.txt"
"${FF[@]}" -i "$OUT/$NAME-silent.mp4" -i $M/title.ogg -i $M/battle.ogg -i $M/town_day.ogg -i assets/audio/sfx/cannon.ogg -i assets/audio/sfx/blast.ogg \
  -filter_complex_script "$OUT/$NAME-filter.txt" \
  -map 0:v -map "[a]" -c:v libx264 -preset slow -crf 24 -pix_fmt yuv420p -c:a aac -b:a 160k -t "$END" -movflags +faststart "$OUT/$NAME.mp4"
rm -f "$OUT/$NAME-filter.txt"
"${FF[@]}" -i "$OUT/$NAME.mp4" -c:v libvpx-vp9 -crf 36 -b:v 0 -row-mt 1 -c:a libopus -b:a 96k "$OUT/$NAME.webm"

"${FF[@]}" -ss 2.5 -i "$OUT/$NAME-silent.mp4" -frames:v 1 -q:v 3 "$OUT/$NAME-poster.jpg"

"${FF[@]}" -ss "$(start slaughter)" -t "$(len slaughter)" -i "$OUT/$NAME-silent.mp4" -an \
  -vf "scale=960:540:flags=lanczos,fps=30" -c:v libx264 -preset slow -crf 25 -pix_fmt yuv420p -movflags +faststart "$OUT/$NAME-loop.mp4"
"${FF[@]}" -i "$OUT/$NAME-loop.mp4" -an -c:v libvpx-vp9 -crf 36 -b:v 0 -row-mt 1 "$OUT/$NAME-loop.webm"

echo
ls -la "$OUT" | awk -v n="$NAME" 'NR > 1 && index($9, n) == 1 { printf "  %8.1f MB  %s\n", $5 / 1048576, $9 }'
echo "the film is $END s long"
