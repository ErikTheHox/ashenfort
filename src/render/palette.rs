//! Colours. Everything seasonal is a blend between four mid-season key colours,
//! rebuilt once per frame; world pixels are never rewritten when the season turns.

use crate::config::*;
use crate::rng::smoothstep;
use crate::time::Clock;
use crate::world::*;

pub type Rgb = [u8; 3];

pub struct Pal {
    /// Ground colour by ground type and wear level (wear / 16).
    pub ground: [[Rgb; 16]; GROUND_KINDS],
    pub canopy: [Rgb; CANOPY_KINDS],
    pub mat: [Rgb; MATERIALS],
    pub ember: [Rgb; 3],
    pub snow: [Rgb; 2],
    /// Snow that has been walked on.
    pub snow_trodden: Rgb,
    /// Hash thresholds (0..=256): a pixel shows snow when its hash byte is below.
    pub snow_ground: u32,
    pub snow_roof: u32,
    pub snow_canopy: [u32; CANOPY_KINDS],
    /// Field colours: a pixel uses [1] when its hash byte is below the threshold.
    pub wheat: [Rgb; 2],
    pub wheat_thr: u32,
    pub stubble: [Rgb; 2],
    pub stubble_thr: u32,
    /// 1 = full daylight, 0 = deep night.
    pub daylight: f32,
    /// Light multiplier applied to everything that is not lit by a fire.
    pub ambient: [f32; 3],
}

pub fn mix(a: Rgb, b: Rgb, t: f32) -> Rgb {
    let t = t.clamp(0.0, 1.0);
    [
        (a[0] as f32 + (b[0] as f32 - a[0] as f32) * t) as u8,
        (a[1] as f32 + (b[1] as f32 - a[1] as f32) * t) as u8,
        (a[2] as f32 + (b[2] as f32 - a[2] as f32) * t) as u8,
    ]
}

/// Position between mid-season keys: (from, to, blend).
fn season_pos(yf: f32) -> (usize, usize, f32) {
    let s = (yf * 4.0 - 0.5).rem_euclid(4.0);
    let i = (s as usize) % 4;
    (i, (i + 1) % 4, smoothstep(0.15, 0.85, s - s.floor()))
}

fn key(keys: [Rgb; 4], yf: f32) -> Rgb {
    let (a, b, t) = season_pos(yf);
    mix(keys[a], keys[b], t)
}

fn keyf(keys: [f32; 4], yf: f32) -> f32 {
    let (a, b, t) = season_pos(yf);
    keys[a] + (keys[b] - keys[a]) * t
}

/// How much snow lies: builds up at the start of winter, gone by spring.
fn snow_amount(yf: f32) -> f32 {
    if yf > 0.5 { smoothstep(0.755, 0.83, yf) * (1.0 - smoothstep(0.93, 0.995, yf)) } else { 0.0 }
}

/// 1 in full daylight, 0 at night. Winter days are short, summer days long.
pub fn daylight(clock: &Clock) -> f32 {
    let yf = clock.year_frac();
    let rise = keyf([0.25, 0.215, 0.25, 0.295], yf);
    let set = keyf([0.75, 0.80, 0.745, 0.695], yf);
    let t = clock.day_frac();
    smoothstep(rise - 0.035, rise + 0.035, t) * (1.0 - smoothstep(set - 0.035, set + 0.035, t))
}

impl Pal {
    pub fn new(clock: &Clock) -> Pal {
        let yf = clock.year_frac();
        let snow = snow_amount(yf);

        // --- Ground ---------------------------------------------------------
        let grass = key([[78, 98, 56], [82, 92, 52], [96, 88, 54], [90, 92, 82]], yf);
        let grass_dry = key([[90, 100, 58], [100, 96, 56], [108, 92, 56], [98, 96, 84]], yf);
        let dirt = key([[96, 76, 54], [118, 98, 68], [100, 80, 56], [104, 96, 86]], yf);
        let packed = key([[114, 94, 68], [138, 118, 86], [118, 98, 70], [124, 116, 106]], yf);
        let bare = mix(dirt, grass, 0.25);
        let rock = key([[108, 106, 100], [114, 110, 102], [106, 102, 98], [112, 114, 118]], yf);
        let sand = key([[146, 132, 100], [156, 142, 106], [146, 130, 98], [150, 146, 136]], yf);
        let water = key([[58, 82, 98], [56, 86, 100], [54, 74, 88], [142, 158, 168]], yf);
        let deep = key([[44, 66, 84], [42, 70, 86], [40, 58, 74], [116, 136, 152]], yf);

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
            ground[G_SAND as usize][lvl] = mix(sand, mix(sand, dirt, 0.5), w / 160.0);
            ground[G_WATER as usize][lvl] = water;
            ground[G_DEEP as usize][lvl] = deep;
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
        let roofs: [[Rgb; 3]; 4] = [
            [[170, 144, 90], [146, 120, 74], [110, 90, 58]], // thatch
            [[126, 98, 72], [100, 76, 56], [72, 54, 42]],    // wood shingle
            [[142, 74, 60], [112, 56, 48], [80, 42, 40]],    // town hall tile
            [[130, 106, 74], [104, 84, 58], [76, 60, 44]],   // barn planks
        ];
        for (style, shades) in roofs.iter().enumerate() {
            for (shade, c) in shades.iter().enumerate() {
                mat[M_ROOF as usize + style * 3 + shade] = *c;
            }
        }
        mat[M_RIDGE as usize] = [56, 46, 40];
        mat[M_CHIMNEY as usize] = [72, 68, 66];
        mat[M_STONE as usize] = [122, 118, 110];
        mat[M_HAY as usize] = [192, 162, 82];
        mat[M_BANNER as usize] = [150, 40, 38];
        mat[M_ASH as usize] = [44, 40, 40];
        mat[M_SITE as usize] = [104, 86, 62];
        mat[M_FRAME as usize] = [150, 120, 78];
        let day = daylight(clock);
        mat[M_DOOR as usize] = if day < 0.5 { [255, 196, 96] } else { [34, 26, 22] };

        // --- Fields ---------------------------------------------------------
        let soil: Rgb = [88, 68, 50];
        let (wheat, wheat_thr) = if yf < 0.25 {
            // Spring: shoots come up through the soil.
            ([soil, [104, 130, 64]], (30.0 + yf / 0.25 * 200.0) as u32)
        } else if yf < 0.5 {
            // Summer: green turns to gold.
            ([[100, 128, 60], [184, 156, 78]], (smoothstep(0.30, 0.48, yf) * 256.0) as u32)
        } else if yf < 0.75 {
            ([[188, 158, 78], [164, 134, 64]], 110)
        } else {
            // Left standing into winter: dead, then snowed under.
            ([[124, 110, 84], [214, 220, 226]], (snow * 225.0) as u32)
        };
        let stubble_a = key([[86, 66, 48], [108, 100, 62], [152, 134, 86], [122, 110, 90]], yf);
        let stubble_b = key([[98, 78, 56], [96, 80, 56], [98, 82, 58], [100, 90, 76]], yf);
        let (stubble, stubble_thr) =
            if snow > 0.02 { ([stubble_a, [214, 220, 226]], (snow * 240.0) as u32) } else { ([stubble_a, stubble_b], 84) };

        // --- Light ----------------------------------------------------------
        let sun = key([[255, 255, 246], [255, 252, 238], [255, 242, 220], [232, 240, 255]], yf);
        let night: [f32; 3] = [0.24, 0.28, 0.43];
        // Warm tint while the sun is low.
        let low = day * (1.0 - day) * 4.0;
        let ambient = [
            night[0] + (sun[0] as f32 / 255.0 - night[0]) * day + low * 0.16,
            night[1] + (sun[1] as f32 / 255.0 - night[1]) * day + low * 0.03,
            night[2] + (sun[2] as f32 / 255.0 - night[2]) * day - low * 0.06,
        ];

        let sc = |f: f32| (snow * f * 256.0) as u32;
        Pal {
            ground,
            canopy,
            mat,
            ember: [[255, 150, 40], [255, 214, 96], [224, 92, 30]],
            snow: [[214, 220, 226], [194, 202, 214]],
            snow_trodden: mix([204, 210, 218], dirt, 0.4),
            snow_ground: sc(0.97),
            snow_roof: sc(0.58),
            snow_canopy: [0, sc(0.45), sc(0.28), sc(0.12), sc(0.45), sc(0.28), sc(0.12), sc(0.62), sc(0.30), sc(0.08)],
            wheat,
            wheat_thr,
            stubble,
            stubble_thr,
            daylight: day,
            ambient,
        }
    }
}
