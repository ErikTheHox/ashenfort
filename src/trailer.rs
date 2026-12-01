//! The trailer (`--scenario trailer`; `dokumentation/website-plan.md`): the
//! game filming itself. A scripted camera over the real game - the title's
//! town, then the town of the promotion pictures (`promo`) growing, walled,
//! manned and come at by the dead, and in snow - each frame drawn as the
//! window draws it (480 x 270, each pixel 4 across) with a few words over it
//! in the game's letters, and handed straight to `ffmpeg`, which must be
//! installed: `OUT/trailer-silent.mp4`, 1920 x 1080 at 60 frames a second,
//! about 40 s. `OUT/shots.txt` lists the shots (name, start and length in
//! seconds), for `tools/trailer.sh` to lay the game's music under it and cut
//! the short loops the website shows.
//!
//! The game is deterministic, so the same film comes out every time on a
//! build - and another when the game changes: watch it through before it is
//! put on the site.

use crate::headless::Args;
use crate::promo::{self, Of, P};
use crate::render::{Camera, Frame, Renderer};
use crate::sim::Game;
use std::io::Write;
use std::process::{Child, Command, Stdio};

/// The frame the game draws, the film's size (each pixel LARGE across) and
/// its frames a second.
const W: usize = 480;
const H: usize = 270;
const LARGE: usize = 4;
const FPS: u32 = 60;
/// Words come and go over so many frames; the film opens from black over
/// OPEN frames and closes to black over CLOSE.
const WORDS_FADE: u32 = 24;
const OPEN: u32 = 40;
const CLOSE: u32 = 70;

/// A line of words over a shot: the text, its top (in the film's pixels),
/// how many times enlarged, and its colour.
type Line = (&'static str, usize, usize, [u8; 3]);

const GOLD: [u8; 3] = [245, 200, 90];
const PAPER: [u8; 3] = [240, 232, 214];
/// A shot's one line, low on the picture.
const fn caption(text: &'static str) -> [Line; 1] {
    [(text, 900, 3, PAPER)]
}

/// The film being made: `ffmpeg` taking frames, and the shots so far.
struct Film {
    ffmpeg: Child,
    world: Frame,
    large: Frame,
    frames: u32,
    /// The whole film's length in frames, for the close.
    length: u32,
    shots: Vec<(&'static str, u32, u32)>,
    /// The cannon's shots and its shells' bursts on screen: when (in
    /// seconds), which sound (`assets/audio/sfx/NAME.ogg`), how loud (dB)
    /// and where across (-1 left to 1 right) - for `tools/trailer.sh` to
    /// lay under the film (`OUT/sounds.txt`).
    heard: Vec<(f32, &'static str, f32, f32)>,
    /// Frames to hold back at the end of the next shot, and those held: the
    /// next shot dissolves out of them (`shot`).
    hold: u32,
    held: Vec<Vec<[u8; 4]>>,
}

impl Film {
    fn new(out: &str, length: u32) -> std::io::Result<Film> {
        std::fs::create_dir_all(out)?;
        let ffmpeg = Command::new("ffmpeg")
            .args(["-y", "-loglevel", "error", "-f", "rawvideo", "-pix_fmt", "rgba", "-s", &format!("{}x{}", W * LARGE, H * LARGE), "-r", &FPS.to_string(), "-i", "-"])
            .args(["-c:v", "libx264", "-preset", "slow", "-crf", "17", "-pix_fmt", "yuv420p", "-movflags", "+faststart"])
            .arg(std::path::Path::new(out).join("trailer-silent.mp4"))
            .stdin(Stdio::piped())
            .spawn()?;
        Ok(Film { ffmpeg, world: Frame::new(W, H), large: Frame::new(W * LARGE, H * LARGE), frames: 0, length, shots: Vec::new(), heard: Vec::new(), hold: 0, held: Vec::new() })
    }

    /// A shot begins: its name noted, with the frame it starts at.
    fn cut(&mut self, name: &'static str, frames: u32) {
        println!("{:>6.2} s  {name} ({:.1} s)", self.frames as f32 / FPS as f32, frames as f32 / FPS as f32);
        self.shots.push((name, self.frames, frames));
    }

    /// The frame in `world` into the film: enlarged, `lines` over it as
    /// strongly as `shown` (0 to 1), darkened at the film's two ends.
    fn frame(&mut self, lines: &[Line], shown: f32) -> std::io::Result<()> {
        let (lw, lh) = (self.large.w, self.large.h);
        for y in 0..H {
            let row = &mut self.large.px[y * LARGE * lw..(y * LARGE + 1) * lw];
            for x in 0..W {
                row[x * LARGE..(x + 1) * LARGE].fill(self.world.px[y * W + x]);
            }
            for k in 1..LARGE {
                self.large.px.copy_within(y * LARGE * lw..(y * LARGE + 1) * lw, (y * LARGE + k) * lw);
            }
        }
        // (A band of shade behind the words, so they read over any ground.)
        let alpha = (shown.clamp(0.0, 1.0) * 255.0) as u32;
        if alpha > 0 {
            for &(_, top, k, _) in lines {
                // (`promo::words` puts the letters 8 to 32 of its rows down, each `k` deep.)
                self.large.rect_blend(0, (top + 5 * k) as i32, lw as i32, (30 * k) as i32, [12, 10, 10], alpha * 90 / 255);
            }
            for &(text, top, k, color) in lines {
                promo::words(&mut self.large, text, top, k, color, alpha);
            }
        }
        let light = (self.frames as f32 / OPEN as f32).min((self.length.saturating_sub(self.frames + 1)) as f32 / CLOSE as f32).clamp(0.0, 1.0);
        if light < 1.0 {
            let l = (light * 256.0) as u32;
            for p in &mut self.large.px[..lw * lh] {
                *p = [(p[0] as u32 * l / 256) as u8, (p[1] as u32 * l / 256) as u8, (p[2] as u32 * l / 256) as u8, 255];
            }
        }
        self.frames += 1;
        self.ffmpeg.stdin.as_mut().expect("ffmpeg's stdin").write_all(self.large.bytes())
    }

    /// A shot of the game: `frames` of it, the game stepped `pace` ticks a
    /// frame (20 a second is the game's own pace: a third of a tick), the
    /// view where `view` puts it as the shot goes (0 to 1), `lines` over it -
    /// coming in as it begins and going as it ends, or held (`ends`: the
    /// words stay across the cut to or from a shot with the same).
    #[allow(clippy::too_many_arguments)]
    /// With `hold` set, its last so many frames are held back, and the next
    /// shot dissolves out of them over its first: the two overlap (the
    /// owner, 2026-11-30: "fade ... in a smooth sequence over 1.5s", "over
    /// lap them, shorten the video"); its words come in over the second
    /// half of the dissolve.
    fn shot(&mut self, name: &'static str, game: &mut Game, renderer: &mut Renderer, frames: u32, pace: f32, zoom: i32, view: impl Fn(&Game, f32) -> P, lines: &[Line], ends: (bool, bool)) -> std::io::Result<()> {
        let (hold, from) = (std::mem::take(&mut self.hold).min(frames), std::mem::take(&mut self.held));
        self.cut(name, frames - hold);
        let at = view(game, 0.0);
        renderer.warm_up(game, &Camera { x: at.0, y: at.1, zoom }, &self.world);
        let mut owed = 0.0f32;
        game.sounds.clear();
        for k in 0..frames {
            owed += pace;
            while owed >= 1.0 {
                owed -= 1.0;
                game.tick();
            }
            let at = view(game, k as f32 / frames.max(1) as f32);
            let cam = Camera { x: at.0.round(), y: at.1.round(), zoom };
            self.note_heard(game, &cam);
            renderer.render(game, &cam, &mut self.world, 1.0 / FPS as f32);
            if k >= frames - hold {
                self.held.push(self.world.px.clone());
                continue;
            }
            let n = from.len() as f32;
            if let Some(was) = from.get(k as usize) {
                let a = (k as f32 + 1.0) / (n + 1.0);
                let a = a * a * (3.0 - 2.0 * a);
                for (p, q) in self.world.px.iter_mut().zip(was) {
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
    /// screen, as the game hears them (`audio::heard_as`: 4 dB down a step
    /// out, up to 6 more toward the screen's edge) - one of each a tenth of
    /// a second at the most, as a volley is heard as a volley.
    fn note_heard(&mut self, game: &mut Game, cam: &Camera) {
        use crate::sim::noise::Noise;
        let now = self.frames as f32 / FPS as f32;
        for h in std::mem::take(&mut game.sounds) {
            let name = match h.noise {
                Noise::Cannon => "cannon",
                Noise::Blast => "blast",
                _ => continue,
            };
            let (fx, fy) = cam.to_frame(W, H, h.x, h.y);
            let (ex, ey) = ((fx as f32 - W as f32 / 2.0) / (W as f32 / 2.0), (fy as f32 - H as f32 / 2.0) / (H as f32 / 2.0));
            if ex.abs() > 1.1 || ey.abs() > 1.1 || self.heard.iter().rev().take(8).any(|&(t, n, _, _)| n == name && now - t < 0.1) {
                continue;
            }
            let db = -4.0 * (cam.zoom.max(1) as f32).log2() - 6.0 * ex.abs().max(ey.abs()).min(1.0);
            self.heard.push((now, name, db, (ex * 0.8).clamp(-1.0, 1.0)));
        }
    }

    /// The film closed: `ffmpeg` let finish, and the list of shots written.
    fn end(mut self, out: &str) -> std::io::Result<()> {
        drop(self.ffmpeg.stdin.take());
        let status = self.ffmpeg.wait()?;
        let list: String = self.shots.iter().map(|&(name, at, frames)| format!("{name} {:.3} {:.3}\n", at as f32 / FPS as f32, frames as f32 / FPS as f32)).collect();
        std::fs::write(std::path::Path::new(out).join("shots.txt"), list)?;
        let heard: String = self.heard.iter().map(|&(t, name, db, pan)| format!("{t:.3} {name} {db:.1} {pan:.2}\n")).collect();
        std::fs::write(std::path::Path::new(out).join("sounds.txt"), heard)?;
        println!("{} cannon shots and bursts heard on screen", self.heard.len());
        println!("{} frames, {:.1} s; ffmpeg {status}", self.frames, self.frames as f32 / FPS as f32);
        Ok(())
    }
}

/// Seconds as frames.
const fn secs(s: f32) -> u32 {
    (s * FPS as f32) as u32
}

pub fn run(args: &Args) {
    if let Err(e) = film(&args.out) {
        println!("the trailer could not be made: {e} (is ffmpeg installed?)");
    }
}

fn film(out: &str) -> std::io::Result<()> {
    let t0 = std::time::Instant::now();
    // The shots' lengths, in order (the list is the film's plan).
    let (title, grow, march, manned, horde, cannon, gate, dusk, fires, snow) = (secs(5.0), secs(2.0), secs(3.0), secs(3.5), secs(3.5), secs(4.5), secs(4.0), secs(4.0), secs(3.0), secs(5.5));
    // (The fires dissolve into the snow over DISSOLVE: the two overlap.)
    const DISSOLVE: u32 = secs(1.5);
    let mut film = Film::new(out, title + 5 * grow + march + manned + horde + cannon + gate + dusk + fires + snow - DISSOLVE)?;

    // 1. The title's town at dusk, a thunderstorm over it.
    film.cut("title", title);
    let mut scene = crate::scene::Scene::new(true);
    for k in 0..title {
        scene.step(1.0 / FPS as f32);
        scene.draw(&mut film.world, 1.0 / FPS as f32);
        let shown = ((k as f32 - 30.0) / WORDS_FADE as f32).min((title - 1 - k) as f32 / WORDS_FADE as f32);
        film.frame(&[("Ashenfort", 270, 8, GOLD), ("The end of the world, and a town", 560, 3, PAPER)], shown)?;
    }
    drop(scene);

    // 2. The villagers let loose: five looks at one town as it grows, the
    // view drawing back. (The words were "The town builds itself" till
    // 2026-11-29 - the owner: "it is not the promotion you think it is, its
    // like saying the game plays itself".)
    let mut renderer = Renderer::new();
    let (mut session, hall) = promo::town();
    let game = &mut session.game;
    let words = caption("Let the villagers loose");
    for (name, day, zoom) in [("grow-1", 2, 1), ("grow-2", 5, 2), ("grow-3", 10, 2), ("grow-4", 14, 2), ("grow-5", 18, 4)] {
        promo::until(game, day, 0.45);
        film.shot(name, game, &mut renderer, grow, 3.0, zoom, |_, _| hall, &words, (day == 2, day == 18))?;
    }

    // 3. You hold the wall: the town on its eve, walled; a copy of it, as
    // the pictures have it.
    promo::until(game, 19, 0.30);
    let eve = crate::save::encode(&session);
    let mut walled = crate::save::decode(&eve).map_err(std::io::Error::other)?;
    let game = &mut walled.game;
    let fort = promo::fortify(game, hall).ok_or_else(|| std::io::Error::other("no wall could be laid"))?;
    promo::until(game, 20, 0.30);
    promo::man(game, &fort);
    let words = caption("You hold the wall");
    // (The companies on their way up, the view going north along the wall.)
    let mid = fort.mid;
    film.shot("march", game, &mut renderer, march, 3.0, 1, |_, t| (mid.0 - 60.0, mid.1 + 70.0 - 110.0 * t), &words, (true, false))?;
    promo::until(game, 21, 0.36);
    film.shot("manned", game, &mut renderer, manned, 1.0, 2, |_, _| (mid.0 - 20.0, mid.1), &words, (false, true))?;

    // 4. The dead are coming: by day, in ranks, and at the gate; again at
    // dusk, and the fires after.
    let words = caption("The dead are coming");
    promo::until(game, 21, 0.40);
    let first = promo::raise(game, &fort, 0);
    film.shot("horde", game, &mut renderer, horde, 2.0, 1, |g, _| promo::fight_view(g, &fort, first), &words, (true, true))?;
    // The cannon: on another copy of the town on its eve, eight cannon
    // towers on its wall, and a wave shelled on its way over the open
    // ground - cut down before it reaches the wall (the owner, 2026-11-30:
    // "make the attack of cannon balls on the way dont let the enemy hit
    // the walls"). The fight above goes on untouched by it.
    if crate::config::BLACK_POWDER {
        let mut shelled = crate::save::decode(&eve).map_err(std::io::Error::other)?;
        let game = &mut shelled.game;
        let fort = promo::fortify_at(game, hall, true).ok_or_else(|| std::io::Error::other("no wall could be laid"))?;
        let towers = promo::cannons(game, &fort, 8);
        promo::until(game, 20, 0.30);
        promo::man(game, &fort);
        promo::until(game, 21, 0.45);
        let first = promo::raise_out(game, &fort, 2, 340.0);
        println!("        {towers} cannon towers on the wall");
        film.shot("cannon", game, &mut renderer, cannon, 2.0, 1, |g, _| promo::fight_view(g, &fort, first), &caption("Black powder"), (true, true))?;
    }
    for _ in 0..1100 {
        game.tick();
    }
    film.shot("gate", game, &mut renderer, gate, 2.0, 1, |g, _| promo::fight_view(g, &fort, first), &[], (true, true))?;
    promo::until(game, 21, 0.80);
    let first = promo::raise(game, &fort, 1);
    for _ in 0..360 {
        game.tick();
    }
    film.shot("dusk", game, &mut renderer, dusk, 2.0, 1, |g, _| promo::fight_view(g, &fort, first), &[], (true, true))?;
    for _ in 0..300 {
        game.tick();
    }
    film.hold = DISSOLVE;
    film.shot("fires", game, &mut renderer, fires, 2.0, 1, |g, _| promo::fight_view(g, &fort, first), &[], (true, true))?;

    // 5. The town left alone, in snow.
    let game = &mut session.game;
    promo::until(game, 26, 0.50);
    let homes = promo::spot(game, Of::Homes, hall);
    film.shot("snow", game, &mut renderer, snow, 1.0, 1, |_, _| homes, &[("Free. Open source.", 330, 6, GOLD), ("ashenfort.com", 580, 4, PAPER)], (true, false))?;

    film.end(out)?;
    println!("the trailer in {out}: {:.0} s to make", t0.elapsed().as_secs_f64());
    Ok(())
}
