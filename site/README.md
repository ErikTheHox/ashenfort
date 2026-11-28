# The website

The promotion site for Final Defense: plain HTML, served by GitHub Pages once the repository is
public. The plan is in [`dokumentation/website-plan.md`](../dokumentation/website-plan.md).
Built so far: the pictures (phase 1, 2026-11-28).

## The pictures (`img/`)

Made by the game itself, with no window:

```
cargo build --release
./target/release/final-defense --headless --scenario promo --out site/img
```

About two minutes. What each picture is, and how the town in them is grown, walled and
attacked: `src/promo.rs`, and the `promo` row of *Headless scenarios* in
[`dokumentation/running.md`](../dokumentation/running.md).

| Pictures | Of |
|---|---|
| `title`, `title-storm` | The title's town at dusk, dry and in its thunderstorm |
| `grow-1` to `grow-4` | One town of the villagers' own, the same view on days 2, 5, 10 and 18 |
| `first-days`, `farm`, `market`, `night`, `autumn`, `valley` | That town's first year |
| `wall`, `wall-close` | Walled on the east, towers and soldiers on the wall |
| `horde`, `gate` | 150 of the dead and three giants before the wall; the fight at the gate |
| `night-attack`, `fires` | As many again at dusk; houses burning |
| `winter`, `winter-night` | The town left alone, in snow |
| `map-fjord`, `map-highlands`, `map-lakes`, `map-plains` | A whole map of each kind (512 x 512) |
| `play` | The game with its interface, as the player sees it (1920 x 1080) |
| `card` | The picture shown where the site is linked (1200 x 628) |
| `favicon` | The wave timer's skull (a copy of `assets/ui/top/skull.png`) |

All but `play`, `card`, the maps and the favicon are 480 x 270: the frame of a 1920 x 1080
screen at the game's default pixel size. The page enlarges them by whole numbers with hard edges
(`image-rendering: pixelated`). To post them where nothing enlarges them, `FD_FULL=1` before the
command writes each at 1920 x 1080 as well, in `img/full/` (git-ignored).

When the game changes the town grows otherwise: run it again and look the pictures over before
committing them.
