#!/usr/bin/env bash
# Builds the game for release, into dist/ (git-ignored):
#
#   tools/build.sh                  every build this machine can make
#   tools/build.sh windows-x64      one or more by name
#   tools/build.sh --list           what there is, and what this machine can make
#
# The builds: windows-x64, windows-arm64, linux-x64, linux-arm64, and web (the
# game for a browser: dist/web/, a folder a web server serves - see below). From Linux or
# WSL the two Windows builds are cross-built with cargo-xwin, whatever the
# machine's processor; the Linux build is made for the machine's own processor
# only (the other needs that processor's linker and ALSA). GitHub builds all
# four, each on a machine of its own kind: .github/workflows/build.yml.
# Each lands as dist/ashenfort-VERSION-NAME[.exe]. Art and sound are built into
# it, so the one file is the whole game.
#
# web: the browser demo (dokumentation/website-plan.md) - ashenfort.wasm, the page
# that starts it (web/index.html, web/ashenfort.js) and miniquad's loader (gl.js,
# from the cargo registry), together in dist/web/. One thread, the small map, no
# sound, one save (kept by the browser, IndexedDB). A browser will not start it from a file: serve the folder
# (python3 -m http.server -d dist/web 8000) and open http://localhost:8000.
set -euo pipefail
cd "$(dirname "$0")/.."

declare -A TRIPLE=(
    [windows-x64]=x86_64-pc-windows-msvc
    [windows-arm64]=aarch64-pc-windows-msvc
    [linux-x64]=x86_64-unknown-linux-gnu
    [linux-arm64]=aarch64-unknown-linux-gnu
    [web]=wasm32-unknown-unknown
)
ALL=(windows-x64 windows-arm64 linux-x64 linux-arm64 web)

case "$(uname -m)" in
    x86_64) OWN=linux-x64 ;;
    aarch64 | arm64) OWN=linux-arm64 ;;
    *) OWN=none ;;
esac

# Why this machine cannot make build $1: nothing, if it can.
why_not() {
    case "$1" in
        windows-*)
            cargo xwin --version >/dev/null 2>&1 || echo "needs cargo-xwin: cargo install --locked cargo-xwin" ;;
        web)
            rustup target list --installed 2>/dev/null | grep -q '^wasm32-unknown-unknown$' || echo "needs the browser target: rustup target add wasm32-unknown-unknown" ;;
        "$OWN")
            pkg-config --exists alsa 2>/dev/null || echo "needs the ALSA headers: sudo apt-get install -y libasound2-dev pkg-config" ;;
        linux-*)
            echo "not from a $(uname -m) machine: build it on one of its own kind, or on GitHub (Actions > Build)" ;;
        *)
            echo "no such build (there are: ${ALL[*]})" ;;
    esac
}

command -v cargo >/dev/null || { echo "cargo not found: install Rust from https://rustup.rs" >&2; exit 1; }

if [[ "${1:-}" == "--list" ]]; then
    for name in "${ALL[@]}"; do
        why="$(why_not "$name")"
        printf '%-14s %-28s %s\n' "$name" "${TRIPLE[$name]}" "${why:+- $why}"
    done
    exit 0
fi

if [[ $# -eq 0 ]]; then
    WANTED=()
    for name in "${ALL[@]}"; do
        why="$(why_not "$name")"
        if [[ -z "$why" ]]; then WANTED+=("$name"); else echo "skipping $name: $why"; fi
    done
else
    WANTED=("$@")
    for name in "${WANTED[@]}"; do
        why="$(why_not "$name")"
        [[ -z "$why" ]] || { echo "$name: $why" >&2; exit 1; }
    done
fi
[[ ${#WANTED[@]} -gt 0 ]] || { echo "nothing this machine can build" >&2; exit 1; }

# Where cargo builds. A build folder on a Windows drive seen from WSL (/mnt/c ...)
# is slow and has crashed the compiler: on the Linux disk then, unless one is set.
target_dir() {
    cargo metadata --format-version 1 --no-deps | sed -n 's/.*"target_directory":"\([^"]*\)".*/\1/p'
}
TARGET_DIR="$(target_dir)"
probe="$TARGET_DIR"
while [[ ! -e "$probe" ]]; do probe="$(dirname "$probe")"; done
if [[ "$(stat -f -c %T "$probe" 2>/dev/null)" == "v9fs" ]]; then
    export CARGO_TARGET_DIR="$HOME/.cache/ashenfort/target"
    TARGET_DIR="$CARGO_TARGET_DIR"
    echo "the build folder would be on a Windows drive: building in $TARGET_DIR instead"
fi
VERSION="$(sed -n 's/^version = "\(.*\)"/\1/p' Cargo.toml | head -1)"

mkdir -p dist
MADE=()
for name in "${WANTED[@]}"; do
    triple="${TRIPLE[$name]}"
    echo "== $name ($triple)"
    rustup target add "$triple" >/dev/null 2>&1 || true
    if [[ "$name" == web ]]; then
        cargo build --release --locked --target "$triple"
        # The loader is miniquad's own, of the version the game was built with.
        # (miniquad is vendored while it carries a fix: vendor/miniquad. Else from the registry.)
        loader=vendor/miniquad/js/gl.js
        if [[ ! -f "$loader" ]]; then
            miniquad="$(sed -n '/^name = "miniquad"$/{n;s/version = "\(.*\)"/\1/p;}' Cargo.lock)"
            loader="$(find "${CARGO_HOME:-$HOME/.cargo}/registry/src" -path "*/miniquad-$miniquad/js/gl.js" 2>/dev/null | head -1)"
        fi
        [[ -f "$loader" ]] || { echo "miniquad's gl.js not found (vendor/miniquad/js, or the cargo registry)" >&2; exit 1; }
        rm -rf dist/web && mkdir -p dist/web
        cp "$TARGET_DIR/$triple/release/ashenfort.wasm" "$loader" web/index.html web/ashenfort.js dist/web/
        # The sound: not in the program there, but files beside it that the page fetches
        # once the game runs (web/ashenfort.js) - each Ogg with its Content Credentials
        # beside it, as in the source (ASSETS.md).
        for kind in sfx music; do
            mkdir -p "dist/web/audio/$kind"
            cp assets/audio/"$kind"/*.ogg assets/audio/"$kind"/*.c2pa "dist/web/audio/$kind/"
        done
        # The painted world's pictures too: fetched only once it is switched on
        # (src/painted.rs, fetch).
        mkdir -p dist/web/painted/buildings
        cp assets/painted/*.png dist/web/painted/
        cp assets/painted/buildings/*.png dist/web/painted/buildings/
        MADE+=("dist/web/ashenfort.wasm" "dist/web/audio" "dist/web/painted")
        continue
    fi
    case "$name" in
        windows-*) cargo xwin build --release --locked --target "$triple"; ext=.exe ;;
        *) cargo build --release --locked --target "$triple"; ext= ;;
    esac
    out="dist/ashenfort-$VERSION-$name$ext"
    cp "$TARGET_DIR/$triple/release/ashenfort$ext" "$out"
    MADE+=("$out")
done

echo
echo "built:"
for out in "${MADE[@]}"; do
    printf '  %s  (%s)\n' "$out" "$(du -sh "$out" | cut -f1)"
done
