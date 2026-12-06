//! Run by hand: a building's plan for its painted picture
//! (`dokumentation/painted-plan.md`, *Making a picture*), the building as the
//! game draws it at its first pose - door down, not mirrored - in a square
//! its picture's side across (`render::pictures`), the pose's pixel at its
//! middle. `PLAN_FILE` names the picture (`barn`, `forester`, ...); into
//! `PLAN_OUT`:
//!
//! - `NAME_plan.png`, 512 px: what stands up of it (`world::stands_up`, not a
//!   floor - but a stone quarry's pit, which is painted), in the materials'
//!   colours, white round it;
//! - `NAME_mask.png`, 512 px: those pixels white, the rest black;
//! - `NAME_px.png`: the whole of it, floors too, a world pixel to a pixel.
//!
//! `PLAN_FILE=barn PLAN_OUT=/tmp/plans cargo test --release --test painted_plans -- --ignored --nocapture`

use ashenfort::render::palette::Pal;
use ashenfort::render::pictures::PICTURES;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::Game;
use ashenfort::world::{floor, is_quarry, stands_up, World, G_ROCK, ORE_SULPHUR};

#[test]
#[ignore]
fn a_pictures_plan() {
    let name = std::env::var("PLAN_FILE").expect("PLAN_FILE: the picture's name");
    let out = std::path::PathBuf::from(std::env::var("PLAN_OUT").expect("PLAN_OUT: a folder"));
    let q = PICTURES.iter().find(|q| q.file == format!("buildings/{name}")).expect("no such picture");
    let mut game = Game::with_world(World::blank(512), 1);
    game.locks_off = true;
    // (A mine or a quarry stands on its node, on its ground: rock under a
    // sulphur or a crystal mine, whose pit has none of its own.)
    if let Some(ore) = q.kind.vein() {
        let ground = if ore >= ORE_SULPHUR { G_ROCK } else { ore };
        for y in 180..332 {
            for x in 180..332 {
                game.world.ground[y * 512 + x] = ground;
            }
        }
        game.world.nodes = vec![(256.0, 256.0, ore)];
    }
    // (A town hall first, well away.)
    game.place_built(Pose { kind: Kind::TownHall, span: 0, x: 430.0, y: 430.0, dx: 0.0, dy: 1.0, mirror: false }).expect("the hall");
    // (In its layout; a cottage's `span` is its garden's side, not its shape.)
    let span = if q.kind == Kind::House { 0 } else { q.form };
    let first = Pose { kind: q.kind, span, x: 256.0, y: 256.0, dx: 0.0, dy: 1.0, mirror: false };
    let i = game.place_built(first).expect("placed");
    let b = game.buildings[i as usize].as_ref().unwrap();
    assert!(!b.pose.mirror && b.pose.dy == 1.0 && b.pose.layout() == first.layout(), "not at its first pose");
    let pal = Pal::new(&game.clock);
    let w = &game.world;
    let at = |px: i32, py: i32| w.cover[py as usize * w.size + px as usize];
    // A world pixel to a pixel.
    let side = q.side as i32;
    let px = image::RgbImage::from_fn(side as u32, side as u32, |i, j| image::Rgb(pal.mat[at(256 - side / 2 + i as i32, 256 - side / 2 + j as i32) as usize]));
    px.save(out.join(format!("{name}_px.png"))).unwrap();
    // 512 across, as the window lays a picture (`painted::trimmed`).
    let n = 512;
    let off = |k: u32| -0.5 - q.side / 2.0 + (k as f32 + 0.5) * q.side / n as f32;
    let mut plan = image::RgbImage::new(n, n);
    let mut mask = image::GrayImage::new(n, n);
    for j in 0..n {
        for i in 0..n {
            let (sx, sy) = (off(i), off(j));
            let c = at((256.0 + sx).round() as i32, (256.0 + sy).round() as i32);
            let up = first.contains(256.0 + sx, 256.0 + sy, 0.0) && stands_up(c) && (!floor(c) || is_quarry(c));
            plan.put_pixel(i, j, image::Rgb(if up { pal.mat[c as usize] } else { [255; 3] }));
            mask.put_pixel(i, j, image::Luma([if up { 255 } else { 0 }]));
        }
    }
    plan.save(out.join(format!("{name}_plan.png"))).unwrap();
    mask.save(out.join(format!("{name}_mask.png"))).unwrap();
    eprintln!("{name}: {:?} at its first pose, {} world pixels across", q.kind, q.side);
}
