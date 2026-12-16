//! How companies fight: blades keep apart, and on HOLD they keep their line
//! (the owner, 2026-12-04; measured with the `swords` scenario).

use ashenfort::config::*;
use ashenfort::sim::building::{Kind, Pose};
use ashenfort::sim::dead::{DeadKind, Skeleton};
use ashenfort::sim::war::{Arm, Order};
use ashenfort::sim::{Command, Game};
use ashenfort::world::World;

/// 40 swordsmen out under `order`, formed up ten across at (1200, 1024) and
/// facing east, and 40 skeletons coming on them from 60 px off.
fn battle(order: Order) -> (Game, u32) {
    let mut game = Game::with_world(World::blank(2048), 5);
    (game.autonomy, game.locks_off, game.camping) = (false, true, false);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1000.5, y: 1024.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_garrison = true;
    let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 920.5, y: 1124.5, dx: 0.0, dy: -1.0 }).unwrap();
    game.apply(Command::Hire(g, 40, Arm::Sword)).unwrap();
    let c = game.companies[0].id;
    game.apply(Command::Form(c, (1200.0, 1024.0), (1.0, 0.0), 10)).unwrap();
    for _ in 0..1_500 {
        game.tick();
    }
    game.apply(Command::Order(c, order)).unwrap();
    for k in 0..40 {
        let (x, y) = (1260.0 + (k / 10) as f32 * 8.0, 988.0 + (k % 10) as f32 * 8.0);
        game.skeletons.push(Skeleton::new(10_000 + k, x, y, DeadKind::Skeleton));
    }
    (game, c)
}

/// Soldiers in a fight do not stand inside one another: half of them at
/// least 2 px from the nearest (0.2 px before 2026-12-04, all in a heap).
#[test]
fn blades_keep_apart_in_a_fight() {
    let (mut game, _) = battle(Order::Attack);
    let mut looked = 0;
    for _ in 0..400 {
        game.tick();
        if game.soldiers.iter().filter(|s| s.loose).count() < 20 || game.skeletons.len() > 30 {
            continue;
        }
        looked += 1;
        let mut gaps: Vec<f32> = game.soldiers.iter().map(|s| game.soldiers.iter().filter(|o| o.id != s.id).map(|o| (o.x - s.x).hypot(o.y - s.y)).fold(f32::MAX, f32::min)).collect();
        gaps.sort_by(f32::total_cmp);
        assert!(gaps[gaps.len() / 2] > 2.0, "half the soldiers within {} px of another", gaps[gaps.len() / 2]);
    }
    assert!(looked > 10, "they fought: {looked} ticks");
}

/// On HOLD a company keeps its line: none of its blades goes after the dead
/// (by HOLD_REACH at the most from his place), who are beaten before it.
#[test]
fn a_company_on_hold_keeps_its_line() {
    let (mut game, c) = battle(Order::Hold);
    for _ in 0..600 {
        game.tick();
        let at = game.company(c).unwrap().anchor;
        assert_eq!(at, (1200.0, 1024.0), "the company stays where it stood");
        // (Ten across and four deep: the furthest place is 27 px from its middle.)
        let off = game.soldiers.iter().map(|s| (s.x - at.0).hypot(s.y - at.1)).fold(0.0, f32::max);
        assert!(off < 27.0 + HOLD_REACH, "a soldier {off:.0} px from the middle of the line");
    }
    assert!(game.skeletons.len() < 5 && game.soldiers.len() > 20, "{} of the dead and {} soldiers left", game.skeletons.len(), game.soldiers.len());
}

/// Sent on with Ctrl held a company fights what it meets, then goes on where
/// it was sent; sent plainly it marches past the dead (the owner, 2026-11-26
/// and 2026-12-04).
#[test]
fn a_company_sweeping_fights_on_its_way() {
    for sweep in [true, false] {
        let (mut game, c) = battle(Order::Guard);
        // (Three that stand where they are, 30 px off the way; no other.)
        game.skeletons.truncate(3);
        game.apply(Command::Move(c, (1500.0, 1024.0))).unwrap();
        if sweep {
            game.apply(Command::Sweep(c)).unwrap();
        }
        let mut left = 3;
        for _ in 0..1_500 {
            for (k, d) in game.skeletons.iter_mut().enumerate() {
                (d.x, d.y, d.wait) = (1340.0 + k as f32 * 8.0, 1080.0, u16::MAX);
            }
            game.tick();
            left = left.min(game.skeletons.len());
            if game.company(c).unwrap().anchor == (1500.0, 1024.0) {
                break;
            }
        }
        assert_eq!(game.company(c).unwrap().anchor, (1500.0, 1024.0), "there in the end (sweeping: {sweep})");
        assert_eq!(left == 0, sweep, "{left} of the dead left (sweeping: {sweep})");
    }
}

/// Ordered to attack, a company out of doors goes at once, though one of it
/// is away from his place (it formed up first, up to 30 s, till 2026-12-04).
#[test]
fn a_company_out_attacks_at_once() {
    let (mut game, c) = battle(Order::Hold);
    let id = game.company(c).unwrap().members[0];
    let s = game.soldiers.iter_mut().find(|s| s.id == id).unwrap();
    (s.x, s.y) = (1100.0, 900.0);
    for d in game.skeletons.iter_mut() {
        d.x += 300.0;
    }
    game.apply(Command::Order(c, Order::Attack)).unwrap();
    for _ in 0..40 {
        game.tick();
    }
    assert!(game.company(c).unwrap().anchor.0 > 1220.0, "on its way after 2 s: {:?}", game.company(c).unwrap().anchor);
}

/// Those struck show it for a moment, and a company's strength, full before
/// the fight, goes down with the blows and the fallen.
#[test]
fn a_fight_shows_on_those_struck_and_the_companys_strength() {
    let (mut game, c) = battle(Order::Attack);
    assert_eq!(game.company_strength(c), Some(1.0), "full before the fight");
    let (mut dead, mut soldiers) = (0, 0);
    for _ in 0..400 {
        game.tick();
        dead += game.skeletons.iter().filter(|d| d.hurt > game.clock.tick).count();
        soldiers += game.soldiers.iter().filter(|s| s.hurt > game.clock.tick).count();
    }
    assert!(dead > 0 && soldiers > 0, "struck: {dead} of the dead, {soldiers} soldiers");
    assert!(game.company_strength(c).unwrap() < 1.0, "weaker after it");
}

/// Called out just now, its soldiers still far from their places, a company
/// forms up before it attacks.
#[test]
fn a_company_still_gathering_forms_up_first() {
    let (mut game, c) = battle(Order::Hold);
    for s in game.soldiers.iter_mut() {
        s.x -= 200.0;
    }
    game.apply(Command::Order(c, Order::Attack)).unwrap();
    assert!(game.company(c).unwrap().mustering.is_some(), "it waits for them");
}

/// Ctrl with the right click, or with the line drawn, sends the picked
/// company on fighting; without it, on past the dead.
#[test]
fn ctrl_with_the_right_button_sends_a_company_fighting() {
    use ashenfort::render::{Camera, Frame};
    use ashenfort::ui::{Input, Session};
    let (mut game, c) = battle(Order::Guard);
    game.skeletons.clear();
    let mut s = Session::with_game(game, Camera { x: 1200.0, y: 1024.0, zoom: 1 });
    let (mut world, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    for (ctrl, to) in [(true, (250, 60)), (true, (330, 60)), (false, (250, 60))] {
        s.picked = vec![c];
        s.frame(&Input { mx: 250, my: 60, right_down: true, ctrl, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx: to.0, my: to.1, right_down: true, ctrl, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx: to.0, my: to.1, ctrl, ..Default::default() }, 0.0, &mut world, &mut ui);
        let co = s.game.company(c).unwrap();
        assert_eq!((co.sweeping, co.marching), (ctrl, !ctrl), "with ctrl: {ctrl}, let go at {to:?}");
    }
}

/// Shift with the right click adds stops to the picked company's way: it
/// passes each in turn, and any other order drops them.
#[test]
fn shift_with_the_right_button_adds_stops_to_the_way() {
    use ashenfort::render::{Camera, Frame};
    use ashenfort::ui::{Input, Session};
    let (mut game, c) = battle(Order::Guard);
    game.skeletons.clear();
    let mut s = Session::with_game(game, Camera { x: 1200.0, y: 1024.0, zoom: 1 });
    let (mut world, mut ui) = (Frame::new(480, 270), Frame::layer(480, 270, UI_DETAIL));
    s.picked = vec![c];
    // (Pressed at mx, let go `moved` px to the right; Shift held at the
    // press, and at the let-go `kept`.)
    let mut click = |s: &mut Session, mx: i32, my: i32, moved: i32, shift: bool, kept: bool| {
        s.frame(&Input { mx, my, right_down: true, shift, ..Default::default() }, 0.0, &mut world, &mut ui);
        s.frame(&Input { mx: mx + moved, my, shift: shift && kept, ..Default::default() }, 0.0, &mut world, &mut ui);
    };
    for (mx, my) in [(300, 60), (300, 200)] {
        click(&mut s, mx, my, 0, true, true);
    }
    // (A sloppy third: the mouse moves 10 px, and Shift is let go before
    // the button - still a stop where it was pressed, not a line.)
    click(&mut s, 180, 200, 10, true, false);
    let co = s.game.company(c).unwrap();
    let way: Vec<_> = std::iter::once(co.post).chain(co.stops.iter().copied()).collect();
    assert_eq!(way.len(), 3);
    let mut passed = 0;
    for _ in 0..4_000 {
        s.game.tick();
        let at = s.game.company(c).unwrap().anchor;
        if passed < 3 && (at.0 - way[passed].0).hypot(at.1 - way[passed].1) <= 2.0 {
            passed += 1;
        }
    }
    let co = s.game.company(c).unwrap();
    assert_eq!((passed, co.anchor, co.marching), (3, way[2], false), "each in turn, and there at the last");
    click(&mut s, 300, 60, 0, true, true);
    click(&mut s, 300, 200, 0, true, true);
    click(&mut s, 180, 60, 0, false, true);
    assert!(s.game.company(c).unwrap().stops.is_empty(), "a plain order drops them");
}

/// PATROL turns the way a company is sent on into a round, back by where it
/// stood: it passes its first stop again, and any other order ends it.
#[test]
fn a_patrol_goes_round_its_stops() {
    let (mut game, c) = battle(Order::Guard);
    game.skeletons.clear();
    assert!(game.apply(Command::Patrol(c)).is_err(), "nowhere to go round");
    let start = game.company(c).unwrap().anchor;
    let (a, b) = ((start.0 + 120.0, start.1), (start.0 + 120.0, start.1 + 100.0));
    game.apply(Command::Move(c, a)).unwrap();
    game.apply(Command::Then(c, b)).unwrap();
    game.apply(Command::Patrol(c)).unwrap();
    let near = |p: (f32, f32), q: (f32, f32)| (p.0 - q.0).hypot(p.1 - q.1) <= 2.0;
    let (mut at_a, mut was_a) = (0, false);
    for _ in 0..6_000 {
        game.tick();
        let now = near(game.company(c).unwrap().anchor, a);
        at_a += (now && !was_a) as u32;
        was_a = now;
    }
    let co = game.company(c).unwrap();
    assert!(at_a >= 2 && co.patrol && co.stops.len() == 2, "round {at_a} times, stops {:?}", co.stops);
    game.apply(Command::Order(c, Order::Hold)).unwrap();
    let co = game.company(c).unwrap();
    assert!(!co.patrol && co.stops.is_empty(), "another order ends it");
}

/// Fighting trains, slowly (the owner, 2026-12-06: "if any troop engages an
/// enemy they get skill points automatically like the training yard, even
/// staying close to combat gives training points ... a slow progress"): a
/// company on HOLD that beats 40 of the dead has every swordsman learnt
/// something - the front, who struck and felled them, more than the rows
/// behind, who stood near - and none a whole day's drill.
#[test]
fn soldiers_learn_by_fighting() {
    let (mut game, _) = battle(Order::Hold);
    // (Hired here they come trained up: untrained, they have it to learn.)
    for s in game.soldiers.iter_mut() {
        s.trained = 0.0;
    }
    for _ in 0..1_200 {
        game.tick();
    }
    assert!(game.skeletons.is_empty(), "the dead beaten: {} left", game.skeletons.len());
    let mut days: Vec<f32> = game.soldiers.iter().map(|s| s.trained).collect();
    days.sort_by(f32::total_cmp);
    let (least, most) = (days[0], days[days.len() - 1]);
    println!("training from the fight: {least:.3} to {most:.3} days");
    assert!(least > 0.0, "the rows behind learnt by being near");
    assert!(most > 2.0 * least, "those who fought learnt more: {most} against {least}");
    assert!(most < 1.0, "slow: less than a day's drill ({most})");
}

/// A bowman's arrow that fells one of the dead is a kill to them:
/// KILL_TRAIN_TICKS of drill.
#[test]
fn a_bowmans_kill_trains_them() {
    let mut game = Game::with_world(World::blank(2048), 5);
    (game.autonomy, game.locks_off, game.camping) = (false, true, false);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1000.5, y: 1024.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_garrison = true;
    let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 920.5, y: 1124.5, dx: 0.0, dy: -1.0 }).unwrap();
    game.apply(Command::Hire(g, 1, Arm::Bow)).unwrap();
    game.tick();
    let id = game.soldiers[0].id;
    // (Far from the bowman: no training from being near.)
    let mut d = Skeleton::new(10_000, 1600.0, 1024.0, DeadKind::Skeleton);
    d.hp = 1;
    game.skeletons.push(d);
    game.arrows_flying.push(ashenfort::sim::war::Arrow { x: 1600.0, y: 1024.0, vx: 0.0, vy: 0.0, left: 1, iron: true, bolt: false, more: 0.0, shell: false, thunder: false, from: u16::MAX, by: Some(id) });
    game.soldiers[0].trained = 0.0;
    game.tick();
    assert!(game.skeletons.iter().all(|d| d.hp == 0) || game.skeletons.is_empty(), "felled");
    let gained = game.soldiers[0].trained;
    let kill = KILL_TRAIN_TICKS as f32 * game.drill_tick();
    assert!((gained - kill).abs() < 1e-4, "a kill's training: {gained} (one is {kill})");
}

/// Bowmen stop to shoot (the owner, 2026-12-07: "make the bowmen stand
/// still when kite attacking, i mean run stop shot, run stop shoot and so
/// on"): 15 of them on attack after a giant walking away east, kept from
/// falling, go after it by turns - standing, walking on, standing again -
/// and every arrow is loosed by one standing, none on the move.
#[test]
fn bowmen_stop_to_shoot() {
    let mut game = Game::with_world(World::blank(2048), 5);
    (game.autonomy, game.locks_off, game.camping) = (false, true, false);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1000.5, y: 1024.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_garrison = true;
    let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 920.5, y: 1124.5, dx: 0.0, dy: -1.0 }).unwrap();
    game.apply(Command::Hire(g, 15, Arm::Bow)).unwrap();
    let c = game.companies[0].id;
    game.apply(Command::Form(c, (1200.0, 1024.0), (1.0, 0.0), 5)).unwrap();
    for _ in 0..1_500 {
        game.tick();
    }
    game.apply(Command::Order(c, Order::Attack)).unwrap();
    game.skeletons.push(Skeleton::new(10_000, 1280.0, 1024.0, DeadKind::Giant));
    let (mut loosed, mut on_the_move, mut stops, mut stood) = (0, Vec::new(), 0, false);
    let mut was: Vec<(u32, f32, f32, u8)> = game.soldiers.iter().map(|s| (s.id, s.x, s.y, s.arrows)).collect();
    let mut anchor = game.company(c).unwrap().anchor;
    for t in 0..1_500 {
        for d in game.skeletons.iter_mut() {
            (d.x, d.y, d.hp, d.wait) = (1280.0 + t as f32 * 0.25, 1024.0, 40, u16::MAX);
        }
        game.tick();
        for s in &game.soldiers {
            let Some(&(_, x, y, arrows)) = was.iter().find(|w| w.0 == s.id) else { continue };
            if s.arrows < arrows {
                loosed += 1;
                if (s.x - x).hypot(s.y - y) > s.pace() * 0.5 {
                    on_the_move.push((t, s.id));
                }
            }
        }
        let now = game.company(c).unwrap().anchor;
        let still = now == anchor;
        stops += (still && !stood) as u32;
        (stood, anchor) = (still, now);
        was = game.soldiers.iter().map(|s| (s.id, s.x, s.y, s.arrows)).collect();
    }
    println!("{loosed} arrows, {} on the move, {stops} stops, the company at {:?}", on_the_move.len(), game.company(c).unwrap().anchor);
    assert!(game.company(c).unwrap().anchor.0 > 1400.0, "went after it: at {:?}", game.company(c).unwrap().anchor);
    assert!(loosed >= 150, "shot at it all the way: {loosed} arrows");
    assert!(on_the_move.is_empty(), "{} of {loosed} arrows loosed on the move (tick, soldier): {:?}", on_the_move.len(), &on_the_move[..on_the_move.len().min(10)]);
    assert!(stops >= 8, "stood to shoot again and again: {stops} stops");
}

/// Sent a short way back with the dead upon it (the owner, 2026-12-16:
/// "When I move, I want it to move"): the company is on its way the next
/// tick, steps back without a stop, still facing them - its ranks never
/// wheeling about through themselves - and none of its blades chases.
#[test]
fn a_company_steps_back_facing_the_dead() {
    let (mut game, c) = battle(Order::Hold);
    for _ in 0..20 {
        game.tick();
    }
    game.apply(Command::Move(c, (1080.0, 1024.0))).unwrap();
    let mut last = game.company(c).unwrap().anchor.0;
    let mut there = None;
    for t in 0..400 {
        game.tick();
        let co = game.company(c).unwrap();
        assert_eq!(co.facing, (1.0, 0.0), "tick {t}: still facing the dead");
        if there.is_none() {
            assert!(co.anchor.0 < last, "tick {t}: stepping back, not stopped at {:?}", co.anchor);
            assert!(!game.soldiers.iter().any(|s| s.loose), "tick {t}: a blade broke off to fight");
        }
        last = co.anchor.0;
        if there.is_none() && co.anchor == (1080.0, 1024.0) {
            there = Some(t);
        }
    }
    assert!(there.is_some_and(|t| t < 200), "there by tick {there:?}");
}

/// FALL BACK (Alt with the right click): a company runs back - sooner there
/// than sent back plainly - and stands there facing the way it faced.
#[test]
fn a_fall_back_runs_and_turns_to_the_dead_there() {
    let to = (850.0, 850.0);
    let arrive = |fall: bool| {
        let (mut game, c) = battle(Order::Hold);
        for _ in 0..20 {
            game.tick();
        }
        game.apply(if fall { Command::FallBack(c, to) } else { Command::Move(c, to) }).unwrap();
        let t = (0..1_000).find(|_| {
            game.tick();
            game.company(c).unwrap().anchor == to
        });
        (t, game.company(c).unwrap().facing, game.soldiers.len())
    };
    let (walked, _, _) = arrive(false);
    let (ran, facing, left) = arrive(true);
    println!("walked back in {walked:?} ticks, fell back in {ran:?}; {left} soldiers left");
    assert!(ran.is_some_and(|r| walked.is_none_or(|w| r * 10 < w * 9)), "fell back in {ran:?} ticks, walked in {walked:?}");
    assert_eq!(facing, (1.0, 0.0), "facing the dead it fell back from");
}

/// Bowmen face the mass of the dead, not the nearest one (2026-12-16: a
/// flanker turned the line 90 degrees from them): 15 facing north, one of
/// the dead close to the north-west, twenty further off to the east - they
/// turn east and shoot.
#[test]
fn bowmen_face_the_mass_of_the_dead() {
    let mut game = Game::with_world(World::blank(2048), 5);
    (game.autonomy, game.locks_off, game.camping) = (false, true, false);
    game.place_built(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: 1000.5, y: 1024.5, dx: 0.0, dy: 1.0 }).unwrap();
    game.debug.instant_garrison = true;
    let g = game.place_built(Pose { mirror: false, span: 0, kind: Kind::Garrison, x: 920.5, y: 1124.5, dx: 0.0, dy: -1.0 }).unwrap();
    game.apply(Command::Hire(g, 15, Arm::Bow)).unwrap();
    let c = game.companies[0].id;
    game.apply(Command::Form(c, (1200.0, 1024.0), (0.0, -1.0), 5)).unwrap();
    for _ in 0..1_500 {
        game.tick();
    }
    game.apply(Command::Order(c, Order::Hold)).unwrap();
    game.skeletons.push(Skeleton::new(10_000, 1165.0, 989.0, DeadKind::Skeleton));
    for k in 0..20 {
        game.skeletons.push(Skeleton::new(10_001 + k, 1275.0 + (k / 5) as f32 * 6.0, 1012.0 + (k % 5) as f32 * 6.0, DeadKind::Skeleton));
    }
    let arrows: u32 = game.soldiers.iter().map(|s| s.arrows as u32).sum();
    for d in game.skeletons.iter_mut() {
        d.wait = u16::MAX;
    }
    for _ in 0..120 {
        for d in game.skeletons.iter_mut() {
            d.hp = 40;
        }
        game.tick();
    }
    let facing = game.company(c).unwrap().facing;
    let shot = arrows - game.soldiers.iter().map(|s| s.arrows as u32).sum::<u32>();
    println!("facing {facing:?}, {shot} arrows");
    assert!(facing.0 > 0.8, "facing the twenty to the east: {facing:?}");
    assert!(shot >= 30, "shooting: {shot} arrows");
}
