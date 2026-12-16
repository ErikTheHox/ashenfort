//! Films and pictures of the painted world (`ashenfort --film NAME --out
//! DIR`; `dokumentation/running.md`, *Films of the painted world*), for the
//! website. The painted world is the window's to draw, on the graphics card
//! (`painted.rs`), so the headless scenarios (`promo`, `trailer`) cannot
//! show it: here the window is open, 1920 x 1080, and draws each frame as a
//! player has it with the painting on, the interface left out - and a
//! script on a thread of its own steps the game and says what to draw.
//!
//! The script (`run`) owns its games. For each frame it hands the session
//! to the window (`Stage::frame`), which draws it and hands it back with
//! the picture: the script waits meanwhile, so a film is written straight
//! down as `trailer.rs` is. Nothing is held to the wall's clock: a frame is
//! a sixtieth of a second of film however long it took to draw (under
//! `xvfb-run`, with no graphics card, several a second).

use crate::config::*;
use crate::headless::save_png;
use crate::promo::{self, P};
use crate::render::{Camera, Frame};
use crate::sim::Game;
use crate::ui::Session;
use std::io::Write;
use std::path::Path;
use std::process::{Child, Command, Stdio};
use std::sync::mpsc::{sync_channel, Receiver, SyncSender};

pub const W: usize = 1920;
pub const H: usize = 1080;
pub const FPS: u32 = 60;
/// Frames drawn and dropped before a picture or a shot's first frame: the
/// painting's pieces of the view made (`--measure --shots` waits 120).
const WARM: u32 = 60;
const WORDS_FADE: u32 = 24;
const OPEN: u32 = 40;
const CLOSE: u32 = 70;
pub const GOLD: [u8; 3] = [245, 200, 90];
pub const PAPER: [u8; 3] = [240, 232, 214];

/// A frame asked of the window: the session to draw as it stands (its view
/// set), the film's time since the last, and whether the picture is wanted.
pub struct Take {
    pub session: Box<Session>,
    pub dt: f32,
    pub keep: bool,
    /// The interface drawn over it, as the player has it.
    pub ui: bool,
}

/// The window's answer: the session back, and the picture (RGBA, `W` x `H`,
/// top row first; empty if not wanted).
pub struct Taken {
    pub session: Box<Session>,
    pub px: Vec<u8>,
}

/// The window's end: what it is asked to draw, and where it answers.
pub struct Booth {
    pub takes: Receiver<Take>,
    pub taken: SyncSender<Taken>,
}

/// The script's end.
pub struct Stage {
    takes: SyncSender<Take>,
    taken: Receiver<Taken>,
    /// A stand-in left in the script's hands while its session is with the
    /// window.
    spare: Option<Box<Session>>,
    out: String,
}

/// How far out a view is: `Close` a world pixel on two of the screen's,
/// `Out(z)` `z` world pixels to one (1, 2, 4 ... as the wheel steps).
#[derive(Clone, Copy, PartialEq)]
pub enum Zoom {
    Close,
    Out(i32),
}

impl Zoom {
    /// World pixels across the screen.
    pub fn across(self) -> f32 {
        match self {
            Zoom::Close => W as f32 / 2.0,
            Zoom::Out(z) => (W as i32 * z) as f32,
        }
    }
}

/// A small game for the window to hold while it has none of the script's.
fn stand_in() -> Box<Session> {
    let size = 1024;
    let game = Game::start(&crate::sim::Setup { layout: crate::world::Layout::Open, size, seed: 1, wave_later: 0 });
    Box::new(Session::with_game(game, Camera { x: size as f32 / 2.0, y: size as f32 / 2.0, zoom: 1 }))
}

/// The film `name` begun on a thread of its own, writing into `out`: the
/// window's end of it, and a session for the window to hold meanwhile. The
/// film is over when `Booth::takes` closes.
pub fn start(name: String, out: String) -> (Booth, Box<Session>) {
    let (takes, asked) = sync_channel(0);
    let (answer, taken) = sync_channel(0);
    let mut stage = Stage { takes, taken, spare: Some(stand_in()), out };
    std::thread::spawn(move || {
        let t0 = std::time::Instant::now();
        if let Err(e) = run(&name, &mut stage) {
            println!("the film {name} could not be made: {e}");
        }
        println!("{name}: {:.0} s to make", t0.elapsed().as_secs_f64());
    });
    (Booth { takes: asked, taken: answer }, stand_in())
}

impl Stage {
    /// A frame of `session` as the window paints it, the view's middle on
    /// `at`; its smoke, water and the like moved on `dt` seconds. The
    /// picture if `keep`, else nothing.
    pub fn frame(&mut self, session: &mut Box<Session>, at: P, zoom: Zoom, dt: f32, keep: bool) -> std::io::Result<Vec<u8>> {
        self.frame_as(session, at, zoom, dt, keep, false)
    }

    /// `frame`; with `ui`, the interface over it as the player has it (the
    /// game not paused, so no time may pass: `dt` 0).
    fn frame_as(&mut self, session: &mut Box<Session>, at: P, zoom: Zoom, dt: f32, keep: bool, ui: bool) -> std::io::Result<Vec<u8>> {
        let gone = || std::io::Error::other("the window is gone");
        (session.cam.x, session.cam.y) = (at.0.round(), at.1.round());
        (session.cam.zoom, session.magnified) = match zoom {
            Zoom::Close => (1, true),
            Zoom::Out(z) => (z, false),
        };
        (session.scale, session.paused, session.filming, session.painted) = (1, !ui, true, true);
        session.game.debug.no_fog = true;
        let spare = self.spare.take().ok_or_else(gone)?;
        let session_out = std::mem::replace(session, spare);
        self.takes.send(Take { session: session_out, dt: if ui { 0.0 } else { dt }, keep, ui }).map_err(|_| gone())?;
        let Taken { session: back, px } = self.taken.recv().map_err(|_| gone())?;
        self.spare = Some(std::mem::replace(session, back));
        Ok(px)
    }

    /// The view drawn till the painting has all its pieces (nothing kept).
    pub fn warm(&mut self, session: &mut Box<Session>, at: P, zoom: Zoom) -> std::io::Result<()> {
        for _ in 0..WARM {
            self.frame(session, at, zoom, 0.0, false)?;
        }
        Ok(())
    }

    /// A picture of the game as it stands: `OUT/NAME.png`, 1920 x 1080.
    pub fn picture(&mut self, session: &mut Box<Session>, at: P, zoom: Zoom, name: &str) -> std::io::Result<()> {
        let frame = self.still(session, at, zoom, false)?;
        self.write(&frame, name)
    }

    /// The same with the interface over it, as the player has it on screen.
    pub fn played(&mut self, session: &mut Box<Session>, at: P, zoom: Zoom, name: &str) -> std::io::Result<()> {
        let frame = self.still(session, at, zoom, true)?;
        self.write(&frame, name)
    }

    fn still(&mut self, session: &mut Box<Session>, at: P, zoom: Zoom, ui: bool) -> std::io::Result<Frame> {
        self.warm(session, at, zoom)?;
        let px = self.frame_as(session, at, zoom, 1.0 / FPS as f32, true, ui)?;
        let mut frame = Frame::new(W, H);
        fill(&mut frame, &px);
        Ok(frame)
    }

    fn write(&self, frame: &Frame, name: &str) -> std::io::Result<()> {
        std::fs::create_dir_all(&self.out)?;
        save_png(frame, &Path::new(&self.out).join(format!("{name}.png")), 1);
        Ok(())
    }
}

/// The window's picture into a frame.
fn fill(frame: &mut Frame, px: &[u8]) {
    for (p, q) in frame.px.iter_mut().zip(px.chunks_exact(4)) {
        *p = [q[0], q[1], q[2], 255];
    }
}

/// A line of words over the film: the text, its top, how large, its colour.
pub type Line = (&'static str, usize, usize, [u8; 3]);

/// A shot's one line, low on the picture.
pub const fn caption(text: &'static str) -> [Line; 1] {
    [(text, 900, 3, PAPER)]
}

/// Seconds as frames.
pub const fn secs(s: f32) -> u32 {
    (s * FPS as f32) as u32
}

/// A film being made (as `trailer::Film`, of the window's pictures):
/// `ffmpeg` taking frames, and the shots so far.
pub struct Film {
    ffmpeg: Child,
    large: Frame,
    frames: u32,
    /// The whole film's length in frames, for the close.
    length: u32,
    shots: Vec<(&'static str, u32, u32)>,
    /// The cannon's shots and the shells' bursts on screen: when (seconds),
    /// which sound, how loud (dB) and where across (-1 left to 1 right), for
    /// the sound to be laid under the film (`OUT/NAME-sounds.txt`).
    heard: Vec<(f32, &'static str, f32, f32)>,
    /// Frames to hold back at the end of the next shot, and those held: the
    /// shot after dissolves out of them.
    pub hold: u32,
    held: Vec<Vec<u8>>,
    /// A battle's ticks so far, once it has begun: from then on the towers'
    /// stores are filled every hundredth, in a shot as between shots, as
    /// `--scenario war` fills them (the battle seen is the battle tried).
    pub battle: Option<u32>,
    /// A loop, not a film: not darkened at its two ends.
    pub bare: bool,
    /// The view shaken this many world pixels by every cannon shot and
    /// burst heard in it, dying away over a quarter of a second (0: still).
    pub shake: f32,
    jolt: f32,
    name: &'static str,
}

impl Film {
    /// `OUT/NAME-silent.mp4`, `length` frames long.
    pub fn new(stage: &Stage, name: &'static str, length: u32) -> std::io::Result<Film> {
        std::fs::create_dir_all(&stage.out)?;
        let ffmpeg = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{W}x{H}"), "-r", &FPS.to_string(), "-i", "-"])
            .args(["-c:v", "libx264", "-preset", "slow", "-crf", "17", "-pix_fmt", "yuv420p", "-movflags", "+faststart"])
            .arg(Path::new(&stage.out).join(format!("{name}-silent.mp4")))
            .stdin(Stdio::piped())
            .spawn()?;
        Ok(Film { ffmpeg, large: Frame::new(W, H), frames: 0, length, shots: Vec::new(), heard: Vec::new(), hold: 0, held: Vec::new(), battle: None, bare: false, shake: 0.0, jolt: 0.0, name })
    }

    /// The picture in `large` into the film: `lines` over it as strongly as
    /// `shown` (0 to 1), darkened at the film's two ends.
    fn frame(&mut self, lines: &[Line], shown: f32) -> std::io::Result<()> {
        let alpha = (shown.clamp(0.0, 1.0) * 255.0) as u32;
        if alpha > 0 {
            // (A band of shade behind the words, so they read over any ground.)
            for &(_, top, k, _) in lines {
                self.large.rect_blend(0, (top + 5 * k) as i32, W as i32, (30 * k) as i32, [12, 10, 10], alpha * 90 / 255);
            }
            for &(text, top, k, color) in lines {
                promo::words(&mut self.large, text, top, k, color, alpha);
            }
        }
        let light = (self.frames as f32 / OPEN as f32).min((self.length.saturating_sub(self.frames + 1)) as f32 / CLOSE as f32).clamp(0.0, 1.0);
        if light < 1.0 && !self.bare {
            let l = (light * 256.0) as u32;
            for p in &mut self.large.px {
                *p = [(p[0] as u32 * l / 256) as u8, (p[1] as u32 * l / 256) as u8, (p[2] as u32 * l / 256) as u8, 255];
            }
        }
        self.frames += 1;
        self.ffmpeg.stdin.as_mut().expect("ffmpeg's stdin").write_all(self.large.bytes())
    }

    /// A shot of the game: `frames` of it, the game stepped `pace` ticks a
    /// frame (a third of a tick is the game's own pace), the view where
    /// `view` puts it as the shot goes (0 to 1), `lines` over it - coming in
    /// as it begins and going as it ends (`ends`; not: the words stay
    /// across the cut). With `hold` set its last so many frames are held
    /// back and the next shot dissolves out of them.
    #[allow(clippy::too_many_arguments)]
    /// A tick of the film's game (a battle's: `battle`).
    fn tick(&mut self, game: &mut Game) {
        if let Some(n) = &mut self.battle {
            if n.is_multiple_of(100) {
                game.fill_tower_ammo();
            }
            *n += 1;
        }
        game.tick();
    }

    /// The battle run on unseen till its tick `till`, or till none of the
    /// dead are left.
    pub fn run(&mut self, game: &mut Game, till: u32) {
        while self.battle.is_some_and(|n| n < till) && dead(game).0 > 0 {
            self.tick(game);
        }
    }

    pub fn shot(&mut self, stage: &mut Stage, name: &'static str, session: &mut Box<Session>, frames: u32, pace: f32, zoom: Zoom, view: impl Fn(&Game, f32) -> P, lines: &[Line], ends: (bool, bool)) -> std::io::Result<()> {
        let (hold, from) = (std::mem::take(&mut self.hold).min(frames), std::mem::take(&mut self.held));
        println!("{:>6.2} s  {name} ({:.1} s)", self.frames as f32 / FPS as f32, (frames - hold) as f32 / FPS as f32);
        self.shots.push((name, self.frames, frames - hold));
        stage.warm(session, view(&session.game, 0.0), zoom)?;
        let mut owed = 0.0f32;
        session.game.sounds.clear();
        for k in 0..frames {
            owed += pace;
            while owed >= 1.0 {
                owed -= 1.0;
                self.tick(&mut session.game);
            }
            // (No further out than the map goes: beyond its edge there is nothing to see.)
            let (size, half) = (session.game.world.size as f32, zoom.across() / 2.0);
            let at = view(&session.game, k as f32 / frames.max(1) as f32);
            let at = (at.0.clamp(half.min(size / 2.0), (size - half).max(size / 2.0)), at.1.clamp((half * H as f32 / W as f32).min(size / 2.0), (size - half * H as f32 / W as f32).max(size / 2.0)));
            let heard = self.heard.len();
            self.note_heard(&mut session.game, at, zoom);
            if self.heard.len() > heard {
                self.jolt = self.shake;
            }
            let n = self.frames as f32;
            let at = (at.0 + self.jolt * (n * 2.3).sin(), at.1 + self.jolt * (n * 3.1).cos());
            self.jolt *= 0.88;
            let px = stage.frame(session, at, zoom, 1.0 / FPS as f32, true)?;
            if k >= frames - hold {
                self.held.push(px);
                continue;
            }
            fill(&mut self.large, &px);
            let n = from.len() as f32;
            if let Some(was) = from.get(k as usize) {
                let a = (k as f32 + 1.0) / (n + 1.0);
                let a = a * a * (3.0 - 2.0 * a);
                for (p, q) in self.large.px.iter_mut().zip(was.chunks_exact(4)) {
                    for c in 0..3 {
                        p[c] = (q[c] as f32 + (p[c] as f32 - q[c] as f32) * a).round() as u8;
                    }
                }
            }
            let coming = if !from.is_empty() { (k as f32 - n / 2.0) / (n / 2.0) } else if ends.0 { k as f32 / WORDS_FADE as f32 } else { 1.0 };
            let going = if ends.1 { (frames - 1 - k) as f32 / WORDS_FADE as f32 } else { 1.0 };
            self.frame(lines, coming.min(going))?;
        }
        Ok(())
    }

    /// The cannon's shots and the shells' bursts heard this frame, those on
    /// screen, as the game hears them (4 dB down a step out, up to 6 more
    /// toward the screen's edge) - one of each a tenth of a second at most.
    fn note_heard(&mut self, game: &mut Game, at: P, zoom: Zoom) {
        use crate::sim::noise::Noise;
        let now = self.frames as f32 / FPS as f32;
        let half = (zoom.across() / 2.0, zoom.across() * H as f32 / W as f32 / 2.0);
        for h in std::mem::take(&mut game.sounds) {
            let name = match h.noise {
                Noise::Cannon => "cannon",
                Noise::Blast => "blast",
                _ => continue,
            };
            let (ex, ey) = ((h.x - at.0) / half.0, (h.y - at.1) / half.1);
            if ex.abs() > 1.1 || ey.abs() > 1.1 || self.heard.iter().rev().take(8).any(|&(t, n, _, _)| n == name && now - t < 0.1) {
                continue;
            }
            let db = -4.0 * (zoom.across() / W as f32).max(1.0).log2() - 6.0 * ex.abs().max(ey.abs()).min(1.0);
            self.heard.push((now, name, db, (ex * 0.8).clamp(-1.0, 1.0)));
        }
    }

    /// The film closed: `ffmpeg` let finish, and the lists of shots and
    /// sounds written (`OUT/NAME-shots.txt`, `OUT/NAME-sounds.txt`).
    pub fn end(mut self, stage: &Stage) -> std::io::Result<()> {
        drop(self.ffmpeg.stdin.take());
        let status = self.ffmpeg.wait()?;
        let list: String = self.shots.iter().map(|&(name, at, frames)| format!("{name} {:.3} {:.3}\n", at as f32 / FPS as f32, frames as f32 / FPS as f32)).collect();
        std::fs::write(Path::new(&stage.out).join(format!("{}-shots.txt", self.name)), list)?;
        let heard: String = self.heard.iter().map(|&(t, name, db, pan)| format!("{t:.3} {name} {db:.1} {pan:.2}\n")).collect();
        std::fs::write(Path::new(&stage.out).join(format!("{}-sounds.txt", self.name)), heard)?;
        println!("{}: {} frames, {:.1} s; {} cannon shots and bursts heard; ffmpeg {status}", self.name, self.frames, self.frames as f32 / FPS as f32, self.heard.len());
        Ok(())
    }
}

/// A fortress made by itself for the war films: a ready-made town
/// (`headless::ready_town`) on open land, walled in a ring or a star, with
/// all that the game has to hold a wall.
pub struct War {
    pub hall: P,
    /// How far out the houses reach, and the wall's points: its tips (a
    /// ring's every point) and, of a star, the corners between them.
    pub reach: f32,
    /// How far out the wall's tips stand.
    pub far: f32,
    pub tips: Vec<P>,
    pub inner: Vec<P>,
    pub line: u16,
    /// What the town had lost before its wall stood (a town that grew has
    /// had its losses): buildings burnt, villagers killed, soldiers fallen;
    /// and the dead it had slain.
    pub before: (u32, u32, u32),
    pub slain: u32,
    /// The wall an arc, not all round the town: the way out to its middle
    /// (a unit way), where the dead are to come from.
    pub arc: Option<P>,
}

/// What a fortress is made of.
#[derive(Clone, Copy)]
pub struct Works {
    pub houses: u32,
    /// A star of so many tips, each this far out beyond its inner corners;
    /// 0: a ring of 24 lengths.
    pub tips: u32,
    pub deep: f32,
    pub moat: bool,
    pub stakes: bool,
    /// On each length of a star's wall, so many works set evenly along it,
    /// ballistas and bowmen's towers in turn.
    pub works: u32,
    /// Companies of bowmen up on each length beside a tip (a ring: by every
    /// third point), and how many bowmen in each.
    pub companies: u32,
    pub bows: u8,
    /// Thunder mortars inside each of a star's inner corners (a ring: by
    /// the points between its cannon towers).
    pub mortars: u32,
    /// The trees felled this far out beyond the wall: open ground to shoot over.
    pub glacis: f32,
    /// Not all round the town but an arc of so many degrees (0: all
    /// round), a length to every ten: on the side where the town reaches
    /// the least far out (`AF_FROM`: toward that point of the compass, in
    /// degrees), every building on that side behind it.
    pub arc: f32,
}

/// The fortress `works` asks for, on the first plains map (4,096 px): the
/// session and what stands where; None if the town or its wall found no room.
pub fn fortress(works: Works) -> Option<(Box<Session>, War)> {
    use crate::world::{Layout, MapKind, World};
    const SIZE: usize = 4096;
    let kind = MapKind::named("plains")?;
    let seed = (1..).find(|&s| MapKind::of(s).key == kind.key)?;
    let mut game = Game::with_world(World::generate_laid(SIZE, seed, kind, Layout::Open), seed);
    let (hall, _) = crate::headless::ready_town(&mut game, works.houses, true)?;
    let war = wall(&mut game, hall, works)?;
    // A clear morning: the first of the next twenty days with no rain and
    // the least cloud from its morning to its evening.
    let today = game.clock.day();
    let day = (today + 1..today + 21).min_by(|&a, &b| sky(a).total_cmp(&sky(b))).unwrap_or(today + 1);
    game.clock.tick = day as u64 * DAY_TICKS as u64 + (DAY_TICKS as f32 * 0.30) as u64;
    println!("day {day}: the sky's cloud at most {:.2}", sky(day));
    let session = Session::with_game(game, Camera { x: hall.0, y: hall.1, zoom: 1 });
    Some((Box::new(session), war))
}

/// How bad a day's sky is from its morning to its evening: its most cloud,
/// rain and wet ground counted tenfold.
fn sky(day: u32) -> f32 {
    (7..=19).map(|k| crate::time::Clock { tick: day as u64 * DAY_TICKS as u64 + (k as f32 * 0.04 * DAY_TICKS as f32) as u64 }.weather()).fold(0.0f32, |a, w| a.max(w.cloud + w.rain * 10.0 + w.wet * 10.0))
}

/// The town that grew by itself (`promo::town`, saved on its eve as `eve`)
/// walled as `works` asks, and lived on to the clearest morning of its next
/// three days (the season the same); None if its wall found no room.
pub fn walled(eve: &[u8], works: Works) -> Option<(Box<Session>, War)> {
    let mut session = Box::new(crate::save::decode(eve).ok()?);
    let hall = session.game.buildings.iter().flatten().find(|b| b.kind() == crate::sim::building::Kind::TownHall).map(|b| (b.pose.x, b.pose.y))?;
    let mut war = wall(&mut session.game, hall, works)?;
    let today = session.game.clock.day();
    let day = (today + 1..today + 4).min_by(|&a, &b| sky(a).total_cmp(&sky(b))).unwrap_or(today + 1);
    promo::until(&mut session.game, day, 0.30);
    let game = &session.game;
    (war.before, war.slain) = ((game.burnt, game.killed, game.fallen), game.slain);
    println!("day {day}: the sky's cloud at most {:.2}; {} villagers, {} soldiers", sky(day), session.game.villagers(), session.game.soldiers.len());
    Some((session, war))
}

/// A town walled by itself, in a ring or a star, with all that the game
/// has to hold a wall: `works` on the town of `game` round `hall`. None if
/// the wall found no room.
pub fn wall(game: &mut Game, hall: P, works: Works) -> Option<War> {
    use crate::sim::building::{Kind, Pose};
    use crate::sim::npc::Cargo;
    use crate::sim::war::Arm;
    use crate::sim::Command;
    // (How far out the town reaches: its farms too, which lie beyond its houses.)
    let reach = game.buildings.iter().flatten().map(|b| (b.pose.x - hall.0).hypot(b.pose.y - hall.1) + b.pose.radius()).fold(0.0f32, f32::max);
    (game.debug.instant_build, game.debug.instant_garrison, game.debug.no_fog, game.locks_off) = (true, true, true, true);
    let around = |n: u32, r: &dyn Fn(u32) -> f32, turn: f32| -> Vec<P> {
        (0..n).map(|k| {
            let a = (k as f32 + turn) * std::f32::consts::TAU / n as f32;
            (hall.0 + a.sin() * r(k), hall.1 - a.cos() * r(k))
        }).collect()
    };
    // The wall: nearer than 50 px beyond the town nothing; further out by
    // 20 px at a time till it finds room.
    let star = works.tips > 0;
    // (An arc: toward each of 36 points of the compass, how far out the
    // buildings reach that the arc is to stand before - those within its
    // half and 8 degrees more; the nearest such way first.)
    let half = (works.arc / 2.0).to_radians();
    let ways: Vec<(f32, f32)> = if works.arc > 0.0 {
        let asked: Option<f32> = std::env::var("AF_FROM").ok().and_then(|v| v.parse().ok());
        let mut ways: Vec<(f32, f32)> = (0..36).map(|k| asked.unwrap_or(k as f32 * 10.0).to_radians()).map(|a| {
            let to = (a.sin(), -a.cos());
            let out = game.buildings.iter().flatten().filter(|b| !b.kind().laid()).map(|b| ((b.pose.x - hall.0, b.pose.y - hall.1), b.pose.radius())).filter(|&((x, y), _)| x * to.0 + y * to.1 >= x.hypot(y) * (half + 8.0f32.to_radians()).cos()).map(|((x, y), r)| x.hypot(y) + r).fold(250.0f32, f32::max);
            (a, out)
        }).collect();
        ways.sort_by(|a, b| a.1.total_cmp(&b.1));
        ways
    } else {
        vec![(0.0, reach)]
    };
    let (line, pts, far, way) = ways.iter().flat_map(|&(a, out)| (0..if works.arc > 0.0 { 3 } else { 10 }).map(move |k| (a, out + 50.0 + k as f32 * 20.0))).find_map(|(a, r)| {
        let (pts, path) = if works.arc > 0.0 {
            let n = (works.arc / 10.0).round().max(2.0) as u32;
            let pts: Vec<P> = (0..=n).map(|k| a - half + 2.0 * half * k as f32 / n as f32).map(|a| (hall.0 + a.sin() * r, hall.1 - a.cos() * r)).collect();
            (pts.clone(), pts)
        } else {
            let pts = if star { around(works.tips * 2, &|k| if k % 2 == 0 { r + works.deep } else { r }, 0.0) } else { around(24, &|_| r, 0.5) };
            let mut closed = pts.clone();
            closed.push(pts[0]);
            (pts, closed)
        };
        let plan = game.plan_path(Kind::StoneWall, &path, None);
        game.place_line(plan, true).map_err(|why| println!("  no wall {r:.0} px out toward {:.0} degrees: {why}", a.to_degrees())).ok().map(|l| (l, pts, r + if star { works.deep } else { 0.0 }, (a.sin(), -a.cos())))
    })?;
    let arc = (works.arc > 0.0).then_some(way);
    // Open ground before it: the trees felled and gone (before an arc; a
    // wall all round, within it too).
    let felled: Vec<usize> = (0..game.world.trees.len()).filter(|&c| game.world.tree(c).is_some_and(|t| {
        let (x, y) = (t.cx() - hall.0, t.cy() - hall.1);
        x.hypot(y) < far + works.glacis && arc.is_none_or(|to| x.hypot(y) > far - 60.0 && x * to.0 + y * to.1 >= x.hypot(y) * (half + 12.0f32.to_radians()).cos())
    })).collect();
    for c in felled {
        game.world.fell_tree(c, None);
    }
    let (tips, inner): (Vec<P>, Vec<P>) = if star { (pts.iter().copied().step_by(2).collect(), pts.iter().copied().skip(1).step_by(2).collect()) } else { (pts.clone(), Vec::new()) };
    // Four gatehouses, in the lengths nearest the four winds - a star's
    // by its inner corners, out of the way of what comes at its tips.
    // (Its lengths: an arc's one fewer than its points.)
    let (n, lens) = (pts.len(), pts.len() - arc.is_some() as usize);
    let on = |k: usize, t: f32| (pts[k % n].0 + (pts[(k + 1) % n].0 - pts[k % n].0) * t, pts[k % n].1 + (pts[(k + 1) % n].1 - pts[k % n].1) * t);
    // (An arc has those its roads make: the town walks round it.)
    let gate_at: Vec<P> = (0..lens).map(|k| on(k, if !star { 0.5 } else if k % 2 == 0 { 0.9 } else { 0.1 })).collect();
    for wind in [(1.0f32, 0.0f32), (0.0, 1.0), (-1.0, 0.0), (0.0, -1.0)].into_iter().filter(|_| arc.is_none()) {
        if let Some(m) = gate_at.iter().max_by(|a, b| ((a.0 - hall.0) * wind.0 + (a.1 - hall.1) * wind.1).total_cmp(&((b.0 - hall.0) * wind.0 + (b.1 - hall.1) * wind.1))) {
            let _ = game.apply(Command::CutGate(m.0, m.1));
        }
    }
    // On the wall: a cannon tower on every tip (a ring: every third
    // point), a bowmen's tower on every corner between (a ring: the
    // points between); along each length, ballistas and towers in turn.
    let toward = |p: P| {
        let (dx, dy) = (p.0 - hall.0, p.1 - hall.1);
        let d = dx.hypot(dy).max(1.0);
        (dx / d, dy / d)
    };
    let stand = |game: &mut Game, kind: Kind, p: P| {
        let (dx, dy) = toward(p);
        let pose = game.fit_tower(Pose { mirror: false, span: 0, kind, x: p.0, y: p.1, dx, dy });
        let (cargo, crew): (&[(Cargo, u32)], usize) = match kind {
            Kind::CannonTower => (&[(Cargo::FireShells, CANNON_SHELLS)], CANNON_CREW),
            Kind::Ballista => (&[(Cargo::Bolts, BALLISTA_BOLTS)], BALLISTA_CREW),
            _ => (&[(Cargo::Bows, TOWER_ARCHERS as u32), (Cargo::Arrows, 5 * TOWER_ARCHERS as u32)], TOWER_ARCHERS),
        };
        if let Ok(t) = game.place_built(pose) {
            for &(c, n) in cargo {
                game.put(t, c, n);
            }
            let _ = game.apply(Command::Hire(t, crew as u8, Arm::Bow));
        }
    };
    let (big, small): (Vec<P>, Vec<P>) = if star { (tips.clone(), inner.clone()) } else { (tips.iter().copied().step_by(3).collect(), tips.iter().copied().enumerate().filter(|(k, _)| k % 3 != 0).map(|(_, p)| p).collect()) };
    for &p in &big {
        stand(game, if crate::config::BLACK_POWDER { Kind::CannonTower } else { Kind::Tower }, p);
    }
    for &p in &small {
        stand(game, Kind::Tower, p);
    }
    for k in 0..lens {
        let m = works.works;
        for j in 0..m {
            stand(game, if j % 2 == 0 { Kind::Ballista } else { Kind::Tower }, on(k, (j + 1) as f32 / (m + 1) as f32));
        }
    }
    // (Stairs, moat and stakes after the towers: a tower stands proud of
    // the wall, where a moat dug first would be in its way.)
    // (An arc's works stand close: stairs to every stretch between two.)
    game.stairs_along(line, if arc.is_some() { 40.0 } else { 96.0 });
    for (kind, wanted) in [(Kind::Moat, works.moat), (Kind::Stakes, works.stakes)] {
        if wanted && let Err(why) = game.plan_along(kind, line).ok_or("no plan").and_then(|plan| game.place_line(plan, true)) {
            println!("  no {kind:?} along the wall: {why}");
        }
    }
    // Behind it: thunder mortars inside every corner, and a garrison
    // inside every tip, its companies of bowmen sent up beside the tip.
    let back = |p: P, by: f32, aside: f32| {
        let (dx, dy) = toward(p);
        ((p.0 - dx * by - dy * aside).floor() + 0.5, (p.1 - dy * by + dx * aside).floor() + 0.5)
    };
    if crate::config::MAGIC {
        for &p in if star { &inner } else { &small } {
            for j in 0..works.mortars {
                let (at, (dx, dy)) = (back(p, 60.0 + (j / 3) as f32 * 40.0, ((j % 3) as f32 - 1.0) * 44.0), toward(p));
                if let Ok(t) = game.place_built(Pose { mirror: false, span: 0, kind: Kind::ThunderMortar, x: at.0, y: at.1, dx, dy }) {
                    game.put(t, Cargo::ThunderShells, MORTAR_SHELLS);
                    let _ = game.apply(Command::Hire(t, MORTAR_CREW as u8, Arm::Bow));
                }
            }
        }
    }
    let mut posted = 0;
    for (k, &p) in big.iter().enumerate().filter(|_| works.bows > 0) {
        let by = if star { works.deep * 0.6 + 50.0 } else { 60.0 };
        let Some(g) = (0..6).flat_map(|j| [0.0f32, 34.0, -34.0].map(move |aside| (by + j as f32 * 30.0, aside))).find_map(|(by, aside)| {
            let (at, (dx, dy)) = (back(p, by, aside), toward(p));
            game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: at.0, y: at.1, dx, dy }).ok()
        }) else { continue };
        // (Each company up on a stretch of its own of the two lengths beside the tip.)
        let at = if star { 2 * k } else { 3 * k };
        for j in 0..works.companies {
            let t = (j as f32 + 0.5) / works.companies as f32;
            // (The lengths on either side of it: an arc's ends have but one.)
            let beside = [(at < lens).then(|| on(at, t)), (arc.is_none() || at > 0).then(|| on(at + n - 1, 1.0 - t))];
            for m in beside.into_iter().flatten() {
                if game.apply(Command::Hire(g, works.bows, Arm::Bow)).is_ok() {
                    let company = game.companies.last().map_or(0, |c| c.id);
                    let along = (pts[(at + 1) % n].0 - pts[at % n].0, pts[(at + 1) % n].1 - pts[at % n].1);
                    // (An arc's lengths are short, a work every few steps: further along too, to find wall between two.)
                    let len = along.0.hypot(along.1).max(1.0);
                    let tries: Vec<f32> = [0.0f32, 0.03, -0.03, 0.06, -0.06].into_iter().chain([12.0f32, -12.0, 18.0, -18.0, 24.0, -24.0].into_iter().filter(|_| arc.is_some()).map(|px| px / len)).collect();
                    posted += tries.iter().any(|&d| game.apply(Command::Move(company, (m.0 + along.0 * d, m.1 + along.1 * d))).is_ok() && game.companies.iter().any(|c| c.id == company && c.wall.is_some())) as u32;
                }
            }
        }
    }
    game.set_stock(Cargo::Food, game.stock(Cargo::Food).max(20_000));
    // (The ways mapped with the wall standing; the bowmen up.)
    for _ in 0..FAR_REFRESH_TICKS + FAR_INSTALL_DELAY + 900 {
        game.tick();
    }
    let count = |kind: Kind| game.buildings.iter().flatten().filter(|b| b.built && b.kind() == kind).count();
    println!("the fortress: {} people, {} houses, the town reaching {reach:.0} px; a wall of {} points out to {far:.0} px, {} gatehouses, {} cannon towers, {} towers, {} ballistas, {} thunder mortars; {} soldiers, {} up on the wall ({posted} companies sent)", game.pop, count(Kind::House), pts.len(), game.lines[line as usize].as_ref().map_or(0, |l| l.gates.len()), count(Kind::CannonTower), count(Kind::Tower), count(Kind::Ballista), count(Kind::ThunderMortar), game.soldiers.len(), game.soldiers.iter().filter(|s| s.up.is_some()).count());
    Some(War { hall, reach, far, tips, inner, line, before: (game.burnt, game.killed, game.fallen), slain: game.slain, arc })
}

/// A host of the dead risen `out` px from the hall toward `to` (a unit
/// way), facing the town: `ranks` ranks `wide` across, 7 px apart, every
/// ninth armoured, and `giants` giants in a rank behind, 26 px apart. Their
/// ids from `first`; arrayed as the raid `raid` comes.
#[allow(clippy::too_many_arguments)]
pub fn host(game: &mut Game, hall: P, to: P, out: f32, wide: u32, ranks: u32, giants: u32, first: u32, raid: u32) {
    use crate::sim::dead::{DeadKind, Skeleton};
    let at = |along: f32, aside: f32| (hall.0 + to.0 * (out + along) - to.1 * aside, hall.1 + to.1 * (out + along) + to.0 * aside);
    let mut ids = Vec::new();
    for k in 0..wide * ranks {
        let (i, j) = ((k % wide) as f32 - (wide as f32 - 1.0) / 2.0, (k / wide) as f32);
        let p = at(j * 7.0, i * 7.0);
        game.skeletons.push(Skeleton::new(first + k, p.0, p.1, if k % 9 == 4 { DeadKind::Armoured } else { DeadKind::Skeleton }));
        ids.push(first + k);
    }
    let across = (wide * 7 / 26).max(1);
    for k in 0..giants {
        let (i, j) = ((k % across) as f32 - (across.min(giants) as f32 - 1.0) / 2.0, (k / across) as f32);
        let p = at(ranks as f32 * 7.0 + 30.0 + j * 26.0, i * 26.0);
        game.skeletons.push(Skeleton::new(first + wide * ranks + k, p.0, p.1, DeadKind::Giant));
        ids.push(first + wide * ranks + k);
    }
    game.array_raid(raid, &ids);
}

/// The dead by kind: (all, giants).
pub fn dead(game: &Game) -> (usize, usize) {
    let host = || game.skeletons.iter().filter(|s| s.id >= HOST);
    (host().count(), host().filter(|s| s.kind == crate::sim::dead::DeadKind::Giant).count())
}

/// The hosts' ids are from here up (the map's own dead, asleep in their
/// lairs round a town that grew, are not the battle's).
const HOST: u32 = 100_000;

/// What a battle has cost the town: the wall's sections, gatehouses and
/// towers standing, buildings burnt, villagers killed, soldiers fallen.
/// How many of the dead are inside the wall: within its points, each drawn
/// 24 px in towards the hall (one on the wall itself is not inside yet).
pub fn within(game: &Game, war: &War) -> usize {
    let pull = |p: P| {
        let (dx, dy) = (war.hall.0 - p.0, war.hall.1 - p.1);
        let d = dx.hypot(dy).max(1.0);
        (p.0 + dx / d * 24.0, p.1 + dy / d * 24.0)
    };
    if war.arc.is_some() {
        // (Behind an arc: nearer the hall than its wall, whichever way round.)
        return game.skeletons.iter().filter(|s| (s.x - war.hall.0).hypot(s.y - war.hall.1) < war.far - 30.0).count();
    }
    let ring: Vec<P> = if war.inner.is_empty() { war.tips.iter().map(|&p| pull(p)).collect() } else { war.tips.iter().zip(&war.inner).flat_map(|(&a, &b)| [pull(a), pull(b)]).collect() };
    let inside = |x: f32, y: f32| {
        let mut odd = false;
        for (k, &(ax, ay)) in ring.iter().enumerate() {
            let (bx, by) = ring[(k + 1) % ring.len()];
            if (ay > y) != (by > y) && x < ax + (bx - ax) * (y - ay) / (by - ay) {
                odd = !odd;
            }
        }
        odd
    };
    game.skeletons.iter().filter(|s| inside(s.x, s.y)).count()
}

pub fn harm(game: &Game, war: &War) -> (usize, u32, u32, u32) {
    let standing = game.lines[war.line as usize].as_ref().map_or(0, |l| l.sections.iter().chain(&l.gates).chain(&l.towers).filter(|&&i| game.buildings.get(i as usize).is_some_and(|b| b.is_some())).count());
    (standing, game.burnt - war.before.0, game.killed - war.before.1, game.fallen - war.before.2)
}

/// A battle of the war films: the fortress, and the hosts that come at
/// it - each the way it comes from (a unit way from the hall), how far out
/// beyond the wall's tips it rises, how wide, how many ranks, how many giants.
pub struct Battle {
    /// Its town the one that grew by itself (`promo::town`), not a
    /// ready-made one.
    pub grown: bool,
    pub works: Works,
    pub hosts: Vec<(P, f32, u32, u32, u32)>,
}

/// The battles by name. `AF_HOUSES`, `AF_TIPS`, `AF_DEEP`, `AF_WORKS`,
/// `AF_COMPANIES`, `AF_MORTARS`, `AF_WIDE`, `AF_RANKS`, `AF_GIANTS`,
/// `AF_OUT` and `AF_SIDES` set one's figures otherwise, to try it
/// (`--scenario war`); of the town that grew, `AF_ARC` and `AF_GLACIS` too
/// (and `AF_FROM`, `AF_EVE`: `Works::arc`, `eve`).
pub fn battle(name: &str) -> Option<Battle> {
    let env = |key: &str, or: u32| std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let (east, south, west, north) = ((1.0f32, 0.0f32), (0.0f32, 1.0f32), (-1.0f32, 0.0f32), (0.0f32, -1.0f32));
    // (houses, tips, deep, works, companies, mortars; wide, ranks, giants, out beyond the wall, sides)
    let (houses, tips, deep, works, companies, mortars, wide, ranks, giants, out, sides) = match name {
        // A star with a moat and stakes, the dead from the east.
        "star" => (100, 6, 260, 9, 3, 6, 160, 12, 12, 500, 1),
        // The town that grew by itself, an arc of wall before it with a moat and stakes.
        // (One work to a length: its lengths are short, and stairs and bowmen want wall between.)
        "town" => (0, 0, 0, 1, 2, 3, 160, 14, 20, 500, 1),
        // Giants above all: a hundred of them behind a thin screen.
        "giants" => (100, 6, 260, 9, 3, 6, 60, 4, 100, 500, 1),
        _ => return None,
    };
    let (houses, tips, deep, works, companies, mortars) = (env("AF_HOUSES", houses), env("AF_TIPS", tips), env("AF_DEEP", deep), env("AF_WORKS", works), env("AF_COMPANIES", companies), env("AF_MORTARS", mortars));
    let (wide, ranks, giants, out, sides) = (env("AF_WIDE", wide), env("AF_RANKS", ranks), env("AF_GIANTS", giants), env("AF_OUT", out), env("AF_SIDES", sides));
    let grown = name == "town";
    let works = Works { houses, tips, deep: deep as f32, moat: true, stakes: true, works, companies, bows: 60, mortars, glacis: if grown { env("AF_GLACIS", 350) as f32 } else { out as f32 + 300.0 }, arc: if grown { env("AF_ARC", 100) as f32 } else { 0.0 } };
    let hosts = [east, south, west, north].into_iter().take(sides as usize).map(|to| (to, out as f32, wide, ranks, giants)).collect();
    Some(Battle { grown, works, hosts })
}

/// The town that grew by itself on its eve, the morning of its day 19,
/// saved. (`AF_EVE=FILE`: read from there, written there once made - to
/// try a battle again without the nineteen days before it.)
pub fn eve() -> Vec<u8> {
    let kept = std::env::var("AF_EVE").ok();
    if let Some(bytes) = kept.as_ref().and_then(|p| std::fs::read(p).ok()) {
        return bytes;
    }
    let (mut session, _) = promo::town();
    promo::until(&mut session.game, 19, 0.30);
    let bytes = crate::save::encode(&session);
    if let Some(p) = kept {
        let _ = std::fs::write(p, &bytes);
    }
    bytes
}

impl Battle {
    /// The fortress made and the hosts risen.
    pub fn begin(&self) -> Option<(Box<Session>, War)> {
        let (mut session, war) = if self.grown { walled(&eve(), self.works)? } else { fortress(self.works)? };
        self.rise(&mut session.game, &war);
        Some((session, war))
    }

    /// The hosts risen before the fortress (on the clear morning `fortress` left it at).
    pub fn rise(&self, game: &mut Game, war: &War) {
        for (k, &(to, out, wide, ranks, giants)) in self.hosts.iter().enumerate() {
            // (Before an arc: the way its middle lies.)
            let to = war.arc.unwrap_or(to);
            host(game, war.hall, to, war.far + out, wide, ranks, giants, HOST + k as u32 * 20_000, 99 + k as u32);
        }
    }
}

/// `--scenario war` (`AF_BATTLE`: star, giants, town): a battle of the war
/// films run with no window, to see that the town wins it before it is
/// filmed - every 200 ticks the dead and the giants left, the soldiers,
/// and what the town has lost; `--ticks` long (6,000). The towers' stores
/// are kept full (`Game::fill_tower_ammo`), as the film keeps them.
pub fn tune(args: &crate::headless::Args) {
    let name = std::env::var("AF_BATTLE").unwrap_or_else(|_| "star".into());
    let Some((mut session, war)) = battle(&name).and_then(|b| b.begin()) else { return println!("no such battle, or no room for its fortress: {name}") };
    let game = &mut session.game;
    let (whole, t0) = (harm(game, &war).0, std::time::Instant::now());
    println!("{name}: {} of the dead, {} giants; the wall {whole} parts; before it {} burnt, {} killed, {} fallen", dead(game).0, dead(game).1, war.before.0, war.before.1, war.before.2);
    if std::env::var("AF_SHOTS").is_ok() {
        // (The town and its wall from afar, a pixel to four of the world's; and the wall's middle.)
        let to = war.arc.unwrap_or((1.0, 0.0));
        for (name, cam) in [("war_town.png", Camera { x: war.hall.0, y: war.hall.1, zoom: 4 }), ("war_wall.png", Camera { x: war.hall.0 + to.0 * war.far, y: war.hall.1 + to.1 * war.far, zoom: 2 })] {
            let mut frame = Frame::new(960, 540);
            crate::render::Renderer::new().render(game, &cam, &mut frame, 0.0);
            save_png(&frame, &Path::new(&args.out).join(name), 1);
        }
    }
    for tick in 0..if args.ticks > 0 { args.ticks } else { 6000 } {
        if tick % 100 == 0 {
            game.fill_tower_ammo();
        }
        game.tick();
        if tick % 200 == 199 {
            let ((all, giants), (standing, burnt, killed, fallen)) = (dead(game), harm(game, &war));
            let near = game.skeletons.iter().filter(|s| s.id >= HOST).map(|s| (s.x - war.hall.0).hypot(s.y - war.hall.1)).fold(f32::MAX, f32::min);
            println!("  {:>5}: {all:>5} dead, {giants:>3} giants, the nearest {near:>5.0} px from the hall; {} soldiers, {fallen} fallen; the wall {standing} of {whole}, {burnt} burnt, {killed} killed, {} of the dead inside; {} slain; {:.1} ms a tick", tick + 1, game.soldiers.len(), within(game, &war), game.slain - war.slain, t0.elapsed().as_secs_f64() * 1000.0 / (tick + 1) as f64);
            // (`AF_SHOTS=1`: a picture of the middle of the dead every 400 ticks, a pixel to two of the world's.)
            if std::env::var("AF_SHOTS").is_ok() && tick % 400 == 399 && all > 0 {
                let (x, y) = game.skeletons.iter().filter(|s| s.id >= HOST).fold((0.0, 0.0), |a, s| (a.0 + s.x / all as f32, a.1 + s.y / all as f32));
                let mut frame = Frame::new(960, 540);
                crate::render::Renderer::new().render(game, &Camera { x, y, zoom: 2 }, &mut frame, 0.0);
                save_png(&frame, &Path::new(&args.out).join(format!("war_{:04}.png", tick + 1)), 1);
            }
            if all == 0 {
                break;
            }
        }
    }
}

/// The films and sets of pictures by name.
fn run(name: &str, stage: &mut Stage) -> std::io::Result<()> {
    match name {
        "check" => check(stage),
        "raiders" => raiders(stage),
        "parts" => parts(stage),
        "promo" => stills(stage, true, true),
        "promo-town" => stills(stage, true, false),
        "promo-war" => stills(stage, false, true),
        "war-star" => war(stage, "war-star", "star", "The dead are coming", (2.0, 1.0, 1.0)),
        "war-giants" => war(stage, "war-giants", "giants", "A hundred giants", (1.0, 1.0, 1.5)),
        "loop-dusk" => dusk(stage),
        "war-town" => war(stage, "war-town", "town", "The dead are coming", (1.5, 1.0, 1.0)),
        _ => Err(std::io::Error::other("no such film (check, raiders, parts, promo, promo-town, promo-war, war-star, war-giants, war-town, loop-dusk)")),
    }
}

/// Raiders at the nearest view (the owner, 2026-12-16): twenty, half their
/// horses in horse armour, formed up on open grass, then charging through
/// 120 skeletons and wheeling about - a picture before, in the charge, and
/// as they turn, and the charge from afar (`raiders-*.png`).
fn raiders(stage: &mut Stage) -> std::io::Result<()> {
    use crate::sim::building::{Kind, Pose};
    use crate::sim::dead::{DeadKind, Skeleton};
    use crate::sim::war::{Arm, Order};
    use crate::sim::Command;
    let mut game = Game::with_world(crate::world::World::blank(2048), 5);
    (game.autonomy, game.locks_off, game.camping) = (false, true, false);
    let pose = |kind, x, y, dy| Pose { mirror: false, span: 0, kind, x, y, dx: 0.0, dy };
    let none = |_| std::io::Error::other("no raiders");
    game.place_built(pose(Kind::TownHall, 1000.5, 1024.5, 1.0)).map_err(none)?;
    game.debug.instant_garrison = true;
    let g = game.place_built(pose(Kind::Garrison, 920.5, 1124.5, -1.0)).map_err(none)?;
    let c = game.apply(Command::Hire(g, 20, Arm::Raider)).and_then(|_| game.companies.last().map(|c| c.id).ok_or("")).map_err(none)?;
    for s in game.soldiers.iter_mut().filter(|s| s.id % 2 == 0) {
        s.barding = false;
    }
    game.apply(Command::Form(c, (1200.0, 1024.0), (1.0, 0.0), 10)).map_err(none)?;
    promo::until(&mut game, 1, 0.45);
    game.apply(Command::Order(c, Order::Attack)).map_err(none)?;
    let at = |game: &Game| game.company(c).map_or((1200.0, 1024.0), |co| co.anchor);
    let mut session = Box::new(Session::with_game(game, Camera { x: 1200.0, y: 1024.0, zoom: 1 }));
    stage.picture(&mut session, (1230.0, 1024.0), Zoom::Close, "raiders-ready")?;
    for k in 0..120 {
        let (x, y) = (1290.0 + (k / 12) as f32 * 6.0, 990.0 + (k % 12) as f32 * 6.0);
        session.game.skeletons.push(Skeleton::new(20_000 + k, x, y, DeadKind::Skeleton));
    }
    let charging = |game: &Game| game.company(c).is_some_and(|co| co.charge.is_some());
    let mut ticks = 0;
    while !charging(&session.game) && ticks < 600 {
        session.game.tick();
        ticks += 1;
    }
    for _ in 0..12 {
        session.game.tick();
    }
    let view = at(&session.game);
    stage.picture(&mut session, view, Zoom::Close, "raiders-charge")?;
    stage.picture(&mut session, view, Zoom::Out(1), "raiders-far")?;
    while charging(&session.game) && ticks < 1200 {
        session.game.tick();
        ticks += 1;
    }
    for _ in 0..20 {
        session.game.tick();
    }
    let view = at(&session.game);
    stage.picture(&mut session, view, Zoom::Close, "raiders-turn")
}

/// A look at the filming itself: the promotion town on its fifth day close
/// and from afar, walled and come at, in two pictures and three seconds of
/// film (`check-*.png`, `check-silent.mp4`).
fn check(stage: &mut Stage) -> std::io::Result<()> {
    let (session, hall) = promo::town();
    let mut session = Box::new(session);
    promo::until(&mut session.game, 5, 0.45);
    stage.picture(&mut session, hall, Zoom::Close, "check-close")?;
    stage.picture(&mut session, hall, Zoom::Out(1), "check-1")?;
    stage.picture(&mut session, hall, Zoom::Out(2), "check-2")?;
    let fort = promo::fortify(&mut session.game, hall).ok_or_else(|| std::io::Error::other("no wall could be laid"))?;
    promo::until(&mut session.game, 6, 0.30);
    promo::man(&mut session.game, &fort);
    promo::until(&mut session.game, 6, 0.40);
    let first = promo::raise(&mut session.game, &fort, 0);
    for _ in 0..300 {
        session.game.tick();
    }
    let at = promo::fight_view(&session.game, &fort, first);
    stage.picture(&mut session, at, Zoom::Close, "check-fight")?;
    let mut film = Film::new(stage, "check", secs(3.0))?;
    film.shot(stage, "fight", &mut session, secs(3.0), 2.0, Zoom::Close, |g, _| promo::fight_view(g, &fort, first), &caption("The dead are coming"), (true, true))?;
    film.end(stage)
}

/// The dusk attack, for the loop behind the website's top (`--film
/// loop-dusk`; the owner, 2026-12-11, of the loop of the pixel trailer's
/// dusk attack: "remake somehting similar again with the new textures"):
/// the battle `town` of the town film - the town that grew by itself
/// behind its arc of wall - begun in the afternoon, so that its killing
/// falls in the evening's last light: seven seconds close on the dead
/// before the wall, not darkened at its ends. Victory only, which the pixel
/// loop was not (its dead got in and the town burnt): what the town lost
/// is printed, to throw the take away by.
///
/// (The evening's light, looked at in pictures 2026-12-11: day till 0.84
/// of the day, dusk to 0.89, then night too dark to see the dead in. The
/// battle's killing is at its height from its tick 1,140 to 1,560: so the
/// host rises at 0.662 of the day (at 0.677 the last second is too dark,
/// and that battle lost a part of the wall). Tried first on the pixel trailer's own
/// wall by the houses east of the river, with twelve cannon towers: the
/// dead cross pale rock there and are hardly seen, and 56 of 406 got round
/// the wall's ends.)
fn dusk(stage: &mut Stage) -> std::io::Result<()> {
    let none = || std::io::Error::other("no such battle, or no room for its wall");
    let env = |key: &str, or: f32| std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(or);
    let battle = battle("town").ok_or_else(none)?;
    let (mut session, mut war) = walled(&eve(), battle.works).ok_or_else(none)?;
    let game = &mut session.game;
    promo::until(game, game.clock.day(), env("AF_DUSK", 0.662));
    (war.before, war.slain) = ((game.burnt, game.killed, game.fallen), game.slain);
    let (whole, hall, to) = (harm(game, &war).0, war.hall, war.arc.unwrap_or((1.0, 0.0)));
    battle.rise(game, &war);
    let (near, over) = (secs(5.5), secs(2.5));
    let mut film = Film::new(stage, "loop-dusk", near + over)?;
    (film.battle, film.bare, film.shake) = (Some(0), true, env("AF_SHAKE", 5.0));
    film.run(&mut session.game, env("AF_FROM_TICK", 840.0) as u32);
    // Near (the owner, 2026-12-11: "i like the shaky action filled video
    // ... it feals caotir, can still be done with this wall, with higer zoom
    // and panning camera, some over view sho to finish it of"): the view
    // goes in from before the stakes (the owner, of a start among the
    // host: "slightly more right so the wall is more visible and enemies
    // run more into frame") to them and then along the wall,
    // shaken by the cannon; `tools/film.sh` keeps the middle half of it, 480
    // px across - nearer than the window draws. Then the whole killing
    // ground, 960 px across. The battle at 1.8 of its pace while near: the
    // pixel loop's view hardly moved (measured 2026-12-11) - its unrest
    // was the battle at twice its pace.
    let (mid, along) = ((hall.0 + to.0 * war.far, hall.1 + to.1 * war.far), (-to.1, to.0));
    // (Where along the wall the dead stand: the middle of those within 300 px of it.)
    let close: Vec<f32> = session.game.skeletons.iter().filter(|s| s.id >= HOST && (s.x - mid.0) * to.0 + (s.y - mid.1) * to.1 < 300.0).map(|s| (s.x - mid.0) * along.0 + (s.y - mid.1) * along.1).collect();
    let c0 = close.iter().sum::<f32>() / close.len().max(1) as f32;
    let at = |out: f32, aside: f32| (mid.0 + to.0 * out + along.0 * (c0 + aside), mid.1 + to.1 * out + along.1 * (c0 + aside));
    let mut inside = within(&session.game, &war);
    let (out0, go_in, side0, side) = (env("AF_OUT0", 150.0), env("AF_IN", 90.0), env("AF_SIDE0", 30.0), env("AF_SIDE", 60.0));
    film.shot(stage, "near", &mut session, near, env("AF_PACE", 1.8), Zoom::Close, |_, t| {
        let e = t * t * (3.0 - 2.0 * t);
        at(out0 - go_in * (e / 0.6).min(1.0), side0 + side * e)
    }, &[], (true, true))?;
    inside = inside.max(within(&session.game, &war));
    film.shake *= 0.6;
    let whole_view = at(130.0, 0.0);
    film.shot(stage, "over", &mut session, over, 0.8, Zoom::Close, |_, _| whole_view, &[], (true, true))?;
    while dead(&session.game).0 > 0 && film.battle.is_some_and(|n| n < 8000) {
        film.run(&mut session.game, film.battle.map_or(0, |n| n + 100));
        inside = inside.max(within(&session.game, &war));
    }
    film.end(stage)?;
    let ((left, _), (standing, burnt, killed, fallen)) = (dead(&session.game), harm(&session.game, &war));
    println!("loop-dusk: {} slain, {left} of the dead left; {fallen} soldiers fallen, the wall {standing} of {whole}, {burnt} burnt, {killed} killed, at most {inside} of the dead inside{}", session.game.slain - war.slain, if standing < whole || burnt > 0 || killed > 0 || left > 0 || inside > 0 { " - NOT A VICTORY: THROW THE TAKE AWAY" } else { "" });
    Ok(())
}

/// A look at what the war films are made of: the star fortress whole and a
/// tip of it close, then its host before it and the fight a while on.
fn parts(stage: &mut Stage) -> std::io::Result<()> {
    let none = || std::io::Error::other("no room for the fortress");
    let (mut session, war) = battle("star").and_then(|b| b.begin()).ok_or_else(none)?;
    let tip = war.tips[war.tips.len() / 4];
    stage.picture(&mut session, war.hall, Zoom::Out(2), "parts-whole")?;
    stage.picture(&mut session, war.hall, Zoom::Out(1), "parts-town")?;
    stage.picture(&mut session, tip, Zoom::Close, "parts-tip")?;
    stage.picture(&mut session, (tip.0 + 300.0, tip.1), Zoom::Out(1), "parts-host")?;
    for step in 1..=4 {
        for tick in 0..300 {
            if tick % 100 == 0 {
                session.game.fill_tower_ammo();
            }
            session.game.tick();
        }
        let ((all, giants), lost) = (dead(&session.game), harm(&session.game, &war));
        println!("{} ticks: {all} dead, {giants} giants; {lost:?}", step * 300);
        stage.picture(&mut session, (tip.0 + 150.0, tip.1), Zoom::Out(1), ["parts-fight-1", "parts-fight-2", "parts-fight-3", "parts-fight-4"][step - 1])?;
        stage.picture(&mut session, (tip.0 + 60.0, tip.1), Zoom::Close, ["parts-close-1", "parts-close-2", "parts-close-3", "parts-close-4"][step - 1])?;
    }
    Ok(())
}

/// The promotion pictures, painted (`--film promo`): `promo`'s set as the
/// game looks with the painting on, each 1920 x 1080 - the same town of the
/// villagers' own through its first year (`promo::YEAR`), walled and
/// manned, in winter, the game with its interface (`play`), the picture
/// shown where the site is linked (`card`, 1200 x 628), the title's town
/// (`title`). Of the dead, only victory (the owner, 2026-11-30: "only
/// slaughter, only victory is allowed"): the war films' fortress
/// (`fortress`, whole and close) and its two battles, a row of pictures of
/// each to choose from (`star-NNNN`, `giants-NNNN`, each also `-close`) and
/// the field after (`-field`). The maps are `promo`'s still: the game's map.
fn stills(stage: &mut Stage, town: bool, war: bool) -> std::io::Result<()> {
    if town {
        town_stills(stage)?;
    }
    if war {
        war_stills(stage)?;
    }
    Ok(())
}

fn town_stills(stage: &mut Stage) -> std::io::Result<()> {
    use promo::Of;
    // (`promo`'s views were of a frame 480 px across: its 1 and 2 are both
    // the nearest the painted world shows, 960 px; its valley from twice as far.)
    let far = |zoom: i32| if zoom <= 2 { Zoom::Close } else { Zoom::Out(2) };
    let moments = |stage: &mut Stage, session: &mut Box<Session>, hall: P, list: &[promo::Moment]| -> std::io::Result<()> {
        // (`first-days` is `grow-1`'s view at this size: left out.)
        for &(day, frac, name, of, zoom) in list.iter().filter(|m| m.2 != "first-days") {
            promo::until(&mut session.game, day, frac);
            let at = promo::spot(&session.game, of, hall);
            stage.picture(session, at, far(zoom), name)?;
            println!("{name}: day {} {:.2}, {} villagers", session.game.clock.day(), session.game.clock.day_frac(), session.game.villagers());
        }
        Ok(())
    };
    let other = |e: String| std::io::Error::other(e);
    // The title's town, a minute into its evening.
    let mut scene = crate::scene::Scene::new(false);
    for _ in 0..60 * 30 {
        scene.step(1.0 / 30.0);
    }
    let at = (scene.cam.x, scene.cam.y);
    let mut title = Box::new(Session::with_game(scene.game, scene.cam));
    stage.picture(&mut title, at, Zoom::Close, "title")?;
    drop(title);
    // The town through its year.
    let (session, hall) = promo::town();
    let mut session = Box::new(session);
    moments(stage, &mut session, hall, &promo::YEAR)?;
    // The card: the town in autumn, darkened, the name over it.
    let wide = stage.still(&mut session, hall, Zoom::Out(1), false)?;
    let mut card = Frame::new(1200, 628);
    for y in 0..card.h {
        for x in 0..card.w {
            // (1,920 across onto 1,200: the four pixels round each point.)
            let (sx, sy) = (x * 8 / 5, (y + 23) * 8 / 5);
            let sum = [(0, 0), (1, 0), (0, 1), (1, 1)].iter().fold([0u32; 3], |a, &(dx, dy)| {
                let p = wide.px[(sy + dy).min(H - 1) * W + (sx + dx).min(W - 1)];
                [a[0] + p[0] as u32, a[1] + p[1] as u32, a[2] + p[2] as u32]
            });
            card.px[y * card.w + x] = [(sum[0] * 11 / 80) as u8, (sum[1] * 11 / 80) as u8, (sum[2] * 11 / 80) as u8, 255];
        }
    }
    promo::words(&mut card, "Ashenfort", 190, 4, GOLD, 255);
    promo::words(&mut card, "The end of the world, and a town", 370, 2, PAPER, 255);
    stage.write(&card, "card")?;
    // The eve: the town kept as it is; one of it walled and manned, one
    // walled with cannon towers and come at, one shown as it is played.
    promo::until(&mut session.game, 19, 0.30);
    let eve = crate::save::encode(&session);
    let mut walled = Box::new(crate::save::decode(&eve).map_err(other)?);
    if let Some(fort) = promo::fortify(&mut walled.game, hall) {
        promo::until(&mut walled.game, 20, 0.30);
        promo::man(&mut walled.game, &fort);
        promo::until(&mut walled.game, 21, 0.36);
        stage.picture(&mut walled, fort.mid, Zoom::Out(1), "wall")?;
        stage.picture(&mut walled, (fort.mid.0 - 40.0, fort.mid.1), Zoom::Close, "wall-close")?;
    }
    drop(walled);
    let mut shown = Box::new(crate::save::decode(&eve).map_err(other)?);
    let at = promo::spot(&shown.game, Of::Homes, hall);
    stage.played(&mut shown, at, Zoom::Close, "play")?;
    drop(shown);
    moments(stage, &mut session, hall, &promo::WINTER)?;
    Ok(())
}

fn war_stills(stage: &mut Stage) -> std::io::Result<()> {
    // The war: a fortress made by itself, a star with its moat and stakes
    // (`fortress`), whole and close; then its battle (`battle`), a picture
    // every 200 ticks from the 400th from where the dead are thickest, and the field after;
    // and the giants' battle the same (`AF_BATTLE`: that one alone).
    let only = std::env::var("AF_BATTLE").ok();
    for name in ["star", "giants"].into_iter().filter(|n| only.as_deref().is_none_or(|o| o == *n)) {
        let Some(battle) = battle(name) else { continue };
        let Some((mut session, war)) = fortress(battle.works) else { continue };
        if name == "star" {
            stage.picture(&mut session, war.hall, Zoom::Out(2), "fortress")?;
            stage.picture(&mut session, (war.tips[0].0, war.tips[0].1 + 120.0), Zoom::Close, "fortress-tip")?;
            stage.picture(&mut session, ((war.inner[1].0 + war.hall.0) / 2.0 + 150.0, (war.inner[1].1 + war.hall.1) / 2.0), Zoom::Out(1), "fortress-east")?;
        }
        battle.rise(&mut session.game, &war);
        let whole = harm(&session.game, &war).0;
        let mut last = war.hall;
        for tick in 1..=4000 {
            if tick % 100 == 0 {
                session.game.fill_tower_ammo();
            }
            session.game.tick();
            let (all, giants) = dead(&session.game);
            if tick % 200 == 0 && tick >= 400 && all > 0 {
                last = session.game.skeletons.iter().filter(|s| s.id >= HOST).fold((0.0, 0.0), |a, s| (a.0 + s.x / all as f32, a.1 + s.y / all as f32));
                stage.picture(&mut session, last, Zoom::Out(1), &format!("{name}-{tick:04}"))?;
                // (Close: on the one of them nearest the town.)
                let front = session.game.skeletons.iter().filter(|s| s.id >= HOST).min_by(|a, b| (a.x - war.hall.0).hypot(a.y - war.hall.1).total_cmp(&(b.x - war.hall.0).hypot(b.y - war.hall.1))).map_or(last, |s| (s.x + 120.0, s.y));
                stage.picture(&mut session, front, Zoom::Close, &format!("{name}-{tick:04}-close"))?;
                let (standing, burnt, killed, fallen) = harm(&session.game, &war);
                println!("{name}-{tick:04}: {all} of the dead, {giants} giants, {} slain; {fallen} soldiers fallen, the wall {standing} of {whole}, {burnt} burnt, {killed} killed, {} of the dead inside", session.game.slain - war.slain, within(&session.game, &war));
            }
            if all == 0 {
                break;
            }
        }
        stage.picture(&mut session, last, Zoom::Out(1), &format!("{name}-field"))?;
    }
    Ok(())
}

/// A war film (`war-star`, `war-giants`): the fortress of the battle
/// `fight` from afar and along its wall, its host on the march (`coming`
/// over it), the killing ground from afar and close, the field after, and
/// the fortress whole again with the site's address - about 35 s. Victory
/// only: what the town lost is printed at the end, to throw the take away by.
/// A war film: `fight` the battle, `coming` the words over the host, `pace`
/// the game's ticks a frame in the three shots of the fight (from afar, close,
/// the giants), so each shows its battle at its height.
fn war(stage: &mut Stage, name: &'static str, fight: &str, coming: &'static str, pace: (f32, f32, f32)) -> std::io::Result<()> {
    let none = || std::io::Error::other("no such battle, or no room for its fortress");
    let battle = battle(fight).ok_or_else(none)?;
    let (wide, wall, march, far, close, giants, field, end) = if battle.grown { (secs(4.0), secs(4.0), secs(3.5), secs(5.0), secs(7.0), secs(4.5), secs(3.5), secs(5.5)) } else { (secs(4.5), secs(4.5), secs(4.0), secs(5.0), secs(7.0), secs(5.0), secs(3.5), secs(5.5)) };
    const DISSOLVE: u32 = secs(1.5);
    // (Of the town that grew, four looks first: the day and its hour, from how far, the shot's name and length.)
    let looks = [(2, 0.46, Zoom::Close, "town", secs(4.0)), (5, 0.46, Zoom::Close, "grow-2", secs(2.0)), (10, 0.50, Zoom::Out(1), "grow-3", secs(2.0)), (18, 0.50, Zoom::Out(1), "grow-4", secs(2.5))];
    let grow: u32 = if battle.grown { looks.iter().map(|l| l.4).sum() } else { 0 };
    let mut film = Film::new(stage, name, grow + wide + wall + march + far + close + giants + field + end - DISSOLVE)?;
    let title = [("Ashenfort", 270, 8, GOLD), ("The end of the world, and a town", 560, 3, PAPER)];
    let (mut session, war) = if battle.grown {
        // 0. The town from its first days, the villagers building it; then
        // the same town on its eve, walled (`walled`).
        let (town, hall) = promo::town();
        let mut town = Box::new(town);
        let loose = caption("Let the villagers loose");
        for (k, &(day, frac, zoom, shot, frames)) in looks.iter().enumerate() {
            promo::until(&mut town.game, day, frac);
            let lines: &[Line] = if k == 0 { &title } else { &loose };
            film.shot(stage, shot, &mut town, frames, 3.0, zoom, |_, _| hall, lines, (k < 2, k == 0 || k == 3))?;
        }
        promo::until(&mut town.game, 19, 0.30);
        let eve = crate::save::encode(&town);
        drop(town);
        walled(&eve, battle.works).ok_or_else(none)?
    } else {
        fortress(battle.works).ok_or_else(none)?
    };
    let (whole, hall) = (harm(&session.game, &war).0, war.hall);
    // (Where the dead come from: before an arc, its middle.)
    let east = war.arc.unwrap_or((1.0, 0.0));
    let before = (hall.0 + east.0 * war.far * 0.5, hall.1 + east.1 * war.far * 0.5);
    // The host rises as the film begins, so the battle filmed is tick for
    // tick the one `--scenario war` tried (the same ticks run before the
    // host rose, and some of the dead got over the wall).
    battle.rise(&mut session.game, &war);
    film.battle = Some(0);
    // 1. The fortress whole, the view drifting east, the dead coming on at
    // its edge; then along its wall by the east's northern tip.
    // (Of the town that grew: the town and its arc of wall, the dead far
    // out before it; then along the arc's middle.)
    let (a, b) = if battle.grown {
        film.shot(stage, "walled", &mut session, wide, 1.0, Zoom::Out(1), |_, _| before, &caption("You hold the wall"), (true, true))?;
        (war.tips[war.tips.len() / 2 - 2], war.tips[war.tips.len() / 2 + 1])
    } else {
        film.shot(stage, "fortress", &mut session, wide, 1.0, Zoom::Out(2), |_, t| (hall.0 - 150.0 + 300.0 * t, hall.1), &title, (true, true))?;
        (war.tips[1], war.inner[1])
    };
    film.shot(stage, "wall", &mut session, wall, 1.0, Zoom::Close, |_, t| (a.0 + (b.0 - a.0) * (0.15 + 0.6 * t) + east.0 * 60.0, a.1 + (b.1 - a.1) * (0.15 + 0.6 * t) + east.1 * 60.0), &caption("Moats, stakes and black powder"), (true, true))?;
    // 2. The host on its way, close: its ranks, its giants behind.
    // (Of the dead on one side of the town - `d` the way out to it - their
    // middle, or that of their giants while any stand; and the one of them
    // nearest the hall: where the fight is.)
    let many = battle.hosts.len() > 1;
    let north = (0.0, -1.0);
    let on = move |x: f32, y: f32, d: P| (x - hall.0) * d.0 + (y - hall.1) * d.1 > 0.7 * (x - hall.0).hypot(y - hall.1);
    let middle = |g: &Game, giants: bool, d: P| {
        let of = |giants: bool| {
            let those = || g.skeletons.iter().filter(|s| s.id >= HOST).filter(move |s| on(s.x, s.y, d) && (!giants || s.kind == crate::sim::dead::DeadKind::Giant));
            let n = those().count() as f32;
            (n > 0.0).then(|| those().fold((0.0, 0.0), |a, s| (a.0 + s.x / n, a.1 + s.y / n)))
        };
        of(giants).or_else(|| of(false)).unwrap_or((hall.0 + d.0 * war.far, hall.1 + d.1 * war.far))
    };
    let front = |g: &Game, d: P, out: f32| {
        let near = g.skeletons.iter().filter(|s| s.id >= HOST).filter(|s| on(s.x, s.y, d)).min_by(|a, b| (a.x - hall.0).hypot(a.y - hall.1).total_cmp(&(b.x - hall.0).hypot(b.y - hall.1)));
        near.map_or((hall.0 + d.0 * war.far, hall.1 + d.1 * war.far), |s| (s.x + d.0 * out, s.y + d.1 * out))
    };
    film.shot(stage, "march", &mut session, march, 1.0, Zoom::Close, |g, _| middle(g, false, east), &caption(coming), (true, true))?;
    // 3. The killing ground: from afar (the star's tips on either side; the
    // whole star when the dead come from every side); close on those nearest
    // the wall; then the giants (those to the north, when the dead come from every side).
    // (Before an arc: its middle and the ground before it.)
    let at = if battle.grown { (hall.0 + east.0 * (war.far + 200.0), hall.1 + east.1 * (war.far + 200.0)) } else { front(&session.game, east, 250.0) };
    if many {
        film.shot(stage, "far", &mut session, far, pace.0, Zoom::Out(2), |_, _| hall, &[], (true, true))?;
    } else {
        film.shot(stage, "far", &mut session, far, pace.0, Zoom::Out(1), |_, _| at, &[], (true, true))?;
    }
    let at = front(&session.game, east, 150.0);
    film.shot(stage, "slaughter", &mut session, close, pace.1, Zoom::Close, |_, _| at, &[], (true, true))?;
    let mut inside = within(&session.game, &war);
    let third = if many { north } else { east };
    film.shot(stage, "giants", &mut session, giants, pace.2, Zoom::Close, |g, _| middle(g, true, third), &[], (true, true))?;
    inside = inside.max(within(&session.game, &war));
    // 4. The field after, and the fortress whole: nothing of it lost.
    while dead(&session.game).0 > 0 && film.battle.is_some_and(|n| n < 8000) {
        film.run(&mut session.game, film.battle.map_or(0, |n| n + 100));
        inside = inside.max(within(&session.game, &war));
    }
    film.hold = DISSOLVE;
    film.shot(stage, "field", &mut session, field, 1.0, Zoom::Close, |_, _| at, &[], (true, true))?;
    let last = if battle.grown { before } else { (hall.0 + 150.0, hall.1) };
    film.shot(stage, "end", &mut session, end, 1.0, if battle.grown { Zoom::Out(1) } else { Zoom::Out(2) }, |_, t| (last.0 - 100.0 * t, last.1), &[("Free. Open source.", 330, 6, GOLD), ("ashenfort.com", 580, 4, PAPER)], (true, false))?;
    let ((left, _), (standing, burnt, killed, fallen)) = (dead(&session.game), harm(&session.game, &war));
    println!("{name}: {} slain, {left} of the dead left; {fallen} soldiers fallen, the wall {standing} of {whole}, {burnt} burnt, {killed} killed, at most {inside} of the dead inside{}", session.game.slain - war.slain, if standing < whole || burnt > 0 || killed > 0 || left > 0 || inside > 0 { " - NOT A VICTORY: THROW THE TAKE AWAY" } else { "" });
    film.end(stage)
}
