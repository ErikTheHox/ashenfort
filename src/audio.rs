//! The window's sound: the effects of what the sim notes
//! (`Game::sounds`), heard where the camera is - those on screen only, quieter
//! the further out it is zoomed and toward the edges, panned to their side,
//! each a little varied. A sound with several takes (`axe_1`,
//! `axe_2` ...) plays one of them in turn; a noise with none (the spade's,
//! since 2026-11-25) is not heard. With no sound device the game runs
//! silent.
//!
//! What is heard is decided here, the same in every build; what plays it is
//! the `device` (since 2026-11-29): `kira` over the system's sound in the
//! Windows and Linux builds (`audio_kira.rs`), the page's own Web Audio in
//! a browser (`audio_web.rs`).

use ashenfort::render::figure::Act;
use ashenfort::render::Camera;
use ashenfort::sim::building::Kind;
use ashenfort::sim::dead::War;
use ashenfort::sim::Game;
use ashenfort::world::{is_water, CATTLE, SHEEP};
use ashenfort::settings::Settings;
use ashenfort::sim::noise::{Heard, Noise};
use ashenfort::ui::sounds::{Played, Voice};

#[cfg_attr(not(target_arch = "wasm32"), path = "audio_kira.rs")]
#[cfg_attr(target_arch = "wasm32", path = "audio_web.rs")]
mod device;
use device::Device;

// (SFX and MUSIC: every sound file's name - and, but in a browser, where
// the page fetches them, its bytes: `build.rs`.)
include!(concat!(env!("OUT_DIR"), "/sounds.rs"));

/// The file name (before any `_1`, `_2`) each noise is played from.
fn file_of(noise: Noise) -> &'static str {
    match noise {
        Noise::Horn => "horn",
        Noise::Blade => "blade",
        Noise::Club => "club",
        Noise::Bow => "bow",
        Noise::ArrowHit => "arrow_hit",
        Noise::Ballista => "ballista",
        Noise::BoltHit => "bolt_hit",
        Noise::Cannon => "cannon",
        Noise::Blast => "blast",
        Noise::Sword => "sword",
        Noise::Bones => "bones",
        Noise::GiantFalls => "giant_falls",
        Noise::Falls => "falls",
        Noise::WallFalls => "wall_falls",
        Noise::Smash => "smash",
        Noise::Alight => "alight",
        Noise::Finished => "finished",
        Noise::Thunder => "thunder",
        Noise::Strike => "strike",
        Noise::MineBlast => "mine_blast",
        Noise::Zap => "zap",
        Noise::Mortar => "mortar",
        // (A blade's, quietly: the owner, 2026-12-04.)
        Noise::Order => "sword",
    }
}

/// Of one noise, at most this many at once in a frame (a volley is heard as a volley, not as forty).
const SAME_AT_ONCE: usize = 3;
/// And at most this many sounds started in a frame.
const AT_ONCE: usize = 8;
/// A storm's distant thunder under the other sounds; a strike near the village at full.
const THUNDER_DB: f32 = -8.0;
/// An order's blade well under a fight's.
const ORDER_DB: f32 = -14.0;

/// How a sound noted at (x, y) is heard with the camera where it is: its
/// loudness in decibels and its panning (-1 left to 1 right), or None off
/// screen. `fw`, `fh`: the world frame's size; `view`: how far out the view
/// is (in the window world pixels to a screen pixel: 1 at 1x - and nearer,
/// as `max(1.0)` takes it - 2 at 0.5x).
pub fn heard_as(h: &Heard, cam: &Camera, fw: usize, fh: usize, view: f32) -> Option<(f32, f32)> {
    if h.everywhere {
        return Some((0.0, 0.0));
    }
    let (fx, fy) = cam.to_frame(fw, fh, h.x, h.y);
    let (hw, hh) = (fw as f32 / 2.0, fh as f32 / 2.0);
    // How far toward the edge of the screen, 0 in the middle, 1 at the edge.
    let (ex, ey) = ((fx as f32 - hw) / hw, (fy as f32 - hh) / hh);
    if ex.abs() > 1.1 || ey.abs() > 1.1 {
        return None;
    }
    // Zoomed out, the world is far away: 4 dB down each step out.
    let far = -4.0 * view.max(1.0).log2();
    let edge = -6.0 * ex.abs().max(ey.abs()).min(1.0);
    Some((far + edge, (ex * 0.8).clamp(-1.0, 1.0)))
}

/// The tunes for the war as the music has it (`Audio::war`) and how long
/// it has been easier than that (`cooling`): the battle's while the battle
/// lasts, and none from the moment it is over (cooling) - its tune fading
/// out - till the music comes down a step; the threat's while the dead are
/// on the map; else the town's (`calm`).
fn war_tunes(war: War, cooling: f32, calm: &'static str) -> Option<&'static str> {
    match war {
        War::Battle if cooling > 0.0 => None,
        War::Battle => Some("battle"),
        War::Threat => Some("threat"),
        War::Calm => Some(calm),
    }
}

/// The ambience beds, looped all the time and faded to what is on screen.
/// (No bed of the town's own voices and steps: they sounded poor. The town
/// is heard in a murmur only where a crowd is seen - a few voices, or many
/// - and in single sounds of what is seen doing something.) Building sites
/// are a worksite bed (mallets, a saw, timber set down), as loud as builders
/// are seen at work: single hammer strokes sounded poor (the owner, 2026-11-23).
/// A burning building roars and crackles while it is on screen (the same day).
/// An inn is heard from outside of an evening, muffled, as loud as people
/// are seen round it; winter's wind blows while snow lies (the owner,
/// 2026-11-24).
const BEDS: [&str; 11] = ["amb_forest_day", "amb_forest_night", "amb_river", "amb_rain", "amb_crowd_small", "amb_crowd", "amb_worksite", "amb_fire", "amb_tavern", "amb_wind_winter", "amb_campfire"];
/// Each bed's loudness at its fullest, in dB, by its place in BEDS: the
/// forest's birds at half, the night's crickets and owls at half again; the
/// river and the rain as they are; the town's murmur well under them (the
/// owner, 2026-11-20: lower than the town's old beds, the music kept); the
/// worksite under them too; a fire a little under the river; an inn as the
/// worksite; the wind under the river; a fire pit's crackle as the worksite.
const BED_DB: [f32; 11] = [-6.0, -12.0, 0.0, 0.0, -14.0, -16.0, -12.0, -4.0, -12.0, -8.0, -12.0];
/// Builders seen at work on sites for the worksite bed at full (fewer: the
/// square root of their share, so one alone is still heard).
const WORKSITE_FULL: f32 = 4.0;
/// Buildings seen burning for the fire's bed at full (as the worksite's).
const FIRE_FULL: f32 = 3.0;
/// Fire pits seen alight for their crackle at full (2026-11-24, the title
/// scene's fire; in a town too).
const CAMPFIRE_FULL: f32 = 2.0;
/// Seconds between a cart heard rolling, or a door shut, at least (to twice
/// that, at random) - doubled at night - and how loud each is against a
/// stroke of work, in dB.
const CART_GAP: f32 = 10.0;
const DOOR_GAP: f32 = 10.0;
const CART_DB: f32 = -12.0;
const DOOR_DB: f32 = -14.0;
/// A company on the march: MARCH_FEW soldiers seen walking for its tramp to
/// be heard, every MARCH_GAP seconds while they go (a take's length), and
/// how loud against a stroke of work, in dB.
const MARCH_FEW: usize = 3;
const MARCH_GAP: f32 = 4.0;
const MARCH_DB: f32 = -10.0;
/// A crowd: villagers in sight within CROWD_REACH of a market, tavern or
/// town hall; CROWD_FEW of them a full murmur of a few voices, CROWD_MANY
/// more the many-voiced one at full.
const CROWD_REACH: f32 = 70.0;
const CROWD_FEW: f32 = 4.0;
const CROWD_MANY: f32 = 24.0;
/// Seconds of quiet after a tune before the next, and of a fade from one
/// tune to another when the hour turns.
const MUSIC_QUIET: f32 = 8.0;
/// The music is mastered quieter than the effects: lifted by this much to sit with them.
const MUSIC_GAIN_DB: f32 = 4.0;

/// A volume slider's level (1 to 10) in decibels, linear in the sound's
/// level: 10 full, 5 half as loud (-6 dB), 1 a tenth (-20 dB). (The owner,
/// 2026-11-26: linear, not logarithmic; until then -3 dB a step.)
pub fn slider_db(v: u8) -> f32 {
    20.0 * (v.clamp(1, 10) as f32 / 10.0).log10()
}
const MUSIC_FADE: f32 = 6.0;
/// Seconds the war has to have eased (the dead gone, or no blow for
/// BATTLE_LULL) before the music follows it down.
const WAR_COOL: f32 = 20.0;
/// Seconds the battle's tune takes to fade out once the battle is over -
/// begun at once, not after WAR_COOL (the owner, 2026-11-25: "fade out
/// the battle music once the battle ends"; 2026-12-05: over 5 s, once no
/// blow has been struck for BATTLE_LULL); quiet after it till the town's
/// tunes come back.
const BATTLE_FADE: f32 = 5.0;
/// A stroke of work is heard at most every WORK_GAP seconds (to twice that,
/// at random), one at a time, the nearest the middle of the screen.
/// Builders on sites play no strokes: they are the worksite bed.
const WORK_GAP: f32 = 0.5;
/// The saw: a workshop's hammering and sawing (a carpenter's, a cooper's) -
/// the saw, not a hammer (the owner, 2026-11-23) - heard at most every
/// SAW_GAP seconds, silent between, and SAW_DB quieter (the owner,
/// 2026-11-20: less often, softer).
const SAW_GAP: f32 = 6.0;
const SAW_DB: f32 = -2.5;
/// Seconds between animals heard, at least (to twice that, at random), and
/// how much quieter they are at night, in dB.
const ANIMAL_GAP: f32 = 12.0;
/// Seconds between buildings heard at work, at least (to twice that).
const BUILDING_GAP: f32 = 7.0;
const NIGHT_ANIMAL_DB: f32 = -10.0;

pub struct Audio {
    /// What plays it: the system's sound, or the page's.
    device: Device,
    /// The level (0 to 1) each bed was last faded to.
    beds: [f32; BEDS.len()],
    /// Seconds to the next animal heard, and to the next stroke of work.
    animal_in: f32,
    /// Seconds to the next building heard at work.
    building_in: f32,
    work_in: f32,
    /// Seconds before the saw may be heard again (SAW_GAP).
    saw_in: f32,
    /// Seconds to the next cart heard and the next door; who was indoors at
    /// the last look (a door is heard as one goes in).
    cart_in: f32,
    door_in: f32,
    march_in: f32,
    indoors: std::collections::HashSet<u32>,
    /// Tunes started, to take each set's (the day's, the night's) in turn.
    played: usize,
    /// The music: the tune playing (its place in MUSIC) and seconds of
    /// quiet left before the next.
    tune: Option<usize>,
    quiet: f32,
    /// The war as the music has it, seconds to the next look at it, and how
    /// long it has been easier than that (`WAR_COOL`).
    war: War,
    war_in: f32,
    cooling: f32,
    /// Which take of each comes next, and a little randomness.
    turn: u32,
    seed: u32,
    /// The sounds started since the sound list last took them (`ui::sounds`).
    pub notes: Vec<Played>,
    /// The file the sound list is playing, to stop it for the next.
    audition: Option<&'static str>,
}

impl Audio {
    /// The sound device and the effects, at the settings' volume; silent if there is no device.
    pub fn new(settings: &Settings) -> Audio {
        let mut device = Device::new();
        // The beds start at once, silent, looped, each at its own point so they never line up.
        for (k, name) in BEDS.iter().enumerate() {
            // (Every bed has its sound: `the_town_has_its_sounds`.)
            device.bed(SFX.iter().position(|(n, _)| n == name).unwrap_or(usize::MAX), k as f64 / BEDS.len() as f64);
        }
        let mut audio = Audio { device, beds: [0.0; BEDS.len()], animal_in: 4.0, building_in: 2.0, work_in: 0.0, saw_in: 0.0, cart_in: 3.0, door_in: 5.0, march_in: 0.0, indoors: std::collections::HashSet::new(), played: 0, tune: None, quiet: 3.0, war: War::Calm, war_in: 0.0, cooling: 0.0, turn: 0, seed: 0x9E37_79B9, notes: Vec::new(), audition: None };
        audio.set_volumes(settings);
        audio
    }

    /// The tracks' volumes from the settings (0 to 10; 0 is silence).
    pub fn set_volumes(&mut self, settings: &Settings) {
        // (Each track's slider and the master's, linear in the sound's
        // level, multiplied: `slider_db`. None: silence.)
        let db = |v: u8| (v != 0 && settings.master != 0).then(|| slider_db(v) + slider_db(settings.master));
        self.device.volumes(db(settings.effects), db(settings.ambience), db(settings.music).map(|db| db + MUSIC_GAIN_DB));
    }

    /// The music for the hour: the day's tunes by day (`town_day`,
    /// `town_day_2` ...), taken in turn, the night's by night, each played
    /// through, then MUSIC_QUIET seconds of quiet, then the next; when the
    /// hour turns, the tune playing fades out over MUSIC_FADE and the other
    /// set's comes in. None wanted: whatever plays fades out. The battle's
    /// tunes come in at once (a quick fade) and follow each other with no
    /// quiet; the threat's leave 3 s between.
    fn music(&mut self, want: Option<&str>, dt: f32, out: f32) {
        let battle = want == Some("battle");
        let gap = match want {
            Some("battle") => 0.0,
            Some("threat") => 3.0,
            _ => MUSIC_QUIET,
        };
        let set: Vec<usize> = want.map_or(Vec::new(), |w| (0..MUSIC.len()).filter(|&k| MUSIC[k].0 == w || MUSIC[k].0.strip_prefix(w).is_some_and(|r| r.starts_with('_'))).collect());
        if let Some(k) = self.tune {
            if self.device.tune_over() {
                self.tune = None;
                self.quiet = gap;
            } else if !set.contains(&k) {
                self.device.tune_stop(if battle { 1.5 } else { out });
                self.tune = None;
                self.quiet = if battle { 0.0 } else { out * 0.6 };
            }
        }
        if self.tune.is_some() {
            return;
        }
        self.quiet -= dt;
        // (The battle back while its tune fades out: it comes in at once.
        // And nothing while nothing can be heard - no device; a page not
        // clicked yet: the tune is begun when it can be.)
        let (false, true, true) = (set.is_empty(), self.quiet <= 0.0 || battle, self.device.ready()) else { return };
        let k = set[self.played % set.len()];
        self.played = self.played.wrapping_add(1);
        if self.device.tune(k, if battle { 0.5 } else { 4.0 }) {
            self.tune = Some(k);
        }
    }

    /// Out of a game: the beds fade out.
    pub fn hush(&mut self) {
        self.hush_but(None, 0.0);
    }

    fn hush_but(&mut self, tune: Option<&str>, dt: f32) {
        self.fade(&[0.0; BEDS.len()]);
        self.music(tune, dt, MUSIC_FADE);
        (self.war, self.cooling, self.war_in) = (War::Calm, 0.0, 0.0);
        self.indoors.clear();
    }

    /// Fades each bed toward its level (0 to 1) over a second, if it has moved.
    fn fade(&mut self, levels: &[f32; BEDS.len()]) {
        for (bed, (&to, &bed_db)) in levels.iter().zip(&BED_DB).enumerate() {
            let was = self.beds[bed];
            if (to - was).abs() > 0.03 || (to == 0.0 && was != 0.0) {
                self.device.bed_volume(bed, (to > 0.01).then(|| -36.0 * (1.0 - to.min(1.0)) + bed_db), 1.0);
                self.beds[bed] = to;
            }
        }
    }

    /// The town's life as heard from the camera, each frame of a game: the
    /// beds faded to what is on screen and the hour, the strokes of work
    /// drawn (`Renderer::beats`), and now and then a farm's cattle or sheep.
    /// `tune`: the music to play whatever goes on (the title scene's tavern);
    /// else the town's own, as below.
    #[allow(clippy::too_many_arguments)]
    pub fn life(&mut self, game: &Game, beats: &[(Act, Option<Kind>, f32, f32)], cam: &Camera, fw: usize, fh: usize, view: f32, dt: f32, tune: Option<&'static str>) {
        let (_, forest, water) = view_of(game, cam, fw, fh);
        let (rise, set) = game.clock.sun();
        let t = game.clock.day_frac();
        // Day 1, night 0, with half an hour's dusk and dawn between.
        let edge = 0.02;
        let day = ((t - rise + edge) / (2.0 * edge)).clamp(0.0, 1.0).min(((set + edge - t) / (2.0 * edge)).clamp(0.0, 1.0));
        // Zoomed out, the world is far off: quieter, but never gone.
        let far = 1.0 / view.max(1.0).sqrt();
        // The birds as the forest: as much of them as there is of it on screen.
        let wild = forest * far;
        // Rain over everything, music and all, as hard as it falls - and
        // muffling the town under it.
        let rain = game.clock.weather().rain.clamp(0.0, 1.0);
        let hush = (1.0 - 0.6 * rain) * if game.clock.season() == ashenfort::time::WINTER { 0.6 } else { 1.0 };
        // The town's murmur: as many voices as villagers are seen by the
        // market, a tavern or the hall - a few, or, with many, the crowd
        // besides; zoomed out only faintly; at night half (the tavern's).
        let crowd = crowd_on_screen(game, cam, fw, fh) as f32;
        let near = (1.0 / view.max(1.0)).max(0.2) * hush * (0.5 + 0.5 * day);
        let few = (crowd / CROWD_FEW).min(1.0) * near;
        let many = ((crowd - CROWD_FEW) / (CROWD_MANY - CROWD_FEW)).clamp(0.0, 1.0) * near;
        let close = (1.0 / view.max(1.0)).max(0.2);
        let building = (builders_on_screen(game, cam, fw, fh) as f32 / WORKSITE_FULL).sqrt().min(1.0) * close * hush;
        let fire = (burning_on_screen(game, cam, fw, fh) as f32 / FIRE_FULL).sqrt().min(1.0) * close;
        let campfire = (campfires_on_screen(game, cam, fw, fh) as f32 / CAMPFIRE_FULL).sqrt().min(1.0) * close;
        // An inn of an evening (from work's end till sunrise), as loud as
        // people are seen round it; the wind as much as snow lies.
        let late = t >= game.clock.schedule().1 || t < rise;
        let inn = inn_crowd_on_screen(game, cam, fw, fh) as f32;
        let tavern = if late { (inn / CROWD_FEW).min(1.0) * close * hush } else { 0.0 };
        let wind = game.clock.snow() * far;
        self.fade(&[wild * day, wild * (1.0 - day), water * far, rain, few, many, building, fire, tavern, wind, campfire]);
        // The war before the hour: the threat's tunes from the horn while
        // the dead march in and muster, the battle's while blows are struck
        // (`Game::battle`); the town's again once it has eased for WAR_COOL
        // seconds.
        self.war_in -= dt;
        if self.war_in <= 0.0 {
            self.war_in = 1.0;
            let now = game.battle();
            if now >= self.war {
                (self.war, self.cooling) = (now, 0.0);
            } else {
                self.cooling += 1.0;
                if self.cooling >= WAR_COOL {
                    (self.war, self.cooling) = (now, 0.0);
                }
            }
        }
        let calm = match () {
            // (An inn's tune of an evening, near a busy one; winter's by day while snow lies.)
            _ if late && view <= 2.0 && inn >= CROWD_FEW => "tavern",
            _ if day >= 0.5 && game.clock.snow() >= 0.5 => "winter_day",
            _ if day >= 0.5 => "town_day",
            _ => "town_night",
        };
        // (The battle over and the music not yet down a step: none - the
        // battle's tune fades out over BATTLE_FADE and none follows it.)
        match tune {
            Some(t) => self.music(Some(t), dt, MUSIC_FADE),
            None => self.music(war_tunes(self.war, self.cooling, calm), dt, BATTLE_FADE),
        }
        // The strokes of work: one now and then, the nearest the middle of the screen.
        self.work_in -= dt;
        self.saw_in -= dt;
        if self.work_in <= 0.0 {
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            let saw_free = self.saw_in <= 0.0;
            let sound = |&(act, trade, x, y): &(Act, Option<Kind>, f32, f32)| {
                let name = match act {
                    Act::Chop => "axe",
                    Act::Hammer if matches!(trade, Some(Kind::Smithy | Kind::Weaponsmith | Kind::Arrowsmith | Kind::Smelter)) => "anvil",
                    Act::Hammer | Act::Saw if saw_free => "saw",
                    Act::Mow => "scythe",
                    Act::Dig => "spade",
                    Act::Pitch => "fork",
                    _ => return None,
                };
                Some((name, x, y, (x - cam.x).hypot(y - cam.y)))
            };
            if let Some((name, x, y, _)) = beats.iter().filter_map(sound).min_by(|a, b| a.3.total_cmp(&b.3))
                && let Some((db, pan)) = heard_as(&Heard { noise: Noise::Finished, x, y, everywhere: false }, cam, fw, fh, view)
                && self.play_on(true, name, db - 8.0 + if name == "saw" { SAW_DB } else { 0.0 }, pan)
            {
                self.work_in = WORK_GAP * (1.0 + (self.seed >> 24) as f32 / 255.0);
                if name == "saw" {
                    self.saw_in = SAW_GAP;
                }
            }
        }
        // A cart rolling along, now and then - the moving one nearest the
        // middle of the screen, zoomed in a little - and a door shut as
        // someone goes in. Each kind with a gap of its own, longer at night,
        // quieter in the rain.
        let sparse = 1.0 + (1.0 - day);
        let muffle = 20.0 * hush.max(0.05).log10();
        self.cart_in -= dt;
        if self.cart_in <= 0.0 && view <= 2.0 {
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.cart_in = CART_GAP * sparse * (1.0 + (self.seed >> 24) as f32 / 255.0);
            let near = |x: f32, y: f32| (x - cam.x).hypot(y - cam.y);
            let moving = game.npcs.iter().filter(|n| n.cart > 0 && n.visible() && n.next < n.path.len()).min_by(|a, b| near(a.x, a.y).total_cmp(&near(b.x, b.y)));
            if let Some(n) = moving
                && let Some((db, pan)) = heard_as(&Heard { noise: Noise::Finished, x: n.x, y: n.y, everywhere: false }, cam, fw, fh, view)
            {
                self.play_on(true, if n.cart >= 2 { "horse_cart" } else { "cart" }, db + CART_DB + muffle, pan);
            }
        }
        self.door_in -= dt;
        if self.door_in <= 0.0 {
            let inside: std::collections::HashSet<u32> = game.npcs.iter().filter(|n| n.state == ashenfort::sim::npc::State::Home).map(|n| n.id).collect();
            // (The first look, or after a load, only learns who is in.)
            if view <= 2.0 && !self.indoors.is_empty() {
                let near = |x: f32, y: f32| (x - cam.x).hypot(y - cam.y);
                let gone_in = game.npcs.iter().filter(|n| inside.contains(&n.id) && !self.indoors.contains(&n.id)).min_by(|a, b| near(a.x, a.y).total_cmp(&near(b.x, b.y)));
                if let Some(n) = gone_in
                    && let Some((db, pan)) = heard_as(&Heard { noise: Noise::Finished, x: n.x, y: n.y, everywhere: false }, cam, fw, fh, view)
                    && self.play_on(true, "door", db + DOOR_DB + muffle, pan)
                {
                    self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
                    self.door_in = DOOR_GAP * sparse * (1.0 + (self.seed >> 24) as f32 / 255.0);
                }
            }
            self.indoors = inside;
            self.door_in = self.door_in.max(0.5);
        }
        // A company on the march: its tramp while soldiers are seen walking,
        // from the one nearest the middle of the screen.
        self.march_in -= dt;
        if self.march_in <= 0.0 && view <= 2.0 {
            let near = |x: f32, y: f32| (x - cam.x).hypot(y - cam.y);
            let walking: Vec<(f32, f32)> = game.soldiers.iter().filter(|m| m.visible() && m.next < m.path.len()).map(|m| (m.x, m.y)).filter(|&(x, y)| heard_as(&Heard { noise: Noise::Finished, x, y, everywhere: false }, cam, fw, fh, view).is_some()).collect();
            if walking.len() >= MARCH_FEW
                && let Some(&(x, y)) = walking.iter().min_by(|a, b| near(a.0, a.1).total_cmp(&near(b.0, b.1)))
                && let Some((db, pan)) = heard_as(&Heard { noise: Noise::Finished, x, y, everywhere: false }, cam, fw, fh, view)
                && self.play_on(true, "march", db + MARCH_DB + muffle, pan)
            {
                self.march_in = MARCH_GAP;
            }
        }
        // Now and then an animal - only where there is one to see: cattle or
        // sheep by a farm that keeps them, a sheep or pig farm's flock, a
        // horse farm's or war stable's horses, zoomed in a little - one of
        // those on screen, in turn; at night, NIGHT_ANIMAL_DB quieter.
        self.animal_in -= dt;
        if self.animal_in <= 0.0 {
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.animal_in = ANIMAL_GAP * (1.0 + (self.seed >> 24) as f32 / 255.0);
            let on_screen = |x: f32, y: f32| heard_as(&Heard { noise: Noise::Finished, x, y, everywhere: false }, cam, fw, fh, view);
            let kept: Vec<(&str, f32, f32)> = if view <= 2.0 { game.buildings.iter().flatten().filter_map(|b| animal_at(b).map(|a| (a, b.pose.x, b.pose.y))).filter(|&(_, x, y)| on_screen(x, y).is_some()).collect() } else { Vec::new() };
            let pick = (!kept.is_empty()).then(|| kept[(self.seed >> 16) as usize % kept.len()]);
            if let Some((name, x, y)) = pick
                && let Some((db, pan)) = on_screen(x, y)
            {
                self.play_on(true, name, db - 8.0 + NIGHT_ANIMAL_DB * (1.0 - day), pan);
            }
        }
        // Now and then a building at work, zoomed in a little - the one
        // nearest the middle of the screen: a mill's sails turning, a mine
        // being worked (a pick, or its cart).
        self.building_in -= dt;
        if self.building_in <= 0.0 && view <= 2.0 {
            self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
            self.building_in = BUILDING_GAP * (1.0 + (self.seed >> 24) as f32 / 255.0);
            let sound = |b: &ashenfort::sim::building::Building| -> Option<&'static str> {
                match b.kind() {
                    _ if !b.built => None,
                    Kind::Mill if b.workers > 0 => Some("mill"),
                    k if k.vein().is_some() && b.workers > 0 => Some("mine"),
                    _ => None,
                }
            };
            let near = |x: f32, y: f32| (x - cam.x).hypot(y - cam.y);
            let pick = game.buildings.iter().flatten().filter_map(|b| sound(b).map(|s| (s, b.pose.x, b.pose.y))).filter(|&(_, x, y)| heard_as(&Heard { noise: Noise::Finished, x, y, everywhere: false }, cam, fw, fh, view).is_some()).min_by(|a, b| near(a.1, a.2).total_cmp(&near(b.1, b.2)));
            if let Some((name, x, y)) = pick
                && let Some((db, pan)) = heard_as(&Heard { noise: Noise::Finished, x, y, everywhere: false }, cam, fw, fh, view)
            {
                self.play_on(true, name, db - 6.0, pan);
            }
        }
    }

    /// Plays what the sim noted since the last frame, as heard from the camera; and forgets it.
    pub fn hear(&mut self, sounds: &mut Vec<Heard>, cam: &Camera, fw: usize, fh: usize, view: f32) {
        let mut started: Vec<Noise> = Vec::new();
        for h in sounds.drain(..) {
            if started.len() >= AT_ONCE || started.iter().filter(|&&n| n == h.noise).count() >= SAME_AT_ONCE {
                continue;
            }
            let Some((db, pan)) = heard_as(&h, cam, fw, fh, view) else { continue };
            let db = db
                + match h.noise {
                    Noise::Thunder => THUNDER_DB,
                    Noise::Order => ORDER_DB,
                    _ => 0.0,
                };
            if self.play(file_of(h.noise), db, pan) {
                started.push(h.noise);
            }
        }
    }

    /// Plays a take of `name` at `db` and `pan`, a little varied in loudness
    /// and pitch. False if there is none, or no device.
    fn play(&mut self, name: &str, db: f32, pan: f32) -> bool {
        self.play_on(false, name, db, pan)
    }

    /// As `play`, on the ambience's track or the effects'.
    fn play_on(&mut self, ambience: bool, name: &str, db: f32, pan: f32) -> bool {
        // The takes that can be played, each with its length (in a browser
        // not those still to be fetched).
        let is_take = |n: &str| n == name || n.strip_prefix(name).is_some_and(|r| r.starts_with('_') && r[1..].bytes().all(|b| b.is_ascii_digit()));
        let takes: Vec<(usize, f32)> = (0..SFX.len()).filter(|&k| is_take(SFX[k].0)).filter_map(|k| Some((k, self.device.secs(k)?))).collect();
        if takes.is_empty() || !self.device.ready() {
            return false;
        }
        self.turn = self.turn.wrapping_add(1);
        self.seed = self.seed.wrapping_mul(1_664_525).wrapping_add(1_013_904_223);
        let wobble = |k: u32| ((self.seed >> k) & 255) as f32 / 255.0 - 0.5;
        let (take, secs) = takes[self.turn as usize % takes.len()];
        let rate = 1.0 + 0.08 * wobble(16) as f64;
        let played = self.device.play(ambience, take, db + 2.0 * wobble(8), pan, rate);
        if played {
            self.notes.push(Played { name: SFX[take].0, voice: if ambience { Voice::Town } else { Voice::Effect }, db, secs: (secs as f64 / rate) as f32 });
        }
        played
    }

    /// Every sound file, for the sound list: the effects and the beds, then the tunes.
    pub fn files() -> Vec<(&'static str, Voice)> {
        let sfx = SFX.iter().map(|&(n, _)| (n, if BEDS.contains(&n) { Voice::Bed } else { Voice::Effect }));
        sfx.chain(MUSIC.iter().map(|&(n, _)| (n, Voice::Music))).collect()
    }

    /// What goes on sounding, for the sound list: the beds that are heard,
    /// each as loud as it is faded to, and the tune.
    pub fn playing(&self) -> Vec<Played> {
        let beds = self.beds.iter().zip(BEDS).zip(BED_DB).filter(|((level, _), _)| **level > 0.01).map(|((level, name), db)| Played { name, voice: Voice::Bed, db: -36.0 * (1.0 - level.min(1.0)) + db, secs: 0.0 });
        beds.chain(self.tune.iter().map(|k| Played { name: MUSIC[*k].0, voice: Voice::Music, db: 0.0, secs: 0.0 })).collect()
    }

    /// The sound list's play button: the file `name` as it is - full, in
    /// the middle, unvaried - instead of the one it played before; pressed
    /// again while it sounds, it only stops.
    pub fn audition(&mut self, name: &str) {
        let again = self.audition.take().is_some_and(|was| self.device.audition_stop() && was == name);
        let (false, Some(k)) = (again, SFX.iter().position(|(n, _)| *n == name)) else { return };
        if self.device.audition(k) {
            self.audition = Some(SFX[k].0);
        }
    }
}

/// How many villagers are seen gathered: out and about on screen within
/// CROWD_REACH of a market, a tavern or the town hall.
pub fn crowd_on_screen(game: &Game, cam: &Camera, fw: usize, fh: usize) -> usize {
    let spots: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.built && matches!(b.kind(), Kind::Market | Kind::Alehouse | Kind::TownHall)).map(|b| (b.pose.x, b.pose.y)).collect();
    if spots.is_empty() {
        return 0;
    }
    let (x0, y0) = cam.to_world(fw, fh, 0, 0);
    let (x1, y1) = cam.to_world(fw, fh, fw as i32, fh as i32);
    game.npcs
        .iter()
        .filter(|n| n.visible() && (x0..x1).contains(&n.x) && (y0..y1).contains(&n.y))
        .filter(|n| spots.iter().any(|&(x, y)| (n.x - x).hypot(n.y - y) < CROWD_REACH))
        .count()
}

/// As `crowd_on_screen`, of those by an inn (a tavern or an alehouse).
pub fn inn_crowd_on_screen(game: &Game, cam: &Camera, fw: usize, fh: usize) -> usize {
    let inns: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.built && b.kind().is_inn()).map(|b| (b.pose.x, b.pose.y)).collect();
    let (x0, y0) = cam.to_world(fw, fh, 0, 0);
    let (x1, y1) = cam.to_world(fw, fh, fw as i32, fh as i32);
    game.npcs.iter().filter(|n| n.visible() && (x0..x1).contains(&n.x) && (y0..y1).contains(&n.y)).filter(|n| inns.iter().any(|&(x, y)| (n.x - x).hypot(n.y - y) < CROWD_REACH)).count()
}

/// The animal heard at a building that keeps some: a farm's fenced cattle
/// or sheep, a sheep or pig farm's flock, a horse farm's or war stable's
/// horses.
pub fn animal_at(b: &ashenfort::sim::building::Building) -> Option<&'static str> {
    match b.kind() {
        _ if !b.built => None,
        Kind::Farm => b.sweep.as_ref().filter(|s| s.fenced && s.herd > 0).and_then(|s| match s.animals {
            CATTLE => Some("cow"),
            SHEEP => Some("sheep"),
            _ => None,
        }),
        Kind::SheepFarm if b.flock > 0 => Some("sheep"),
        Kind::PigFarm if b.flock > 0 => Some("pig"),
        Kind::Stable if b.horses > 0 => Some("horse"),
        _ => None,
    }
}

/// How many fire pits are seen alight: on screen, with heat in them.
pub fn campfires_on_screen(game: &Game, cam: &Camera, fw: usize, fh: usize) -> usize {
    let (x0, y0) = cam.to_world(fw, fh, 0, 0);
    let (x1, y1) = cam.to_world(fw, fh, fw as i32, fh as i32);
    game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::FirePit && b.heat > 0 && (x0..x1).contains(&b.pose.x) && (y0..y1).contains(&b.pose.y)).count()
}

/// How many builders are seen at work: on screen, at their place on a site.
pub fn builders_on_screen(game: &Game, cam: &Camera, fw: usize, fh: usize) -> usize {
    let (x0, y0) = cam.to_world(fw, fh, 0, 0);
    let (x1, y1) = cam.to_world(fw, fh, fw as i32, fh as i32);
    game.npcs
        .iter()
        .filter(|n| n.state == ashenfort::sim::npc::State::Build && n.visible() && (x0..x1).contains(&n.x) && (y0..y1).contains(&n.y))
        .filter(|n| (n.tx - n.x).abs() < 0.6 && (n.ty - n.y).abs() < 0.6)
        .count()
}

/// How many buildings are seen on fire.
pub fn burning_on_screen(game: &Game, cam: &Camera, fw: usize, fh: usize) -> usize {
    let (x0, y0) = cam.to_world(fw, fh, 0, 0);
    let (x1, y1) = cam.to_world(fw, fh, fw as i32, fh as i32);
    game.buildings.iter().flatten().filter(|b| b.burning > 0 && (x0..x1).contains(&b.pose.x) && (y0..y1).contains(&b.pose.y)).count()
}

/// What fills the screen, each 0 to 1: the town (its people, and its
/// buildings), the forest (trees) and water (rivers and lakes, the sea).
pub fn view_of(game: &Game, cam: &Camera, fw: usize, fh: usize) -> (f32, f32, f32) {
    let w = &game.world;
    let (mut trees, mut wet, mut built, mut n) = (0, 0, 0, 0);
    for j in 0..9 {
        for i in 0..9 {
            let (x, y) = cam.to_world(fw, fh, (fw * (2 * i + 1) / 18) as i32, (fh * (2 * j + 1) / 18) as i32);
            if !w.inside(x as i32, y as i32) {
                continue;
            }
            let k = w.idx(x as usize, y as usize);
            n += 1;
            trees += (w.canopy[k] != 0) as u32;
            wet += is_water(w.ground[k]) as u32;
            built += (w.cover[k] >= ashenfort::world::C_BUILDING) as u32;
        }
    }
    let (x0, y0) = cam.to_world(fw, fh, 0, 0);
    let (x1, y1) = cam.to_world(fw, fh, fw as i32, fh as i32);
    let people = game.npcs.iter().filter(|p| p.visible() && p.x >= x0 && p.x < x1 && p.y >= y0 && p.y < y1).count();
    let share = |c: u32| if n == 0 { 0.0 } else { c as f32 / n as f32 };
    let town = (people as f32 / 25.0 + share(built) * 3.0).min(1.0);
    (town, (share(trees) * 1.6).min(1.0), (share(wet) * 3.0).min(1.0))
}

#[cfg(test)]
mod tests {
    /// A slider is linear in the sound's level: half way, half as loud.
    #[test]
    fn a_slider_is_linear_in_level() {
        let level = |v: u8| 10f32.powf(slider_db(v) / 20.0);
        for v in 1..=10u8 {
            assert!((level(v) - v as f32 / 10.0).abs() < 1e-4, "{v}: {}", level(v));
        }
        assert_eq!(slider_db(10), 0.0);
    }

    use super::*;
    use kira::sound::static_sound::StaticSoundData;
    use kira::sound::streaming::StreamingSoundData;
    use std::io::Cursor;

    /// Every sound built in reads as Ogg, and every noise has a take to play.
    #[test]
    fn every_noise_has_a_sound() {
        for &(name, bytes) in SFX {
            assert!(StaticSoundData::from_cursor(Cursor::new(bytes)).is_ok(), "{name}.ogg does not read");
        }
        let takes = |n: Noise| SFX.iter().filter(|(f, _)| *f == file_of(n) || f.strip_prefix(file_of(n)).is_some_and(|r| r.starts_with('_'))).count();
        for n in Noise::ALL {
            assert!(takes(n) > 0, "no sound for {n:?} ({}.ogg)", file_of(n));
        }
    }

    /// The town's sounds are built in: the murmur's two beds, and four takes
    /// each of a cart, a horse cart and a door.
    #[test]
    fn the_town_has_its_sounds() {
        for name in ["amb_crowd_small", "amb_crowd", "amb_worksite", "amb_fire", "amb_tavern", "amb_wind_winter"] {
            assert!(SFX.iter().any(|(n, _)| *n == name), "no {name}.ogg");
        }
        for name in ["cart", "horse_cart", "door"] {
            let takes = SFX.iter().filter(|(n, _)| n.strip_prefix(name).is_some_and(|r| r.starts_with('_') && r[1..].bytes().all(|b| b.is_ascii_digit()))).count();
            assert!(takes >= 4, "{name}: {takes} takes");
        }
        assert!(BEDS.iter().all(|b| SFX.iter().any(|(n, _)| n == b)), "every bed has its sound (else the levels slip a place)");
    }

    /// A crowd is counted only by the hall (a market, an alehouse) and only on
    /// screen: villagers out in the fields are not one.
    #[test]
    fn a_crowd_is_where_people_gather_in_sight() {
        use ashenfort::sim::building::Pose;
        use ashenfort::world::World;
        let mut game = Game::with_world(World::blank(1024), 5);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.0, y: 512.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.add_settlers(1);
        for (k, n) in game.npcs.iter_mut().enumerate() {
            (n.x, n.y) = if k % 2 == 0 { (540.0, 560.0) } else { (900.0, 900.0) };
        }
        let half = game.npcs.len().div_ceil(2);
        let cam = Camera { x: 512.0, y: 512.0, zoom: 1 };
        assert_eq!(crowd_on_screen(&game, &cam, 480, 270), half, "those by the hall, not those far off");
        let away = Camera { x: 100.0, y: 100.0, zoom: 1 };
        assert_eq!(crowd_on_screen(&game, &away, 480, 270), 0, "none when the hall is out of sight");
    }

    /// The worksite's bed follows builders at their place on screen, the
    /// fire's buildings burning on screen.
    #[test]
    fn worksite_and_fire_follow_what_is_seen() {
        use ashenfort::sim::building::Pose;
        use ashenfort::sim::npc::State;
        use ashenfort::world::World;
        let mut game = Game::with_world(World::blank(1024), 5);
        game.autonomy = false;
        game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 512.0, y: 512.0, dx: 0.0, dy: 1.0 }).unwrap();
        game.add_settlers(1);
        for (k, n) in game.npcs.iter_mut().enumerate() {
            n.state = State::Build;
            (n.x, n.y) = (540.0, 530.0);
            // Every other one still on the way to their place.
            (n.tx, n.ty) = if k % 2 == 0 { (n.x, n.y) } else { (n.x + 20.0, n.y) };
        }
        let cam = Camera { x: 512.0, y: 512.0, zoom: 1 };
        let away = Camera { x: 100.0, y: 100.0, zoom: 1 };
        assert_eq!(builders_on_screen(&game, &cam, 480, 270), game.npcs.len().div_ceil(2), "those at their place");
        assert_eq!(builders_on_screen(&game, &away, 480, 270), 0);
        assert_eq!(burning_on_screen(&game, &cam, 480, 270), 0);
        game.buildings.iter_mut().flatten().find(|b| b.kind() == Kind::TownHall).unwrap().burning = 1;
        assert_eq!(burning_on_screen(&game, &cam, 480, 270), 1);
        assert_eq!(burning_on_screen(&game, &away, 480, 270), 0);
    }

    /// Pigs are heard at a pig farm with a flock, horses at a horse farm
    /// that keeps some; an inn's crowd is those by the inn, not the hall.
    #[test]
    fn pigs_horses_and_an_inns_crowd() {
        use ashenfort::sim::building::Pose;
        use ashenfort::world::World;
        let mut game = Game::with_world(World::blank(1024), 5);
        game.autonomy = false;
        let at = |kind, x: f32| Pose { mirror: false, span: 0, kind, x, y: 512.0, dx: 0.0, dy: 1.0 };
        game.place_built(at(Kind::TownHall, 512.0)).unwrap();
        let pigs = game.place_built(at(Kind::PigFarm, 300.0)).unwrap() as usize;
        let horses = game.place_built(at(Kind::Stable, 700.0)).unwrap() as usize;
        game.place_built(Pose { y: 700.0, ..at(Kind::Alehouse, 512.0) }).unwrap();
        (game.buildings[pigs].as_mut().unwrap().flock, game.buildings[horses].as_mut().unwrap().horses) = (0, 0);
        assert_eq!((animal_at(game.buildings[pigs].as_ref().unwrap()), animal_at(game.buildings[horses].as_ref().unwrap())), (None, None), "none kept, none heard");
        (game.buildings[pigs].as_mut().unwrap().flock, game.buildings[horses].as_mut().unwrap().horses) = (2, 1);
        assert_eq!((animal_at(game.buildings[pigs].as_ref().unwrap()), animal_at(game.buildings[horses].as_ref().unwrap())), (Some("pig"), Some("horse")));
        game.add_settlers(1);
        for (k, n) in game.npcs.iter_mut().enumerate() {
            (n.x, n.y) = if k % 2 == 0 { (530.0, 720.0) } else { (530.0, 540.0) };
        }
        let cam = Camera { x: 512.0, y: 620.0, zoom: 1 };
        assert_eq!(inn_crowd_on_screen(&game, &cam, 480, 270), game.npcs.len().div_ceil(2), "those by the alehouse, not those by the hall");
    }

    /// Each building heard at work has a sound built in, and it opens.
    #[test]
    fn buildings_have_their_sounds() {
        for name in ["mill", "mine", "pig", "horse", "march"] {
            let (_, bytes) = SFX.iter().find(|(n, _)| n.strip_prefix(name).is_some_and(|r| r.starts_with('_'))).unwrap_or_else(|| panic!("no {name}_1.ogg"));
            assert!(StaticSoundData::from_cursor(Cursor::new(*bytes)).is_ok(), "{name} does not open");
        }
    }

    /// The day's tunes (four), the night's, the threat's and the battle's
    /// (two each) are built in, and open as streams.
    /// The battle over, its music fades out at once - not twenty seconds
    /// on - and no battle tune starts again while it does (the owner,
    /// 2026-11-25); back in the battle, its tunes; the threat's and the
    /// town's as before.
    #[test]
    fn the_battle_music_ends_with_the_battle() {
        assert_eq!(war_tunes(War::Battle, 0.0, "town_day"), Some("battle"), "in the battle");
        assert_eq!(war_tunes(War::Battle, 1.0, "town_day"), None, "a second after it: fading out, nothing after");
        assert_eq!(war_tunes(War::Battle, WAR_COOL - 1.0, "town_day"), None, "and on till the music comes down");
        assert_eq!(war_tunes(War::Threat, 0.0, "town_day"), Some("threat"));
        assert_eq!(war_tunes(War::Calm, 0.0, "town_night"), Some("town_night"));
        assert!(BATTLE_FADE < WAR_COOL, "faded out before the next music may come");
    }

    #[test]
    fn the_town_has_its_tunes() {
        for name in ["town_day", "town_day_2", "town_day_3", "town_day_4", "town_night", "town_night_2", "town_night_3", "winter_day", "winter_day_2", "title", "tavern", "threat", "threat_2", "battle", "battle_2"] {
            let (_, bytes) = MUSIC.iter().find(|(n, _)| *n == name).unwrap_or_else(|| panic!("no {name}.ogg"));
            assert!(StreamingSoundData::from_cursor(Cursor::new(*bytes)).is_ok(), "{name}.ogg does not open");
        }
    }

    /// The device plays what it is asked - or, with no sound device (the
    /// headless runs, a machine that only tests), nothing, and the game goes
    /// on. (The master volume at 0: a machine with sound stays quiet too.)
    #[test]
    fn a_device_plays_or_stays_silent() {
        let mut audio = Audio::new(&Settings { master: 0, ..Settings::default() });
        assert!(audio.playing().is_empty(), "nothing is heard at the start: the beds begin silent");
        let there = audio.device.ready();
        assert_eq!(audio.play("bow", 0.0, 0.0), there, "an effect plays if there is a device");
        assert_eq!(audio.notes.len(), there as usize);
        assert!(audio.notes.iter().all(|p| p.secs > 0.0), "and is noted with its length");
        assert!(!audio.play("no_such_sound", 0.0, 0.0), "none of that name");
        audio.fade(&[1.0; BEDS.len()]);
        assert_eq!(audio.playing().len(), BEDS.len(), "every bed faded up is heard");
        audio.music(Some("title"), 10.0, 1.0);
        assert_eq!(audio.tune.is_some(), there, "a tune begins if there is a device");
        audio.music(Some("battle"), 0.1, 1.0);
        audio.audition("bow");
        audio.audition("bow");
        audio.hush();
        assert!(audio.playing().len() <= 1, "hushed: the beds down, at most a tune fading in");
    }

    /// A sound in the middle of the screen is heard at full loudness and
    /// centred; one at the right edge quieter and to the right; one off screen
    /// not at all; zoomed out, quieter; a horn everywhere, at full loudness.
    #[test]
    fn sounds_are_heard_where_the_camera_is() {
        let cam = Camera { x: 500.0, y: 500.0, zoom: 1 };
        let at = |x: f32, y: f32| Heard { noise: Noise::Bow, x, y, everywhere: false };
        let (db, pan) = heard_as(&at(500.0, 500.0), &cam, 200, 100, 1.0).unwrap();
        assert!(db.abs() < 0.01 && pan.abs() < 0.01);
        let (db, pan) = heard_as(&at(598.0, 500.0), &cam, 200, 100, 1.0).unwrap();
        assert!(db < -5.0 && pan > 0.7, "at the right edge: {db} dB, pan {pan}");
        assert!(heard_as(&at(800.0, 500.0), &cam, 200, 100, 1.0).is_none(), "off screen");
        let far = Camera { zoom: 4, ..cam };
        assert!(heard_as(&at(500.0, 500.0), &far, 200, 100, 4.0).unwrap().0 < -7.0, "zoomed out");
        let horn = Heard { noise: Noise::Horn, x: 0.0, y: 0.0, everywhere: true };
        assert_eq!(heard_as(&horn, &far, 200, 100, 4.0), Some((0.0, 0.0)));
    }
}
