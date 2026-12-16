//! Colours. Everything seasonal is a blend between four mid-season key colours,
//! rebuilt once per frame; world pixels are never rewritten when the season turns.

use crate::config::*;
use crate::rng::smoothstep;
use crate::time::{season_pos, Clock};
use crate::world::*;

pub type Rgb = [u8; 3];

pub struct Pal {
    /// Ground colour by ground type and wear level (wear / 16).
    pub ground: [[Rgb; 16]; GROUND_KINDS],
    /// What shows between the stones of rocky ground.
    pub scrub: Rgb,
    pub canopy: [Rgb; CANOPY_KINDS],
    /// Colour of every cover value at or above C_BUILDING, by that value.
    pub mat: [Rgb; MATERIALS],
    pub ember: [Rgb; 3],
    pub snow: [Rgb; 2],
    /// Snow that has been walked on.
    pub snow_trodden: Rgb,
    /// Hash thresholds (0..=256): a pixel shows snow when its hash byte is below.
    pub snow_ground: u32,
    /// How far the lakes and streams are turned to winter's ice (their
    /// colour, `key`), 0 to 1. The sea never freezes.
    pub ice: f32,
    /// The same beside a well-worn road, and against a wall: snow comes to
    /// the open land first and creeps in toward roads and buildings. In the
    /// thaw the roads clear first, and the drifts against the walls go last.
    pub snow_road: u32,
    pub snow_wall: u32,
    pub snow_roof: u32,
    pub snow_canopy: [u32; CANOPY_KINDS],
    /// Crop colour by crop and growth stage: bare soil when sown, greens while
    /// growing, the crop's own colour when ripe.
    pub crop: [[Rgb; 8]; CROPS],
    /// Tilled soil, as it shows between rows.
    pub soil: Rgb,
    /// Stubble: a pixel uses [1] when its hash byte is below the threshold.
    pub stubble: [Rgb; 2],
    pub stubble_thr: u32,
    /// The kitchen gardens (`Clock::garden`): how far they stand and
    /// whether they are dying back; and a withered plant's brown.
    pub garden: (f32, bool),
    pub withered: Rgb,
    /// 1 = full daylight, 0 = deep night.
    pub daylight: f32,
    /// Light multiplier applied to everything that is not lit by a fire.
    pub ambient: [f32; 3],
    /// Brightness (0..=256) of ground in the shadow of a building or a tree.
    pub shadow: u32,
    /// The weather: how hard it rains and how wet the ground is (0..=1), a
    /// puddle's colour, and whether washing hangs out to dry.
    pub rain: f32,
    pub wet: f32,
    pub puddle: Rgb,
    pub laundry: bool,
    /// How much cloud drifts over (0..=1), for the cloud shadows.
    pub cloud: f32,
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

fn scale(c: Rgb, f: f32) -> Rgb {
    [(c[0] as f32 * f).min(255.0) as u8, (c[1] as f32 * f).min(255.0) as u8, (c[2] as f32 * f).min(255.0) as u8]
}

/// The grass's colour at the middle of each season: spring, summer, autumn,
/// winter (`season_pos`).
pub const GRASS: [Rgb; 4] = [[76, 100, 54], [80, 94, 50], [94, 88, 52], [88, 92, 80]];

/// The bare earth's, the same way.
pub const DIRT: [Rgb; 4] = [[96, 76, 54], [118, 98, 68], [100, 80, 56], [104, 96, 86]];

/// The land's rock, sand and gravel, the same way: weathered and mossy, close
/// in tone to the land around them.
pub const ROCK: [Rgb; 4] = [[112, 110, 100], [118, 114, 102], [112, 106, 98], [116, 118, 120]];
pub const SAND: [Rgb; 4] = [[146, 132, 100], [156, 142, 106], [146, 130, 98], [150, 146, 136]];
pub const GRAVEL: [Rgb; 4] = [[118, 108, 94], [126, 116, 100], [118, 106, 92], [120, 116, 112]];

/// `keys` (`GRASS`, `DIRT`, ...) on this day of the year, `yf`
/// (`Clock::year_frac`), over their colour in the season `from` (0 spring,
/// 1 summer): how a painting of that season's ground is turned to the
/// frame's season. (The painted grass and earth are summer's, the rock,
/// sand and gravel spring's.)
pub fn turned(keys: [Rgb; 4], from: usize, yf: f32) -> [f32; 3] {
    let (now, then) = (key(keys, yf), keys[from]);
    [0, 1, 2].map(|i| now[i] as f32 / then[i] as f32)
}

/// How much of its colour the ground in `keys` keeps on this day of the year
/// over in the season `from` (0 to 1): the spread of the colour's channels
/// now over then - the frame's winter grass is near grey (`painted::GROUND`).
pub fn keeps(keys: [Rgb; 4], from: usize, yf: f32) -> f32 {
    let spread = |c: Rgb| (c.iter().max().unwrap_or(&0) - c.iter().min().unwrap_or(&0)) as f32;
    (spread(key(keys, yf)) / spread(keys[from]).max(1.0)).min(1.0)
}

/// How much darker the wet ground is (the frame's ground, a stone road and,
/// less, its roofs), 1 when dry: `Weather::wet`.
pub fn soak(wet: f32) -> f32 {
    1.0 - 0.14 * wet
}

fn key(keys: [Rgb; 4], yf: f32) -> Rgb {
    let (a, b, t) = season_pos(yf);
    mix(keys[a], keys[b], t)
}

/// How far the lakes and streams are turned to winter's ice, 0 to 1
/// (`Pal::ice`): as far as the snow lies (`time::snow_at`) - none in
/// autumn (the owner, 2026-12-16: "there is no snow, so I don't want ice in
/// autumn"; till then it came with the seasons' blend, `season_pos`, from
/// some 40% into autumn, and was half frozen when winter began).
pub fn ice(yf: f32) -> f32 {
    crate::time::snow_at(yf)
}

/// 1 in full daylight, 0 at night.
pub fn daylight(clock: &Clock) -> f32 {
    let (rise, set) = clock.sun();
    let t = clock.day_frac();
    smoothstep(rise - 0.035, rise + 0.035, t) * (1.0 - smoothstep(set - 0.035, set + 0.035, t))
}

impl Pal {
    pub fn new(clock: &Clock) -> Pal {
        let yf = clock.year_frac();
        let snow = clock.snow();

        // --- Ground ---------------------------------------------------------
        let grass = key(GRASS, yf);
        let grass_dry = key([[106, 104, 62], [120, 106, 62], [122, 98, 60], [104, 100, 86]], yf);
        let dirt = key(DIRT, yf);
        let packed = key([[114, 94, 68], [138, 118, 86], [118, 98, 70], [124, 116, 106]], yf);
        let bare = mix(dirt, grass, 0.25);
        let rock = key(ROCK, yf);
        let coal = [50, 48, 52];
        let iron = [134, 84, 60];
        let sand = key(SAND, yf);
        let gravel = key(GRAVEL, yf);
        let water = key([[58, 82, 98], [56, 86, 100], [54, 74, 88], [142, 158, 168]], yf);
        // A range's rock is cold and bare, unlike the mossy rock of the land;
        // the sea is darker than any lake, and never freezes.
        let mountain = key([[100, 102, 112], [108, 108, 116], [102, 98, 104], [118, 122, 134]], yf);
        let sea = key([[40, 68, 94], [38, 72, 98], [36, 60, 82], [44, 62, 84]], yf);
        let deep = key([[44, 66, 84], [42, 70, 86], [40, 58, 74], [116, 136, 152]], yf);

        let weather = clock.weather();
        // Wet ground and wet thatch are darker.
        let soak = soak(weather.wet);
        let mut ground = [[[0u8; 3]; 16]; GROUND_KINDS];
        for lvl in 0..16 {
            let w = (lvl * 16 + 8) as f32;
            // Piecewise ramp: base -> trampled -> dirt -> packed.
            let ramp = |base: Rgb| -> Rgb {
                let trampled = mix(base, dirt, 0.5);
                let (t0, t1, t2) = (WEAR_TRAMPLED as f32, WEAR_DIRT as f32, WEAR_PACKED as f32);
                if w < t0 {
                    mix(base, trampled, (w / t0).powi(2))
                } else if w < t1 {
                    mix(trampled, dirt, (w - t0) / (t1 - t0))
                } else {
                    mix(dirt, packed, (w - t1) / (t2 - t1))
                }
            };
            ground[G_GRASS as usize][lvl] = ramp(grass);
            ground[G_GRASS_DRY as usize][lvl] = ramp(grass_dry);
            ground[G_DIRT as usize][lvl] = ramp(bare);
            ground[G_ROCK as usize][lvl] = mix(rock, mix(rock, packed, 0.4), w / 160.0);
            ground[G_COAL as usize][lvl] = mix(coal, [78, 72, 70], w / 200.0);
            ground[G_IRON as usize][lvl] = mix(iron, [150, 116, 92], w / 200.0);
            ground[G_SAND as usize][lvl] = mix(sand, mix(sand, dirt, 0.5), w / 160.0);
            ground[G_GRAVEL as usize][lvl] = mix(gravel, packed, w / 200.0);
            ground[G_WATER as usize][lvl] = water;
            ground[G_DEEP as usize][lvl] = deep;
            // An old road: packed earth, as a worn road at its most.
            ground[G_ROAD as usize][lvl] = ramp(bare);
            ground[G_MOUNTAIN as usize][lvl] = mountain;
            ground[G_SEA as usize][lvl] = sea;
            for g in 0..G_WATER as usize {
                ground[g][lvl] = scale(ground[g][lvl], soak);
            }
            ground[G_ROAD as usize][lvl] = scale(ground[G_ROAD as usize][lvl], soak);
            // A stone road: from the dark of the joints (0) to its palest
            // cobbles (15) - `world_pixel` picks the shade cobble by cobble.
            ground[G_PAVED as usize][lvl] = scale(mix([80, 82, 86], [160, 162, 166], lvl as f32 / 15.0), soak);
            // A ditch: water running thin over a muddy bed.
            ground[G_DITCH as usize][lvl] = mix(water, [150, 178, 190], 0.3);
        }

        // --- Trees ----------------------------------------------------------
        let canopy = [
            [0, 0, 0],
            // Deciduous A: rust in autumn.
            key([[96, 128, 62], [76, 110, 50], [156, 98, 46], [90, 82, 74]], yf),
            key([[78, 108, 52], [60, 92, 44], [128, 74, 40], [72, 66, 62]], yf),
            key([[56, 82, 44], [44, 70, 38], [90, 54, 36], [54, 50, 50]], yf),
            // Deciduous B: ochre in autumn.
            key([[110, 134, 70], [86, 108, 54], [168, 136, 58], [96, 88, 78]], yf),
            key([[88, 112, 58], [68, 90, 46], [138, 106, 48], [76, 70, 64]], yf),
            key([[64, 86, 48], [50, 68, 40], [98, 74, 40], [58, 54, 52]], yf),
            // Conifer: dark all year.
            key([[56, 88, 58], [52, 84, 56], [54, 82, 54], [56, 80, 62]], yf),
            key([[42, 70, 50], [40, 66, 48], [40, 64, 46], [42, 64, 52]], yf),
            key([[30, 52, 42], [28, 48, 40], [28, 46, 38], [30, 46, 42]], yf),
        ];

        // --- Building materials (not seasonal; snow is added per pixel) -------
        let mut mat = [[255u8, 0, 255]; MATERIALS];
        mat[M_EDGE as usize] = [46, 40, 36];
        // Thatch, wood shingle, town hall tile, barn planks: five shades each,
        // from the face turned full toward the light to the one turned away.
        let roofs: [Rgb; 4] = [[146, 122, 76], [104, 80, 58], [118, 60, 50], [108, 88, 62]];
        for (style, base) in roofs.iter().enumerate() {
            for (shade, f) in [1.24, 1.10, 0.96, 0.80, 0.64].iter().enumerate() {
                mat[M_ROOF as usize + style * ROOF_SHADES as usize + shade] = scale(*base, *f * (0.3 + 0.7 * soak));
            }
        }
        mat[M_RIDGE as usize] = [56, 46, 40];
        mat[M_CHIMNEY as usize] = [156, 150, 142];
        mat[M_STONE as usize] = [122, 118, 110];
        mat[M_HAY as usize] = [214, 178, 84];
        mat[M_BANNER as usize] = [150, 40, 38];
        mat[M_ASH as usize] = [44, 40, 40];
        mat[M_SITE as usize] = [104, 86, 62];
        mat[M_TRENCH as usize] = [92, 74, 54];
        mat[M_FRAME as usize] = [150, 120, 78];
        mat[M_LOGS as usize] = [136, 100, 62];
        mat[M_HIDE as usize] = [188, 166, 132];
        mat[M_ORE as usize] = [34, 32, 36];
        mat[M_SILO as usize] = [200, 180, 132];
        mat[M_SILO as usize + 1] = [150, 130, 94];
        mat[M_SPOIL as usize] = [158, 154, 146];
        mat[M_SPOIL as usize + 1] = [108, 104, 100];
        mat[M_LIME as usize] = [222, 218, 206];
        mat[M_SULPHUR as usize] = [226, 200, 70];
        mat[M_SULPHUR as usize + 1] = [170, 138, 48];
        mat[M_PIT as usize] = [24, 19, 14];
        mat[M_PIT as usize + 1] = [112, 80, 44];
        mat[M_PIT as usize + 2] = [66, 46, 26];
        mat[M_PIT as usize + 3] = [232, 206, 72];
        mat[M_PIT as usize + 4] = [182, 150, 50];
        mat[M_CRYSTAL as usize] = [132, 196, 244];
        mat[M_CRYSTAL as usize + 1] = [58, 102, 176];
        mat[M_CRYSTAL_PIT as usize] = [18, 20, 26];
        mat[M_CRYSTAL_PIT as usize + 1] = [118, 116, 120];
        mat[M_CRYSTAL_PIT as usize + 2] = [70, 70, 78];
        mat[M_CRYSTAL_PIT as usize + 3] = [150, 214, 252];
        mat[M_CRYSTAL_PIT as usize + 4] = [72, 128, 206];
        mat[M_RUST as usize] = [176, 104, 66];
        mat[M_RUST as usize + 1] = [124, 70, 50];
        mat[M_HIVE as usize] = [222, 190, 96];
        mat[M_HIVE as usize + 1] = [120, 92, 56];
        mat[M_WELL as usize] = [40, 62, 84];
        mat[M_VAT as usize] = [184, 110, 64];
        mat[M_PADDOCK as usize] = [112, 104, 64];
        mat[M_YARD as usize] = [112, 104, 64];
        mat[M_RAIL as usize] = [150, 120, 78];
        mat[M_BARREL as usize] = [92, 66, 44];
        mat[M_BARREL as usize + 1] = [146, 110, 70];
        mat[M_LINE as usize] = [150, 146, 136];
        mat[M_CLOTH as usize] = [226, 222, 210];
        mat[M_CLOTH as usize + 1] = [96, 122, 168];
        mat[M_CLOTH as usize + 2] = [172, 74, 62];
        mat[M_MORTAR as usize] = [88, 84, 78];
        mat[M_LANTERN as usize] = [255, 214, 120];
        mat[M_GARDEN as usize] = [88, 70, 50];
        mat[M_STAKE as usize] = [112, 80, 50];
        mat[M_MASONRY as usize] = [112, 110, 104];
        mat[M_MASONRY as usize + 1] = [150, 148, 140];
        mat[M_FLAGS as usize] = [132, 128, 118];
        mat[M_FLAGS as usize + 1] = [96, 94, 88];
        mat[M_WALK as usize] = [150, 112, 70];
        mat[M_GATE as usize] = [128, 102, 72];
        mat[M_STAKE_LIT as usize] = [146, 108, 66];
        mat[M_MOAT as usize] = [46, 70, 86];
        mat[M_SPIKE as usize] = [176, 138, 88];
        mat[M_CHURNED as usize] = [84, 66, 48];
        mat[M_LID as usize] = [58, 46, 40];
        mat[M_PLANK as usize] = [150, 116, 74];
        mat[M_PLANK as usize + 1] = [134, 100, 62];
        mat[M_PLANK as usize + 2] = [82, 60, 40];
        // A stone quarry's pit: its floor, its cut faces lit (fresh, pale)
        // and in shade, its ledges and the worked ground round its lip; cut
        // blocks, pale, with a shaded edge; the derrick's boom; dressed stone.
        mat[M_QUARRY as usize] = [128, 122, 112];
        mat[M_QUARRY as usize + 1] = [214, 206, 188];
        mat[M_QUARRY as usize + 2] = [84, 80, 74];
        mat[M_QUARRY as usize + 3] = [168, 162, 148];
        mat[M_QUARRY as usize + 4] = [146, 140, 128];
        mat[M_QUARRY as usize + 5] = [226, 218, 200];
        mat[M_QUARRY as usize + 6] = [148, 140, 124];
        mat[M_QUARRY as usize + 7] = [112, 80, 50];
        mat[M_CUT_STONE as usize] = [226, 218, 200];
        mat[M_CUT_STONE as usize + 1] = [148, 140, 124];
        mat[M_STEP as usize] = [158, 154, 144];
        mat[M_STEP as usize + 1] = [102, 100, 94];
        // A stone bridge's flagstones, and their joints.
        mat[M_DECK_STONE as usize] = [150, 146, 136];
        mat[M_DECK_STONE as usize + 1] = [132, 128, 118];
        mat[M_DECK_STONE as usize + 2] = [84, 80, 74];
        let day = daylight(clock);
        mat[M_DOOR as usize] = if day < 0.5 { [255, 196, 96] } else { [34, 26, 22] };
        mat[M_WINDOW as usize] = if day < 0.5 { [250, 186, 96] } else { [62, 74, 84] };
        // (Red paint by day; by night the rune glows: `render`.)
        mat[M_RUNE as usize] = if day < 0.5 { [255, 72, 52] } else { [178, 44, 38] };

        // --- Fields ---------------------------------------------------------
        // The colour tells how far along the crop is: soil, shoots, greens,
        // then the crop's own colour as it ripens.
        let soil: Rgb = [90, 68, 48];
        let shoots: Rgb = [104, 96, 58];
        let grown = |young: Rgb, full: Rgb, turning: Rgb, ripe: Rgb| -> [Rgb; 8] {
            [[0; 3], soil, shoots, young, mix(young, full, 0.5), full, turning, ripe]
        };
        let crop = [
            // Wheat: green to gold.
            grown([112, 126, 66], [84, 122, 52], [146, 144, 64], [196, 164, 80]),
            // Potatoes: low dark leaves, flowering pale when ready.
            grown([86, 112, 60], [58, 96, 52], [70, 104, 60], [96, 124, 84]),
            // Hemp: tall and blue-green.
            grown([84, 124, 84], [50, 104, 78], [44, 96, 74], [58, 112, 96]),
        ];
        let stubble_a = key([[98, 80, 56], [108, 100, 62], [152, 134, 86], [122, 110, 90]], yf);
        let stubble_b = key([[108, 90, 62], [96, 80, 56], [98, 82, 58], [100, 90, 76]], yf);
        let (stubble, stubble_thr) =
            if snow > 0.02 { ([stubble_a, [214, 220, 226]], (snow * 240.0) as u32) } else { ([stubble_a, stubble_b], 84) };

        // --- Light ----------------------------------------------------------
        let sun = key([[255, 255, 246], [255, 252, 238], [255, 242, 220], [232, 240, 255]], yf);
        let night: [f32; 3] = [0.24, 0.28, 0.43];
        // Warm tint while the sun is low.
        let low = day * (1.0 - day) * 4.0;
        // Rain dims the day; lightning lights up day and night alike.
        let grey = 1.0 - day * (0.24 * weather.rain + 0.05 * weather.cloud);
        let (flash, _) = clock.flash();
        let ambient = [
            (night[0] + (sun[0] as f32 / 255.0 - night[0]) * day + low * 0.16) * grey + flash * 0.45,
            (night[1] + (sun[1] as f32 / 255.0 - night[1]) * day + low * 0.03) * grey + flash * 0.5,
            (night[2] + (sun[2] as f32 / 255.0 - night[2]) * day - low * 0.06) * grey + flash * 0.65,
        ];

        let sc = |f: f32| (snow * f * 256.0) as u32;
        let lying = |ahead: f32, behind: f32| ((snow * ahead - behind).clamp(0.0, 1.0) * 0.97 * 256.0) as u32;
        let thaw = yf > 0.9;
        Pal {
            ground,
            scrub: mix(grass_dry, grass, 0.4),
            canopy,
            mat,
            ember: [[255, 150, 40], [255, 214, 96], [224, 92, 30]],
            snow: [[214, 220, 226], [194, 202, 214]],
            snow_trodden: mix([204, 210, 218], dirt, 0.4),
            snow_ground: lying(2.0, 0.0),
            ice: ice(yf),
            snow_road: lying(2.0, 1.0),
            snow_wall: if thaw { lying(4.0, 0.0) } else { lying(2.0, 1.0) },
            // A cold roof is all but buried; heat from within keeps it clear.
            snow_roof: sc(0.94),
            snow_canopy: [0, sc(0.45), sc(0.28), sc(0.12), sc(0.45), sc(0.28), sc(0.12), sc(0.62), sc(0.30), sc(0.08)],
            crop,
            soil,
            stubble,
            stubble_thr,
            garden: clock.garden(),
            withered: [124, 92, 52],
            daylight: day,
            ambient,
            // Shadows are deepest under a high sun and gone by night - and
            // under rain clouds.
            shadow: 256 - (76.0 * day * (1.0 - 0.8 * weather.rain)) as u32,
            rain: weather.rain,
            wet: weather.wet,
            // Muddy water, with a little of the sky in it.
            puddle: scale(mix(water, [118, 124, 126], 0.35), soak),
            laundry: day > 0.5 && weather.rain == 0.0 && snow < 0.05,
            cloud: weather.cloud * (1.0 - weather.rain),
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    /// The painted grass keeps its colours in summer and spring, and in
    /// winter much less of them, as the frame's grass is near grey then.
    #[test]
    fn the_grass_keeps_its_colour_but_in_winter() {
        assert_eq!(keeps(GRASS, 1, 0.375), 1.0, "summer: all of it");
        assert_eq!(keeps(GRASS, 1, 0.125), 1.0, "spring: all of it");
        assert!(keeps(GRASS, 1, 0.875) < 0.4, "winter: {}", keeps(GRASS, 1, 0.875));
    }

    /// No ice on the lakes in autumn, when no snow lies (the owner,
    /// 2026-12-16): it comes and goes with the snow, all of it in midwinter.
    #[test]
    fn the_lakes_freeze_only_with_the_snow() {
        for k in 0..=1000 {
            let yf = k as f32 / 1000.0;
            assert_eq!(ice(yf), crate::time::snow_at(yf), "at {yf}");
            if yf < 0.75 {
                assert_eq!(ice(yf), 0.0, "no ice before winter: {yf}");
            }
        }
        assert_eq!(ice(0.875), 1.0, "midwinter: frozen");
    }
}
