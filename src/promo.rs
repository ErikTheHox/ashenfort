//! The promotion pictures (`--scenario promo`; `dokumentation/website-plan.md`),
//! for the website (its own repository's `img/`): the title's town; the four kinds of map;
//! a town of the villagers' own on a generated map through its first year -
//! nobody plays; a stand-in raises the garrisons, as in `settle` - then, on
//! the eve of the dead's first coming, walled on the east and manned, and
//! come at by the dead by day and again by night; and the same town, left
//! alone, in winter. Nothing is drawn for them that the game does not draw:
//! each is the game's own frame as a 1920 x 1080 screen shows it at the
//! default pixel size (480 x 270, a page enlarging it with hard edges), but
//! `play.png`, which has the interface over it at its full detail, and
//! `card.png`, the picture shown where the site is linked.
//!
//! `AF_FULL=1` also writes each at 1920 x 1080 (`full/NAME.png`), to post
//! where nothing enlarges them. The views were chosen on map 1 at 4,096 px
//! (the scenario's own, whatever `--size` and `--seed` say): when the game
//! changes the town grows otherwise, and they are to be looked over again.

use crate::config::*;
use crate::headless::{atlas, save_png, under, Args};
use crate::render::{font, Camera, Frame, Renderer};
use crate::sim::building::{Kind, Pose};
use crate::sim::Game;
use crate::ui::{Input, Session};
use crate::world::MapKind;
use std::path::Path;

/// The frame of a 1920 x 1080 screen at the pixel size 4, and that size.
const W: usize = 480;
const H: usize = 270;
const LARGE: usize = 4;
/// The map the town is on.
const SIZE: usize = 4096;
const SEED: u64 = 1;
/// The four kinds of map are drawn at this size: a pixel to RELIEF_CELL.
const MAP_SIZE: usize = 8192;

pub(crate) type P = (f32, f32);

/// A picture `save_png` wrote, written again as small as a PNG goes -
/// without the alpha it has no use for, packed its hardest: a page fetches these.
fn shrink(path: &Path) {
    use image::codecs::png::{CompressionType, FilterType, PngEncoder};
    use image::ImageEncoder;
    let Ok(rgb) = image::open(path).map(|i| i.to_rgb8()) else { return };
    let Ok(file) = std::fs::File::create(path) else { return };
    let _ = PngEncoder::new_with_quality(std::io::BufWriter::new(file), CompressionType::Best, FilterType::Adaptive).write_image(&rgb, rgb.width(), rgb.height(), image::ColorType::Rgb8);
}

/// A frame written as `NAME.png` - and large, if asked for.
fn write(frame: &Frame, name: &str, out: &str) {
    let path = Path::new(out).join(format!("{name}.png"));
    save_png(frame, &path, 1);
    shrink(&path);
    if std::env::var("AF_FULL").is_ok_and(|v| v != "0") {
        save_png(frame, &Path::new(out).join("full").join(format!("{name}.png")), LARGE);
    }
}

/// One picture: the view on `at`, `zoom` world pixels to a frame pixel.
fn picture(game: &Game, renderer: &mut Renderer, at: P, zoom: i32, name: &str, out: &str) {
    let mut frame = Frame::new(W, H);
    let cam = Camera { x: at.0, y: at.1, zoom };
    renderer.warm_up(game, &cam, &frame);
    renderer.render(game, &cam, &mut frame, 1.0 / 30.0);
    write(&frame, name, out);
}

/// The game as the player has it on screen, the interface over the world
/// (1920 x 1080: the interface is drawn finer than the world).
fn played(session: &mut Session, at: P, name: &str, out: &str) {
    (session.cam.x, session.cam.y, session.cam.zoom) = (at.0, at.1, 1);
    let (mut frame, mut ui) = (Frame::new(W, H), Frame::layer(W, H, UI_DETAIL));
    // (The mouse over open ground, off every panel.)
    let input = Input { mx: 150, my: 150, ..Default::default() };
    session.renderer.warm_up(&session.game, &session.cam, &frame);
    session.frame(&input, 0.0, &mut frame, &mut ui);
    let path = Path::new(out).join(format!("{name}.png"));
    save_png(&under(&frame, &ui), &path, 1);
    shrink(&path);
}

/// The game stepped on to `frac` of the day `day`.
pub(crate) fn until(game: &mut Game, day: u32, frac: f32) {
    let target = day as u64 * DAY_TICKS as u64 + (frac * DAY_TICKS as f32) as u64;
    while game.clock.tick < target {
        game.tick();
    }
}

/// Where the built buildings of a kind stand.
fn built(game: &Game, kind: Kind) -> Vec<P> {
    game.buildings.iter().flatten().filter(|b| b.built && b.kind() == kind).map(|b| (b.pose.x, b.pose.y)).collect()
}

/// What a picture is of: the view is put on it.
#[derive(Clone, Copy)]
pub(crate) enum Of {
    Hall,
    /// Where the houses stand thickest.
    Homes,
    /// The first built building of a kind (the hall, if there is none).
    A(Kind),
}

pub(crate) fn spot(game: &Game, of: Of, hall: P) -> P {
    match of {
        Of::Hall => hall,
        Of::Homes => {
            let homes = built(game, Kind::House);
            let around = |a: &P| homes.iter().filter(|b| (a.0 - b.0).hypot(a.1 - b.1) < 80.0).count();
            homes.iter().copied().max_by_key(around).unwrap_or(hall)
        }
        Of::A(kind) => built(game, kind).first().copied().unwrap_or(hall),
    }
}

/// The pictures of a stretch of the town's year: (day, part of the day,
/// name, of what, zoom).
pub(crate) type Moment = (u32, f32, &'static str, Of, i32);

fn moments(game: &mut Game, renderer: &mut Renderer, hall: P, list: &[Moment], out: &str) {
    for &(day, frac, name, of, zoom) in list {
        until(game, day, frac);
        picture(game, renderer, spot(game, of, hall), zoom, name, out);
        println!("{name}: day {} {:.2}, {} villagers, {} houses", game.clock.day(), game.clock.day_frac(), game.villagers(), built(game, Kind::House).len());
    }
}

/// From the town hall alone to the eve of the dead's first coming: the same
/// view four times as the town grows (`grow-1` to `grow-4`), and its life.
pub(crate) const YEAR: [Moment; 10] = [
    (2, 0.45, "first-days", Of::Hall, 1),
    (2, 0.46, "grow-1", Of::Hall, 2),
    (5, 0.46, "grow-2", Of::Hall, 2),
    (10, 0.50, "grow-3", Of::Hall, 2),
    (12, 0.50, "farm", Of::A(Kind::Farm), 1),
    (13, 0.50, "market", Of::A(Kind::Market), 1),
    (14, 0.93, "night", Of::Hall, 1),
    (18, 0.50, "grow-4", Of::Hall, 2),
    (18, 0.51, "autumn", Of::Homes, 1),
    (18, 0.53, "valley", Of::Hall, 4),
];

/// The same town left alone, in snow.
pub(crate) const WINTER: [Moment; 2] = [(26, 0.51, "winter", Of::Homes, 1), (26, 0.93, "winter-night", Of::Homes, 1)];

/// The town's defence, as `fortify` set it up.
pub(crate) struct Fort {
    line: u16,
    /// How far east of the hall the wall's middle stands, and where that is.
    pub(crate) r: f32,
    pub(crate) mid: P,
    companies: Vec<u32>,
}

/// The eve (day 19, a clear morning): a stone wall across the east of the
/// town, bowed toward the way the first raids come, its gatehouses where the
/// roads cross it; two towers on it with their crews; three garrisons
/// behind it, a company of swordsmen and two of bowmen, armed from stock.
/// None if no wall could be laid.
pub(crate) fn fortify(game: &mut Game, hall: P) -> Option<Fort> {
    fortify_at(game, hall, false)
}

/// `fortify`; with `beyond`, the wall goes past the town's last buildings
/// within its reach north and south, so the dead come on over open ground
/// and through the wood, not among houses and fields (the trailer's cannon
/// shot, 2026-11-30).
pub(crate) fn fortify_at(game: &mut Game, hall: P, beyond: bool) -> Option<Fort> {
    use crate::sim::npc::Cargo;
    use crate::sim::war::Arm;
    use crate::sim::Command;
    /// The wall's middle is this far east of the hall, its ends this far
    /// north and south and this much nearer.
    const OUT: f32 = 230.0;
    const HALF: f32 = 240.0;
    const BOW: f32 = 70.0;
    let at = |east: f32, south: f32| (hall.0 + east, hall.1 + south);
    // (Beyond: past the last buildings - the wall bows back BOW toward its
    // ends, so a building there wants it that much further out at its
    // middle. Further out still, either way, if something stands in its way.)
    let east = game.buildings.iter().flatten().filter(|b| beyond && !b.kind().laid() && (b.pose.y - hall.1).abs() < HALF + 30.0).map(|b| b.pose.x - hall.0 + b.pose.radius() + BOW * ((b.pose.y - hall.1) / HALF).powi(2).min(1.0)).fold(0.0f32, f32::max);
    let from = OUT.max(east + 40.0);
    let (line, r) = (0..12).map(|k| from + k as f32 * 20.0).find_map(|r| {
        let plan = game.plan_line(Kind::StoneWall, at(r - BOW, HALF), Some(at(r, 0.0)), at(r - BOW, -HALF), false);
        game.place_line(plan, true).ok().map(|l| (l, r))
    })?;
    let gates: Vec<u16> = game.lines[line as usize].as_ref().map_or(Vec::new(), |l| l.gates.clone());
    for g in gates {
        game.finish(g);
    }
    // (Its wall stairs: a wall is laid with none.)
    game.stairs_along(line, 96.0);
    for south in [-HALF * 0.45, HALF * 0.45] {
        let p = at(r - BOW * 0.25, south);
        let tower = game.fit_tower(Pose { mirror: false, span: 0, kind: Kind::Tower, x: p.0, y: p.1, dx: -1.0, dy: 0.0 });
        if let Ok(t) = game.place_built(tower) {
            game.put(t, Cargo::Bows, TOWER_ARCHERS as u32);
            game.put(t, Cargo::Arrows, 5 * TOWER_ARCHERS as u32);
            let _ = game.apply(Command::Hire(t, TOWER_ARCHERS as u8, Arm::Bow));
        }
    }
    let inside = at(r - 90.0, 0.0);
    let mut companies = Vec::new();
    for arm in [Arm::Sword, Arm::Bow, Arm::Bow] {
        // (Where there is room, nearest the middle behind the wall.)
        let mut spots: Vec<P> = (0..81).map(|j| (inside.0 + ((j % 9) as f32 - 4.0) * 30.0 + 0.5, inside.1 + ((j / 9) as f32 - 4.0) * 30.0 + 0.5)).collect();
        spots.sort_by(|a, b| (a.0 - inside.0).hypot(a.1 - inside.1).total_cmp(&(b.0 - inside.0).hypot(b.1 - inside.1)));
        let Some(g) = spots.into_iter().find_map(|(x, y)| game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x, y, dx: -1.0, dy: 0.0 }).ok()) else { continue };
        for c in [Cargo::Swords, Cargo::Shields, Cargo::Bows, Cargo::Arrows] {
            game.put(g, c, 60);
        }
        if game.apply(Command::Hire(g, 20, arm)).is_ok() {
            companies.extend(game.companies.last().map(|c| c.id));
        }
    }
    game.set_stock(Cargo::Food, game.stock(Cargo::Food).max(3000));
    Some(Fort { line, r, mid: at(r, 0.0), companies })
}

/// Cannon towers set onto the wall, up to `n` of them spread along it at
/// least 40 px apart, each with its crew of four at its cannon and fire
/// shells in its store (the trailer's shot of the cannon: the owner,
/// 2026-11-30, "make the attack of cannon balls on the way"). How many stand.
pub(crate) fn cannons(game: &mut Game, fort: &Fort, n: usize) -> usize {
    use crate::sim::npc::Cargo;
    use crate::sim::war::Arm;
    use crate::sim::Command;
    let samples: Vec<(f32, P)> = game.lines[fort.line as usize].as_ref().map_or(Vec::new(), |l| l.samples.iter().filter(|p| p.s >= 0.0 && p.s <= l.len).map(|p| (p.s / l.len, (p.x, p.y))).collect());
    let mut stood: Vec<P> = Vec::new();
    for k in 0..40 {
        if stood.len() >= n {
            break;
        }
        // (From the middle outward, either way in turn.)
        let want = 0.5 + if k % 2 == 0 { 1.0 } else { -1.0 } * (k / 2) as f32 * 0.02;
        let Some(&(_, p)) = samples.iter().min_by(|a, b| (a.0 - want).abs().total_cmp(&(b.0 - want).abs())) else { break };
        if stood.iter().any(|s| (s.0 - p.0).hypot(s.1 - p.1) < 40.0) {
            continue;
        }
        let pose = game.fit_tower(Pose { mirror: false, span: 0, kind: Kind::CannonTower, x: p.0, y: p.1, dx: -1.0, dy: 0.0 });
        if let Ok(t) = game.place_built(pose) {
            game.put(t, Cargo::FireShells, 40);
            let _ = game.apply(Command::Hire(t, CANNON_CREW as u8, Arm::Bow));
            stood.push(p);
        }
    }
    stood.len()
}

/// The companies sent up on the wall, each on a stretch of its own: the
/// nearest point to it they can be sent up at.
pub(crate) fn man(game: &mut Game, fort: &Fort) {
    use crate::sim::Command;
    let samples: Vec<(f32, P)> = game.lines[fort.line as usize].as_ref().map_or(Vec::new(), |l| l.samples.iter().filter(|p| p.s >= 0.0 && p.s <= l.len).map(|p| (p.s / l.len, (p.x, p.y))).collect());
    let n = fort.companies.len() as f32;
    for (k, &id) in fort.companies.iter().enumerate() {
        let want = 0.5 + (k as f32 + 0.5 - n / 2.0) * 0.2;
        let mut near: Vec<&(f32, P)> = samples.iter().collect();
        near.sort_by(|a, b| (a.0 - want).abs().total_cmp(&(b.0 - want).abs()));
        let _ = near.into_iter().step_by(8).take(60).find(|(_, p)| game.apply(Command::Move(id, *p)).is_ok() && game.companies.iter().any(|c| c.id == id && c.wall.is_some()));
    }
}

/// The dead put on the open ground 150 px before the wall, `wave` (0, 1)
/// telling them apart: 150 in ranks, some armoured, and three giants,
/// arrayed as a raid comes. The first of their ids.
pub(crate) fn raise(game: &mut Game, fort: &Fort, wave: u32) -> u32 {
    raise_out(game, fort, wave, 150.0)
}

/// `raise`, the dead `out` px before the wall.
pub(crate) fn raise_out(game: &mut Game, fort: &Fort, wave: u32, out: f32) -> u32 {
    use crate::sim::dead::{DeadKind, Skeleton};
    let first = 10_000 + wave * 2_000;
    let start = (fort.mid.0 + out, fort.mid.1);
    let mut horde = Vec::new();
    for k in 0..150 {
        let (i, j) = ((k % 25) as f32 - 12.0, (k / 25) as f32);
        game.skeletons.push(Skeleton::new(first + k, start.0 + j * 6.0, start.1 + i * 6.0, if k % 9 == 4 { DeadKind::Armoured } else { DeadKind::Skeleton }));
        horde.push(first + k);
    }
    for k in 0..3 {
        game.skeletons.push(Skeleton::new(first + 1_000 + k, start.0 + 50.0, start.1 + (k as f32 - 1.0) * 60.0, DeadKind::Giant));
        horde.push(first + 1_000 + k);
    }
    game.array_raid(99 + wave, &horde);
    first
}

/// The view between the wall's middle and the middle of the dead of a wave.
pub(crate) fn fight_view(game: &Game, fort: &Fort, first: u32) -> P {
    let (n, x, y) = game.skeletons.iter().filter(|s| s.id >= first).fold((0.0f32, 0.0f32, 0.0f32), |(n, x, y), s| (n + 1.0, x + s.x, y + s.y));
    if n > 0.0 { ((x / n + fort.mid.0) / 2.0, (y / n + fort.mid.1) / 2.0) } else { fort.mid }
}

/// The defence in pictures: the town fortified on its eve (`fortify`), its
/// companies given a day to arm and meet and sent up on the wall (`man`);
/// two days on, the dead (`raise`) on the open ground before it at
/// mid-morning, and as many again at dusk.
fn defence(game: &mut Game, renderer: &mut Renderer, hall: P, out: &str) {
    let Some(fort) = fortify(game, hall) else {
        println!("no wall could be laid: no pictures of the defence");
        return;
    };
    until(game, 20, 0.30);
    man(game, &fort);
    until(game, 21, 0.36);
    println!("the wall {:.0} px east: {} soldiers, {} up on it", fort.r, game.soldiers.len(), game.soldiers.iter().filter(|s| s.up.is_some()).count());
    picture(game, renderer, fort.mid, 2, "wall", out);
    picture(game, renderer, (fort.mid.0 - 40.0, fort.mid.1), 1, "wall-close", out);
    // The dead, by day and by night. A picture every 150 ticks was looked
    // at: these are kept (how many 150s on, and its name).
    let waves: [(f32, &[(u32, &str)]); 2] = [(0.40, &[(2, "horde"), (11, "gate")]), (0.80, &[(4, "night-attack"), (8, "fires")])];
    for (wave, (frac, kept)) in waves.into_iter().enumerate() {
        until(game, 21, frac);
        let first = raise(game, &fort, wave as u32);
        for step in 1..=kept.iter().map(|k| k.0).max().unwrap_or(0) {
            for _ in 0..150 {
                game.tick();
            }
            let Some(&(_, name)) = kept.iter().find(|k| k.0 == step) else { continue };
            picture(game, renderer, fight_view(game, &fort, first), 1, name, out);
            println!("{name}: day {} {:.2}, {} of the dead, {} soldiers, {} slain, {} fallen", game.clock.day(), game.clock.day_frac(), game.skeletons.len(), game.soldiers.len(), game.slain, game.fallen);
        }
    }
}

/// The title's town (`scene::Scene`), a minute into its evening: dry, and
/// in its thunderstorm.
fn title(out: &str) {
    for (rain, name) in [(false, "title"), (true, "title-storm")] {
        let mut scene = crate::scene::Scene::new(rain);
        for _ in 0..60 * 30 {
            scene.step(1.0 / 30.0);
        }
        let mut frame = Frame::new(W, H);
        scene.draw(&mut frame, 1.0 / 30.0);
        write(&frame, name, out);
    }
}

/// A map of each kind, whole (`headless::atlas`): the first seed that makes it.
fn maps(out: &str) {
    for key in ["fjord", "highlands", "lakes", "plains"] {
        let Some(kind) = MapKind::named(key) else { continue };
        let seed = (1..).find(|&s| MapKind::of(s).key == kind.key).unwrap_or(1);
        let game = Game::start(&crate::sim::Setup { layout: crate::world::Layout::Open, size: MAP_SIZE, seed, wave_later: 0 });
        let path = Path::new(out).join(format!("map-{key}.png"));
        atlas(&game.world, &path);
        shrink(&path);
        println!("map-{key}: {} (seed {seed})", kind.name);
    }
}

/// A line of text in the game's letters, drawn as the interface draws it
/// and enlarged `k` times, centred across `target` with its top at `y`, a
/// dark shadow under it; `alpha` of 255 is solid.
pub(crate) fn words(target: &mut Frame, s: &str, y: usize, k: usize, color: [u8; 3], alpha: u32) {
    let mut small = Frame::layer(font::width_as_is(s) as usize + 2, 12, UI_DETAIL);
    font::text_as_is(&mut small, 1, 2, s, [255, 255, 255]);
    let (w, h) = (small.pw(), small.ph());
    let x0 = target.w.saturating_sub(w * k) / 2;
    for (shift, c) in [(k, [12, 10, 10]), (0, color)] {
        for v in 0..h * k {
            for u in 0..w * k {
                if small.px[(v / k) * w + u / k][3] != 0 {
                    target.blend((x0 + u + shift) as i32, (y + v + shift) as i32, c, alpha);
                }
            }
        }
    }
}

/// The picture shown where the site is linked (1200 x 628): the town in
/// autumn, darkened, the game's name and the title's line over it in the
/// game's own letters.
fn card(game: &Game, renderer: &mut Renderer, hall: P, out: &str) {
    const SCALE: usize = 4;
    let mut world = Frame::new(1200 / SCALE, 628 / SCALE);
    let cam = Camera { x: hall.0, y: hall.1, zoom: 2 };
    renderer.warm_up(game, &cam, &world);
    renderer.render(game, &cam, &mut world, 1.0 / 30.0);
    let mut card = Frame::new(1200, 628);
    for y in 0..card.h {
        for x in 0..card.w {
            let p = world.px[(y / SCALE) * world.w + x / SCALE];
            card.px[y * card.w + x] = [(p[0] as u32 * 11 / 20) as u8, (p[1] as u32 * 11 / 20) as u8, (p[2] as u32 * 11 / 20) as u8, 255];
        }
    }
    words(&mut card, "Ashenfort", 190, 4, [245, 200, 90], 255);
    words(&mut card, "The end of the world, and a town", 370, 2, [240, 232, 214], 255);
    let path = Path::new(out).join("card.png");
    save_png(&card, &path, 1);
    shrink(&path);
}

/// The town of the pictures (and of the trailer, `trailer.rs`), as it
/// begins: map 1 at 4,096 px, the town hall marked in its middle with a
/// town planner by it (only a planner's ring is built in of the villagers'
/// own accord, since 2026-11-27), nobody playing but the stand-in. The
/// session, and where the hall stands.
pub(crate) fn town() -> (Session, P) {
    let c = SIZE as f32 / 2.0;
    let mut session = Session::with_game(Game::start(&crate::sim::Setup { layout: crate::world::Layout::Open, size: SIZE, seed: SEED, wave_later: 0 }), Camera { x: c, y: c, zoom: 1 });
    session.game.stand_in = true;
    let _ = session.game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 });
    session.game.plan_by_hall();
    (session, (c, c))
}

pub fn run(args: &Args) {
    let t0 = std::time::Instant::now();
    let out = args.out.as_str();
    title(out);
    maps(out);
    let mut renderer = Renderer::new();
    let (mut session, hall) = town();
    moments(&mut session.game, &mut renderer, hall, &YEAR, out);
    card(&session.game, &mut renderer, hall, out);
    // The eve. The town is kept as it is (a save in memory): one of it is
    // walled and attacked, one shown with the interface, and the town
    // itself goes on into winter.
    until(&mut session.game, 19, 0.30);
    let eve = crate::save::encode(&session);
    match crate::save::decode(&eve) {
        Ok(mut walled) => defence(&mut walled.game, &mut renderer, hall, out),
        Err(e) => println!("the eve could not be read back ({e}): no pictures of the defence"),
    }
    if let Ok(mut shown) = crate::save::decode(&eve) {
        let at = spot(&shown.game, Of::Homes, hall);
        played(&mut shown, at, "play", out);
    }
    moments(&mut session.game, &mut renderer, hall, &WINTER, out);
    println!("the promotion pictures in {out}: {:.0} s", t0.elapsed().as_secs_f64());
}
