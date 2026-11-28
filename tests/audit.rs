//! The audit (2026-11-24, `dokumentation/audit-2026-11-24.md`): a whole game
//! nobody plays, checked as it runs for what should never be - a villager
//! whose home or job is no such building, counts that do not add up, the
//! town's stock against what the stores hold, jumps, someone deep in water,
//! the dead standing still, sites that do not get on, the hungry beside
//! food. Each kind of finding is counted, with its first case.
//!
//! Not part of the suite (it finds things): run it with
//! `SEED=3 DAYS=45 RAIDS=1 LAYOUT=valley cargo test --release --test audit -- --ignored --nocapture`
//! (LAYOUT open, valley or passes; SIZE the map's side; LOAD_DAY saves and
//! loads the game on that day and plays on; SMITH=day marks a woodwright
//! that morning and prints when it stands and makes its first wooden arms,
//! and from then plays as a player would: the nearest coal and iron mines
//! and a town planner by each, and a planner more in the town for every
//! 150 people (PLAYER lines);
//! WALLS=day puts a stone wall
//! round nine houses in ten that morning, built, a tower at each of its
//! eight joints and one in the town for every 25 houses where they stand
//! thickest, and from then prints a line a day - EACH: the army, the
//! dead by kind, deaths, burnt and smashed; GATES: the gatehouses and
//! sections standing; CAME IN: how the dead crossed the ring, by kind;
//! DEEDS: who killed and set alight, inside the ring or out; WHERE: the
//! 40 px squares most crossed in. Each raid as it rises: RAID.)
use final_defense::config::*;
use final_defense::sim::building::{Kind, Pose, NONE};
use final_defense::sim::npc::{Cargo, State};
use final_defense::sim::war::Duty;
use final_defense::sim::Setup;
use final_defense::save;
use final_defense::ui::Session;
use final_defense::world::*;
use std::collections::{BTreeMap, HashMap};

fn env<T: std::str::FromStr>(k: &str, d: T) -> T {
    std::env::var(k).ok().and_then(|v| v.parse().ok()).unwrap_or(d)
}

struct Log {
    seen: BTreeMap<String, (u32, String, u32)>,
}
impl Log {
    fn hit(&mut self, key: &str, day: u32, detail: impl FnOnce() -> String) {
        let e = self.seen.entry(key.to_string()).or_insert_with(|| (0, String::new(), day));
        if e.0 == 0 {
            e.1 = detail();
        }
        e.0 += 1;
    }
}

#[test]
#[ignore = "a long look for bugs, not a check: see the file's head"]
fn audit() {
    let (seed, days, raids, size): (u64, u32, u32, usize) = (env("SEED", 1), env("DAYS", 30), env("RAIDS", 1), env("SIZE", 2048));
    let layout = match std::env::var("LAYOUT").unwrap_or_default().as_str() {
        "valley" => Layout::Valley,
        "passes" => Layout::Passes,
        _ => Layout::Open,
    };
    let mut sess = Session::start(&Setup { layout, size, seed, wave_later: 0 });
    let load_day: u32 = env("LOAD_DAY", 0);
    let mut loaded = false;
    let game = &mut sess.game;
    game.raids = raids == 1;
    game.stand_in = true;
    let c = size as f32 / 2.0;
    let (sx, sy) = game.world.start();
    let at = if layout == Layout::Open { (c, c) } else { (sx, sy) };
    if game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: at.0.floor() + 0.5, y: at.1.floor() + 0.5, dx: 0.0, dy: 1.0 }).is_err() {
        game.place(Pose { mirror: false, span: 0, kind: Kind::TownHall, x: c, y: c, dx: 0.0, dy: 1.0 }).expect("hall");
    }
    let mut log = Log { seen: BTreeMap::new() };
    let mut last: HashMap<u32, (f32, f32, State)> = HashMap::new();
    let mut slast: HashMap<u32, (f32, f32, bool, Duty)> = HashMap::new();
    // Each villager as last seen, to say who it was that starved.
    let mut was: HashMap<u32, (u8, bool, State, f32, f32, u32, u16, u16)> = HashMap::new();
    let mut starved = 0;
    let mut mapped = false;
    let walls_day: u32 = env("WALLS", 0);
    let smith_day: u32 = env("SMITH", 0);
    let mut wave_from: Option<u32> = None;
    let mut next_dead: u32;
    let mut smith: Option<(u16, bool, bool)> = None;
    let mut played = false;
    let mut walled = false;
    // The ring walled round (its middle, its radius); each of the dead's
    // side of it last tick; how they came in, and who did what inside and out.
    let mut ring: Option<((f32, f32), f32)> = None;
    let mut side: HashMap<u32, bool> = HashMap::new();
    let mut came_in: BTreeMap<String, u32> = BTreeMap::new();
    let mut crossed: HashMap<u32, (f32, f32)> = HashMap::new();
    let mut counted: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut gaps: BTreeMap<(i32, i32), u32> = BTreeMap::new();
    let mut deeds: BTreeMap<String, u32> = BTreeMap::new();
    let mut burning: std::collections::HashSet<usize> = std::collections::HashSet::new();
    let mut killed_before = 0;
    let mut people_at: HashMap<u32, (f32, f32)> = HashMap::new();
    let mut risen: std::collections::HashSet<u32> = std::collections::HashSet::new();
    let mut raids_seen = 0;
    let mut rose: HashMap<u32, (u64, f32, f32, bool)> = HashMap::new();
    let mut world = [[0i64; 4]; GOODS];
    let mut used_before = [0i64; GOODS];
    let mut vanished = [0i64; GOODS];
    let mut carried: HashMap<u32, (Cargo, u8, State)> = HashMap::new();
    let mut users: HashMap<usize, [u32; GOODS]> = HashMap::new();
    // (id) -> (pos, tick since when it has stood there, state)
    let mut stood: HashMap<u32, ((f32, f32), u64)> = HashMap::new();
    let mut sk_stood: HashMap<u32, ((f32, f32), u64)> = HashMap::new();
    let mut site_seen: HashMap<u16, (u32, u32, u32)> = HashMap::new(); // index -> (serial, day first seen, last progress)
    let mut day = sess.game.clock.day();
    let total = days as u64 * DAY_TICKS as u64;
    for _ in 0..total {
        if load_day > 0 && !loaded && sess.game.clock.day() >= load_day {
            loaded = true;
            let bytes = save::encode(&sess);
            sess = save::decode(&bytes).expect("the save loads");
            eprintln!("LOADED at day {}", sess.game.clock.day());
        }
        let game = &mut sess.game;
        next_dead = game.next_skeleton;
        game.tick();
        // SMITH=day: that morning a woodwright (the weaponsmith till
        // 2026-11-26, iron only since) marked out in the town, as
        // a player would; SMITH lines when it stands and when its first
        // wooden arms are made (the owner, 2026-11-26: built by midsummer
        // in Y1, wooden arms at least).
        if smith_day > 0 && smith.is_none() && game.clock.day() >= smith_day && game.clock.day_frac() > 0.3 {
            if let Some(hall) = game.hall.and_then(|h| game.buildings[h as usize].as_ref()).map(|b| (b.pose.x, b.pose.y)) {
                let before = game.buildings.len();
                let ok = game.found_in_town(Kind::Woodwright, hall, (48.0, 160.0));
                let i = (0..game.buildings.len() as u16).rev().find(|&i| game.buildings[i as usize].as_ref().is_some_and(|b| b.kind() == Kind::Woodwright));
                eprintln!("SMITH day {} marked {ok} ({} buildings before), wood {} stone {}", game.clock.day(), before, game.wood, game.stone);
                smith = i.map(|i| (i, false, false)).or(Some((NONE, true, true)));
            }
        }
        // And as a player would from then (the owner, 2026-11-26: "just
        // always build out the closest iron and coal mine; build town
        // planner buildings during the test"): the coal and iron mines
        // nearest the hall, wherever they are, a town planner by each, and
        // one more planner in the town for every 150 people, up to six.
        if smith_day > 0 && game.clock.day() >= smith_day && game.clock.day_frac() > 0.3 && let Some(hall) = game.hall.and_then(|h| game.buildings[h as usize].as_ref()).map(|b| (b.pose.x, b.pose.y)) {
            let ring = |game: &mut final_defense::sim::Game, kind: Kind, at: (f32, f32), r: (f32, f32)| -> Option<(f32, f32)> {
                (0..64).find_map(|k| {
                    let (rad, a) = (r.0 + (r.1 - r.0) * (k / 16) as f32 / 3.0, k as f32 * 0.3927);
                    let (x, y) = ((at.0 + rad * a.cos()).floor() + 0.5, (at.1 + rad * a.sin()).floor() + 0.5);
                    let (dx, dy) = ((hall.0 - x) / (hall.0 - x).hypot(hall.1 - y).max(1.0), (hall.1 - y) / (hall.0 - x).hypot(hall.1 - y).max(1.0));
                    game.place(Pose { mirror: false, span: 0, kind, x, y, dx, dy }).ok().map(|_| (x, y))
                })
            };
            if !played {
                played = true;
                for kind in [Kind::CoalMine, Kind::IronMine] {
                    let ore = kind.quarries().unwrap();
                    let mut nodes: Vec<(f32, f32)> = game.world.nodes.iter().filter(|n| n.2 == ore).map(|n| (n.0, n.1)).collect();
                    nodes.sort_by(|a, b| (a.0 - hall.0).hypot(a.1 - hall.1).total_cmp(&(b.0 - hall.0).hypot(b.1 - hall.1)));
                    let placed = nodes.iter().find_map(|&(x, y)| {
                        [(0.0, 1.0), (1.0, 0.0), (0.0, -1.0), (-1.0, 0.0)].iter().find_map(|&(dx, dy)| game.place(Pose { mirror: false, span: 0, kind, x: x.floor() + 0.5, y: y.floor() + 0.5, dx, dy }).ok().map(|_| (x, y)))
                    });
                    let planner = placed.and_then(|at| ring(game, Kind::TownPlanner, at, (50.0, 140.0)));
                    eprintln!("PLAYER day {}: {kind:?} at {placed:?}, {:.0} px from the hall, a town planner at {planner:?}", game.clock.day(), placed.map_or(0.0, |p| (p.0 - hall.0).hypot(p.1 - hall.1)));
                }
            }
            let planners = game.buildings.iter().flatten().filter(|b| b.kind() == Kind::TownPlanner).count();
            let want = (2 + (game.npcs.len() / 150)).min(6);
            if planners < want && game.clock.tick.is_multiple_of(200) {
                let at = ring(game, Kind::TownPlanner, hall, (150.0, 320.0));
                eprintln!("PLAYER day {}: a town planner in the town at {at:?} ({} people)", game.clock.day(), game.npcs.len());
            }
        }
        if let Some((i, built, made)) = smith.as_mut()
            && let Some(b) = game.buildings.get(*i as usize).and_then(|b| b.as_ref())
        {
            if !*built && b.built {
                *built = true;
                eprintln!("SMITH built day {} ({:.2} of the year)", game.clock.day(), game.clock.year_frac());
            }
            let arms: u32 = [Cargo::Shields, Cargo::WoodSpears, Cargo::WoodShields].iter().map(|&c| game.count(c)).sum();
            if *built && !*made && arms > 0 {
                *made = true;
                eprintln!("SMITH first wooden arms day {} ({:.2} of the year): {arms}", game.clock.day(), game.clock.year_frac());
            }
        }
        // WALLS=day: that morning a stone wall all round the town, built
        // at once, its ring 60 px out past nine houses in ten, in
        // eight bent lengths, a tower at each joint (the stand-in mans
        // them as it does its garrisons).
        if walls_day > 0 && !walled && game.clock.day() >= walls_day {
            walled = true;
            let today = game.clock.day();
            let hall = game.hall.and_then(|h| game.buildings[h as usize].as_ref()).map(|b| (b.pose.x, b.pose.y)).unwrap();
            // (Round nine houses in ten: outlying mines and lodges are left out.)
            let mut far: Vec<f32> = game.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| (b.pose.x - hall.0).hypot(b.pose.y - hall.1)).collect();
            far.sort_by(|a, b| a.total_cmp(b));
            let r = far.get(far.len() * 9 / 10).copied().unwrap_or(200.0) + 60.0;
            ring = Some((hall, r));
            let at = |k: f32| (hall.0 + (k * std::f32::consts::TAU / 8.0).cos() * r, hall.1 + (k * std::f32::consts::TAU / 8.0).sin() * r);
            let (mut lengths, mut towers) = (0, 0);
            for k in 0..8 {
                let plan = game.plan_line(Kind::StoneWall, at(k as f32), Some(at(k as f32 + 0.5)), at(k as f32 + 1.0), false);
                match game.place_line(plan, true) {
                    Ok(_) => lengths += 1,
                    Err(e) => eprintln!("WALL length {k}: {e}"),
                }
            }
            for k in 0..8 {
                let (x, y) = at(k as f32);
                let (dx, dy) = ((x - hall.0) / r, (y - hall.1) / r);
                if game.place_built(Pose { mirror: false, span: 0, kind: Kind::Tower, x: x.floor() + 0.5, y: y.floor() + 0.5, dx, dy }).is_ok() {
                    towers += 1;
                }
            }
            // And towers in the town where the houses stand thickest, one
            // for every 25 houses, 150 px apart at least: for the crows
            // that fly over the wall (the owner, 2026-11-26).
            let homes: Vec<(f32, f32)> = game.buildings.iter().flatten().filter(|b| b.kind().is_home()).map(|b| (b.pose.x, b.pose.y)).collect();
            let mut thick: Vec<(usize, (f32, f32))> = homes.iter().map(|&(x, y)| (homes.iter().filter(|&&(u, v)| (u - x).hypot(v - y) < 80.0).count(), (x, y))).collect();
            thick.sort_by(|a, b| b.0.cmp(&a.0));
            let (mut inner, mut stood): (usize, Vec<(f32, f32)>) = (0, Vec::new());
            for (_, (x, y)) in thick {
                if inner >= homes.len() / 25 + 1 || stood.iter().any(|&(u, v)| (u - x).hypot(v - y) < 150.0) {
                    continue;
                }
                // (Beside the houses there: the first spot free round them.)
                let spot = (0..48).map(|k| (x + ((k as f32 * 0.79).cos()) * (24.0 + (k / 8) as f32 * 8.0), y + ((k as f32 * 0.79).sin()) * (24.0 + (k / 8) as f32 * 8.0)))
                    .find(|&(u, v)| game.place_built(Pose { mirror: false, span: 0, kind: Kind::Tower, x: u.floor() + 0.5, y: v.floor() + 0.5, dx: 0.0, dy: 1.0 }).is_ok());
                if let Some(p) = spot {
                    stood.push(p);
                    inner += 1;
                }
            }
            eprintln!("WALLS on day {today}: a ring of {r:.0} px round the hall, {lengths} of 8 lengths, {towers} towers on it and {inner} in the town, {} sections and gates", game.lines.iter().flatten().map(|l| l.sections.len() + l.gates.len()).sum::<usize>());
        }
        let tick = game.clock.tick;
        let today = game.clock.day();
        let w = &game.world;
        let n = w.size as i32;
        // --- every tick: what there is of each good, wherever it lies ------
        // In the stores, waiting where it was made, in someone's hands or
        // cart: a good that leaves all three without being counted as used
        // (`Game::tally`) has vanished.
        {
            // (As `Game::count` has it, counted here by hand - and what is
            // in use beside it: carts out, arms drawn, `Game::in_use`.)
            let mut now = [[0i64; 4]; GOODS];
            for c in Cargo::ALL {
                now[c as usize][0] = game.stock(c) as i64;
                now[c as usize][3] = game.in_use(c) as i64;
            }
            for b in game.buildings.iter().flatten() {
                for (c, n) in game.held(b) {
                    now[c as usize][1] += n as i64;
                }
                now[Cargo::Wood as usize][1] += b.felled as i64;
            }
            for p in game.npcs.iter().filter(|p| p.carry > 0 && !p.guest && !p.home_load) {
                now[p.cargo as usize][2] += p.carry as i64;
            }
            // What each user was handed this tick: a site its wood, a house
            // its food and fuel, a workshop what it works on, a market its stock.
            let mut handed = [0i64; GOODS];
            for (i, b) in game.buildings.iter().enumerate() {
                let Some(b) = b.as_ref().filter(|b| !(b.kind().is_store() && (b.built || game.hall == Some(i as u16)))) else {
                    users.remove(&i);
                    continue;
                };
                let from = if b.built { game.batch(i as u16).map(|(r, _)| r.0) } else { None };
                let mut has = b.goods;
                if let Some(c) = from {
                    has[c as usize] += b.input as u32;
                }
                if let Some(had) = users.get(&i) {
                    for k in 0..GOODS {
                        handed[k] += (has[k] as i64 - had[k] as i64).max(0);
                    }
                }
                users.insert(i, has);
            }
            for c in Cargo::ALL {
                let k = c as usize;
                let (was_all, is_all) = (world[k].iter().sum::<i64>(), now[k].iter().sum::<i64>());
                let used = game.flow[k][1] as i64;
                // (The day's count starts again at midnight.)
                let spent = if used >= used_before[k] { used - used_before[k] } else { used };
                let gone = was_all - is_all - spent - handed[k];
                if gone > 0 && tick > 1 {
                    vanished[k] += gone;
                    log.hit(&format!("vanished: {c:?}"), today, || {
                        let who: Vec<String> = game.npcs.iter().filter_map(|p| carried.get(&p.id).filter(|w| w.0 == c && (p.cargo != c || p.carry < w.1)).map(|w| format!("npc {} had {} now {} {:?}, {:?} -> {:?} at {:?} job {:?} cart {}", p.id, w.1, p.carry, p.cargo, w.2, p.state, game.buildings.get(p.at as usize).and_then(|b| b.as_ref()).map(|b| b.kind()), game.buildings.get(p.job as usize).and_then(|b| b.as_ref()).map(|b| b.kind()), p.cart))).collect();
                        let lost: Vec<u32> = carried.iter().filter(|(id, w)| w.0 == c && !game.npcs.iter().any(|p| p.id == **id)).map(|(id, _)| *id).collect();
                        format!("{gone} gone: stores {} -> {}, where made {} -> {}, carried {} -> {}, in use {} -> {}, used {spent}, handed to users {}; {who:?}; carriers gone {lost:?}", world[k][0], now[k][0], world[k][1], now[k][1], world[k][2], now[k][2], world[k][3], now[k][3], handed[k])
                    });
                }
                used_before[k] = used;
            }
            world = now;
            carried.clear();
            carried.extend(game.npcs.iter().filter(|p| p.carry > 0 && !p.guest && !p.home_load).map(|p| (p.id, (p.cargo, p.carry, p.state))));
        }
        // --- each raid as it rises: its size, giants and necromancers ------
        if game.raids_sent != raids_seen {
            raids_seen = game.raids_sent;
            // (What this raid brought, kind by kind: the dead that rose this
            // tick - none a necromancer raised before; and the day counted
            // from the first raid.)
            {
                use final_defense::sim::dead::DeadKind;
                let first = *wave_from.get_or_insert(today);
                let new: Vec<_> = game.skeletons.iter().filter(|d| d.id >= next_dead).collect();
                let by = |k: DeadKind| new.iter().filter(|d| d.kind == k).count();
                eprintln!("WAVE {} day {} (+{} from the first): {} in all - skeletons {} armoured {} giants {} hounds {} crows {} bloated {} necromancers {}", raids_seen, today, today - first, new.len(), by(DeadKind::Skeleton), by(DeadKind::Armoured), by(DeadKind::Giant), by(DeadKind::Hound), by(DeadKind::Crow), by(DeadKind::Bloated), by(DeadKind::Necromancer));
            }
            let count = |k: final_defense::sim::dead::DeadKind| game.skeletons.iter().filter(|d| d.kind == k).count();
            eprintln!("RAID {} day {} (year {:.2}): {} people, {} of the dead on the map - giants {} necromancers {}", raids_seen, today, game.years_in(today), game.npcs.len() + game.soldiers.len(), game.skeletons.len(), count(final_defense::sim::dead::DeadKind::Giant), count(final_defense::sim::dead::DeadKind::Necromancer));
        }
        // --- every tick: where each of the dead first stands ---------------
        // (The owner, 2026-11-25: every enemy rises on the map's border.)
        for d in &game.skeletons {
            if risen.insert(d.id) {
                rose.insert(d.id, (tick, d.x, d.y, game.dead_far.as_ref().is_some_and(|f| f.reaches(d.x, d.y))));
                let edge = d.x.min(d.y).min(n as f32 - d.x).min(n as f32 - d.y);
                if edge > 60.0 {
                    let necro = game.skeletons.iter().filter(|o| o.kind == final_defense::sim::dead::DeadKind::Necromancer).map(|o| (o.x - d.x).hypot(o.y - d.y)).fold(f32::MAX, f32::min);
                    log.hit(&format!("one of the dead rose away from the map's edge: {:?}{}", d.kind, if necro < 60.0 { ", by a necromancer" } else { "" }), today, || format!("dead {} at ({:.0},{:.0}), {edge:.0} px from the edge, the nearest necromancer {necro:.0} px off, raid from {:?}", d.id, d.x, d.y, game.raid_from));
                }
            }
        }
        // --- every tick: who starved, jumps, positions --------------------
        // (The ring: how each of the dead came in, who kills and burns where.)
        if let Some((c, r)) = ring {
            use final_defense::sim::dead::DeadKind;
            let within = |x: f32, y: f32| (x - c.0).hypot(y - c.1) < r - 12.0;
            for d in &game.skeletons {
                let dist = (d.x - c.0).hypot(d.y - c.1);
                // (Where it first came within the ring; counted once, when 60 px inside.)
                if dist < r {
                    crossed.entry(d.id).or_insert((d.x, d.y));
                }
                let now_in = dist < r - 60.0;
                if side.insert(d.id, now_in) != Some(true) && now_in && counted.insert(d.id) {
                    let (cx, cy) = crossed.get(&d.id).copied().unwrap_or((d.x, d.y));
                    let i = game.world.idx(cx as usize, cy as usize);
                    let cover = game.world.cover[i];
                    let on = if d.kind == DeadKind::Crow { "flew" } else if cover == M_GATE { "a gate" } else if is_wall(cover) { "over a wall" } else {
                        // (Through a gap: the nearest built wall piece within 30 px, or none.)
                        let near = game.lines.iter().flatten().flat_map(|l| l.sections.iter().chain(&l.gates)).any(|&k| game.buildings[k as usize].as_ref().is_some_and(|b| b.built && b.line.as_deref().is_some_and(|p| (-15..=15).any(|dy| (-15..=15).any(|dx| p.holds(cx as i32 + dx, cy as i32 + dy))))));
                        if near { "by a wall's foot" } else { "where no wall stands" }
                    };
                    *came_in.entry(format!("{:?} {on}", d.kind)).or_default() += 1;
                    if on == "where no wall stands" || on == "by a wall's foot" {
                        *gaps.entry(((cx / 40.0) as i32 * 40, (cy / 40.0) as i32 * 40)).or_default() += 1;
                    }
                }
            }
            if game.killed > killed_before {
                for (id, &(x, y)) in &people_at {
                    if !game.npcs.iter().any(|p| p.id == *id) {
                        let k = game.skeletons.iter().min_by(|a, b| (a.x - x).hypot(a.y - y).total_cmp(&(b.x - x).hypot(b.y - y))).map_or("?".to_string(), |d| format!("{:?}", d.kind));
                        *deeds.entry(format!("killed {} by {k}", if within(x, y) { "inside" } else { "outside" })).or_default() += 1;
                    }
                }
                killed_before = game.killed;
            }
            people_at.clear();
            people_at.extend(game.npcs.iter().map(|p| (p.id, (p.x, p.y))));
            for (i, b) in game.buildings.iter().enumerate() {
                let Some(b) = b.as_ref().filter(|b| b.burning > 0) else { continue };
                if burning.insert(i) {
                    let k = game.skeletons.iter().min_by(|a, d| (a.x - b.pose.x).hypot(a.y - b.pose.y).total_cmp(&(d.x - b.pose.x).hypot(d.y - b.pose.y))).map_or("?".to_string(), |d| format!("{:?}", d.kind));
                    *deeds.entry(format!("set alight {} by {k}", if within(b.pose.x, b.pose.y) { "inside" } else { "outside" })).or_default() += 1;
                }
            }
        }
        if game.starved > starved {
            starved = game.starved;
            for (id, w) in was.iter().filter(|(id, _)| !game.npcs.iter().any(|p| p.id == **id)) {
                let kind_of = |i: u16| game.buildings.get(i as usize).and_then(|b| b.as_ref()).map(|b| b.kind());
                log.hit(&format!("starved (or gone with it): hunger {} the tick before, guest {}, {:?}", w.0, w.1, w.2), today, || format!("npc {id} at ({:.0},{:.0}) fed day {} home {:?} job {:?} edible {}", w.3, w.4, w.5, kind_of(w.6), kind_of(w.7), game.edible()));
            }
        }
        was.clear();
        was.extend(game.npcs.iter().map(|p| (p.id, (p.hunger, p.guest, p.state, p.x, p.y, p.fed_day, p.home, p.job))));
        if tick % 50 == 0 {
            last.retain(|id, _| game.npcs.iter().any(|p| p.id == *id));
            slast.retain(|id, _| game.soldiers.iter().any(|p| p.id == *id));
        }
        for p in &game.npcs {
            if !(p.x.is_finite() && p.y.is_finite()) || p.x < 0.0 || p.y < 0.0 || p.x >= n as f32 || p.y >= n as f32 {
                log.hit("npc off the map or NaN", today, || format!("npc {} at ({}, {}) state {:?}", p.id, p.x, p.y, p.state));
                continue;
            }
            if let Some(&(lx, ly, was_doing)) = last.get(&p.id) {
                let d = (p.x - lx).hypot(p.y - ly);
                let lim = 6.0 * p.lod.max(1) as f32;
                if d > lim {
                    let key = format!("npc jump >{lim:.0}px: {was_doing:?} -> {:?}", p.state);
                    log.hit(&key, today, || {
                        // (Onto whose door, if a door it is.)
                        let door = game.buildings.iter().enumerate().filter_map(|(j, b)| b.as_ref().map(|b| (j, b))).find(|(_, b)| (b.door.0 as f32 - p.x).hypot(b.door.1 as f32 - p.y) < 3.0).map(|(j, b)| format!("{:?} {j} at ({:.0},{:.0}) facing ({:.2},{:.2}) built {}", b.kind(), b.pose.x, b.pose.y, b.pose.dx, b.pose.dy, b.built));
                        format!("npc {} {:.1}px ({:.0},{:.0})->({:.0},{:.0}), {was_doing:?} the tick before, lod {} cart {} job {:?} at {:?} onto the door of {door:?}", p.id, d, lx, ly, p.x, p.y, p.lod, p.cart, game.buildings.get(p.job as usize).and_then(|b| b.as_ref()).map(|b| b.kind()), game.buildings.get(p.at as usize).and_then(|b| b.as_ref()).map(|b| b.kind()))
                    });
                }
            }
            last.insert(p.id, (p.x, p.y, p.state));
        }
        for s in &game.soldiers {
            if let Some(&(lx, ly, seen, was)) = slast.get(&s.id) {
                let d = (s.x - lx).hypot(s.y - ly);
                // (In sight before and after: one indoors comes out of a
                // door, the front or the drill yard's, wherever they went in.)
                if d > 8.0 && seen && s.visible() {
                    let key = format!("soldier jump: {was:?} -> {:?}", s.duty);
                    log.hit(&key, today, || format!("soldier {} {:.1}px ({:.0},{:.0})->({:.0},{:.0}) arm {:?} recruit {} merc {} company {} garrison {:?}", s.id, d, lx, ly, s.x, s.y, s.arm, s.recruit, s.merc, s.company, game.buildings.get(s.garrison as usize).and_then(|b| b.as_ref()).map(|b| (b.kind(), b.pose.x, b.pose.y, b.door))));
                }
            }
            slast.insert(s.id, (s.x, s.y, s.visible(), s.duty));
        }
        if tick % 200 != 0 {
            continue;
        }
        // --- every 200 ticks ----------------------------------------------
        let kind_of = |i: u16| game.buildings.get(i as usize).and_then(|b| b.as_ref()).map(|b| b.kind());
        // Dangling references and counts.
        let mut jobs: HashMap<u16, u32> = HashMap::new();
        let mut homes: HashMap<u16, u32> = HashMap::new();
        let (mut hand, mut horse) = (0u32, 0u32);
        for p in &game.npcs {
            if p.job != NONE {
                *jobs.entry(p.job).or_default() += 1;
                match game.buildings.get(p.job as usize).and_then(|b| b.as_ref()) {
                    None => log.hit("npc job points at no building", today, || format!("npc {} job {}", p.id, p.job)),
                    Some(b) if b.jobs() == 0 && b.kind() != Kind::TownHall => log.hit(&format!("npc job at a kind without jobs: {:?}", b.kind()), today, || format!("npc {} job {}", p.id, p.job)),
                    _ => {}
                }
            }
            if p.home != NONE {
                *homes.entry(p.home).or_default() += 1;
                match kind_of(p.home) {
                    None => log.hit("npc home points at no building", today, || format!("npc {} home {} state {:?}", p.id, p.home, p.state)),
                    Some(k) if !k.is_home() => log.hit(&format!("npc home is a {k:?}"), today, || format!("npc {} home {}", p.id, p.home)),
                    _ => {}
                }
            }
            if p.site != NONE {
                if kind_of(p.site).is_none() {
                    log.hit("npc site points at no building", today, || format!("npc {} site {} state {:?}", p.id, p.site, p.state));
                }
            }
            if p.mine_cart != NONE && kind_of(p.mine_cart).is_none() {
                log.hit("npc mine_cart points at no building", today, || format!("npc {} mine_cart {}", p.id, p.mine_cart));
            }
            hand += (p.cart == 1) as u32;
            horse += (p.cart == 2) as u32;
            // Where they stand.
            let (x, y) = (p.x as usize, p.y as usize);
            let i = w.idx(x, y);
            let (g, cv) = (w.ground[i], w.cover[i]);
            let fisher = kind_of(p.job) == Some(Kind::Dock);
            let deep = is_water(g) && !is_bridge(cv) && (-3i32..=3).all(|dy| (-3i32..=3).all(|dx| {
                let (qx, qy) = (x as i32 + dx, y as i32 + dy);
                w.inside(qx, qy) && { let k = w.idx(qx as usize, qy as usize); is_water(w.ground[k]) && !is_bridge(w.cover[k]) }
            }));
            if deep && !fisher && !matches!(p.state, State::Home | State::Tent) {
                log.hit(&format!("npc on open water: {:?}", p.state), today, || format!("npc {} at ({:.0},{:.0}) ground {g} cover {cv} job {:?} guest {}", p.id, p.x, p.y, kind_of(p.job), p.guest));
            }
            // (In the rock, 3 px of it all round: a cell at a mountain's
            // foot is open to walking with a few pixels of rock in it.)
            let rock = g == G_MOUNTAIN && (-3i32..=3).all(|dy| (-3i32..=3).all(|dx| w.inside(x as i32 + dx, y as i32 + dy) && w.ground[w.idx((x as i32 + dx) as usize, (y as i32 + dy) as usize)] == G_MOUNTAIN));
            if rock {
                log.hit(&format!("npc on a mountain: {:?}", p.state), today, || format!("npc {} at ({:.0},{:.0}) job {:?} guest {}", p.id, p.x, p.y, kind_of(p.job), p.guest));
            }
            // Standing still while meant to be walking.
            let walking = matches!(p.state, State::ToWork | State::ToSpot | State::ToForage | State::ToStones | State::ToPave | State::ToMow | State::ToStore | State::ToFetch | State::ToTent | State::ToPier | State::ToLoiter | State::ToHome | State::ToBuild | State::Arrive | State::Leave);
            let e = stood.entry(p.id).or_insert(((p.x, p.y), tick));
            if !walking || (p.x - e.0 .0).hypot(p.y - e.0 .1) > 1.0 {
                *e = ((p.x, p.y), tick);
            } else if tick - e.1 >= 2 * DAY_TICKS as u64 && (tick - e.1) % (DAY_TICKS as u64) < 200 {
                log.hit(&format!("npc stuck walking 2+ days: {:?}", p.state), today, || format!("npc {} at ({:.0},{:.0}) dest {:?} job {:?} hunger {} guest {} carry {} {:?}", p.id, p.x, p.y, kind_of(p.dest), kind_of(p.job), p.hunger, p.guest, p.carry, p.cargo));
            }
            if p.hunger >= 2 && !p.guest && game.edible() > game.npcs.len() as u32 * 3 {
                log.hit(&format!("npc hungry {}+ days beside food: {:?}", 2, p.state), today, || format!("npc {} hunger {} at ({:.0},{:.0}) home {:?} job {:?} edible {}", p.id, p.hunger, p.x, p.y, kind_of(p.home), kind_of(p.job), game.edible()));
            }
        }
        // (Soldiers' carts: none. Fire brigades' water carts count in carts_out.)
        if game.carts_out[1] != horse {
            log.hit("carts_out[horse] != horse carts in hand", today, || format!("counted {} in hand {}", game.carts_out[1], horse));
        }
        if game.carts_out[0] < hand {
            log.hit("carts_out[hand] < hand carts in hand", today, || format!("counted {} in hand {}", game.carts_out[0], hand));
        }
        if game.carts_out[0] > hand + 8 {
            log.hit("carts_out[hand] far above hand carts in hand", today, || format!("counted {} in hand {}", game.carts_out[0], hand));
        }
        let mut store_sum = [0u32; GOODS];
        for (i, b) in game.buildings.iter().enumerate() {
            let Some(b) = b else { continue };
            let i = i as u16;
            let k = b.kind();
            if b.built && k.is_store() || game.hall == Some(i) {
                for g in 0..GOODS {
                    store_sum[g] += b.goods[g];
                    if b.built && b.goods[g] > b.room(g) && b.room(g) > 0 {
                        log.hit(&format!("store over its room: {k:?}"), today, || format!("{k:?} {i} {:?} {} of {}", Cargo::ALL[g], b.goods[g], b.room(g)));
                    }
                    if b.built && b.goods[g] > 0 && b.room(g) == 0 {
                        log.hit(&format!("store holds what it has no room for: {k:?}"), today, || format!("{k:?} {i} {:?} {}", Cargo::ALL[g], b.goods[g]));
                    }
                }
            }
            let (j, h) = (jobs.get(&i).copied().unwrap_or(0), homes.get(&i).copied().unwrap_or(0));
            if b.workers as u32 != j {
                log.hit(&format!("workers count != villagers with the job: {k:?}"), today, || format!("{k:?} {i} workers {} actual {j} built {}", b.workers, b.built));
            }
            if b.workers > b.jobs() + if k == Kind::Farm { FARM_HELPERS } else { 0 } && k != Kind::TownHall && k != Kind::Logistics {
                log.hit(&format!("more workers than places: {k:?}"), today, || format!("{k:?} {i} workers {} jobs {}", b.workers, b.jobs()));
            }
            if k.is_home() && b.residents as u32 != h {
                log.hit(&format!("residents count != villagers with the home: {k:?}"), today, || format!("{k:?} {i} residents {} actual {h}", b.residents));
            }
            if k.fetches() {
                let out = game.npcs.iter().any(|p| p.mine_cart == i && p.cart == 1);
                if b.cart_away != out {
                    log.hit(&format!("workshop cart_away {} but cart in hand {}: {k:?}", b.cart_away, out), today, || format!("{k:?} {i} carts {}", b.goods[Cargo::Carts as usize]));
                }
                if b.goods[Cargo::Carts as usize] > 1 {
                    log.hit("workshop holds more than one cart", today, || format!("{k:?} {i} carts {}", b.goods[Cargo::Carts as usize]));
                }
            }
            if k.uses_tools() && b.goods[Cargo::Tools as usize] > TOOLS_PER_JOB * b.jobs() as u32 {
                log.hit("more tools than a workplace keeps", today, || format!("{k:?} {i} tools {} jobs {}", b.goods[Cargo::Tools as usize], b.jobs()));
            }
            // A site's door still where it was found when it was marked out.
            if !b.built && !k.is_yard() && !k.laid() && k != Kind::Logistics && b.pose.find_door(w) != Some(b.door) {
                log.hit(&format!("site's door is no longer the first free cell before it: {k:?}"), today, || {
                    let (cx, cy) = (b.door.0 as usize / CELL, b.door.1 as usize / CELL);
                    let cell: Vec<(u8, u8)> = (0..CELL * CELL).map(|j| w.idx(cx * CELL + j % CELL, cy * CELL + j / CELL)).map(|j| (w.ground[j], w.cover[j])).collect();
                    format!("{k:?} {i} at ({:.0},{:.0}) door {:?} now {:?} cell {cell:?}", b.pose.x, b.pose.y, b.door, b.pose.find_door(w))
                });
            }
            if b.built && !matches!(k, Kind::StoneWall | Kind::Moat | Kind::Bridge | Kind::Tent | Kind::CampFire | Kind::FirePit) {
                if let Some(f) = game.far.as_ref() {
                    if !f.reaches(b.door.0 as f32, b.door.1 as f32) && game.nav.cost_at(b.door.0 as i32 / CELL as i32, b.door.1 as i32 / CELL as i32) == 0 {
                        log.hit(&format!("built building's door out of the hall's reach: {k:?}"), today, || {
                            // (What lies on the door's cell, and who stands near.)
                            let (cx, cy) = (b.door.0 as usize / CELL, b.door.1 as usize / CELL);
                            let cell: Vec<(u8, u8)> = (0..CELL * CELL).map(|j| w.idx(cx * CELL + j % CELL, cy * CELL + j / CELL)).map(|j| (w.ground[j], w.cover[j])).collect();
                            let near: Vec<String> = game.buildings.iter().enumerate().filter_map(|(j, o)| o.as_ref().map(|o| (j, o))).filter(|(j, o)| *j != i as usize && (o.pose.x - b.door.0 as f32).hypot(o.pose.y - b.door.1 as f32) < 60.0).map(|(j, o)| format!("{:?} {j} ({:.0},{:.0}) built {}", o.kind(), o.pose.x, o.pose.y, o.built)).collect();
                            format!("{k:?} {i} at ({:.0},{:.0}) heading ({:.2},{:.2}) door {:?} workers {} cell (ground, cover) {cell:?} near {near:?}", b.pose.x, b.pose.y, b.pose.dx, b.pose.dy, b.door, b.workers)
                        });
                    }
                }
            }
            // A site that does not get on.
            if !b.built {
                let e = site_seen.entry(i).or_insert((b.serial, today, b.progress));
                if e.0 != b.serial {
                    *e = (b.serial, today, b.progress);
                }
                // (At noon, why: what it waits for, and whether its door can be walked to.)
                if today >= e.1 + 6 && tick % DAY_TICKS as u64 / 200 == DAY_TICKS as u64 / 400 {
                    let reach = game.far.as_ref().is_some_and(|f| f.reaches(b.door.0 as f32, b.door.1 as f32));
                    if k == Kind::Bridge && std::env::var("MAP").is_ok() && !mapped {
                        mapped = true;
                        for y in (b.pose.y as i32 - 44)..(b.pose.y as i32 + 44) {
                            let row: String = ((b.pose.x as i32 - 50)..(b.pose.x as i32 + 50)).map(|x| { let j = w.idx(x as usize, y as usize); if (x, y) == (b.door.0 as i32, b.door.1 as i32) { 'D' } else if w.canopy[j] != 0 { 'T' } else if w.cover[j] >= C_BUILDING { 'S' } else if is_water(w.ground[j]) { '~' } else if w.ground[j] == G_DITCH { 'd' } else { '.' } }).collect();
                            eprintln!("MAP {y:>4} {row}");
                        }
                    }
                    log.hit(&format!("old site at noon: {k:?} {:?}, door within the hall's reach {reach}", game.why(i)), today, || format!("{k:?} {i} at ({:.0},{:.0}) facing ({:.2},{:.2}) span {} door {:?} cost {} progress {} wood {} of {}", b.pose.x, b.pose.y, b.pose.dx, b.pose.dy, b.pose.span, b.door, game.nav.cost_at(b.door.0 as i32 / CELL as i32, b.door.1 as i32 / CELL as i32), b.progress, b.goods[Cargo::Wood as usize], k.wood_cost()) + &format!(" trees {} on it {:?}", b.trees, game.npcs.iter().filter(|p| p.site == i).map(|p| format!("{:?} at ({:.0},{:.0}) to ({:.0},{:.0})", p.state, p.x, p.y, p.tx, p.ty)).collect::<Vec<_>>()));
                }
                if today >= e.1 + 6 && today != day {
                    log.hit(&format!("site 6+ days old: {k:?}"), today, || format!("{k:?} {i} at ({:.0},{:.0}) progress {} of {} builders {} wood {} stone {} why {:?}", b.pose.x, b.pose.y, b.progress, k.build_work(), b.builders, b.goods[Cargo::Wood as usize], b.goods[Cargo::Stone as usize], game.why(i)));
                }
            } else {
                site_seen.remove(&i);
            }
        }
        for g in 0..GOODS {
            let c = Cargo::ALL[g];
            if game.stock(c) != store_sum[g] {
                log.hit(&format!("stock != sum of the stores: {c:?}"), today, || {
                    let unbuilt: Vec<String> = game.buildings.iter().enumerate().filter_map(|(i, b)| b.as_ref().map(|b| (i, b))).filter(|(i, b)| b.kind().is_store() && !b.built && game.hall != Some(*i as u16) && b.goods[g] > 0).map(|(i, b)| format!("{:?} {i} holds {}", b.kind(), b.goods[g])).collect();
                    format!("{c:?} stock {} stores {} tick {} unbuilt stores holding it: {unbuilt:?}", game.stock(c), store_sum[g], game.clock.tick)
                });
            }
        }
        // Soldiers and companies.
        for s in &game.soldiers {
            if s.company != final_defense::sim::war::NO_COMPANY && game.company(s.company).is_none() {
                log.hit("soldier's company does not exist", today, || format!("soldier {} company {}", s.id, s.company));
            }
            if kind_of(s.garrison).is_none() {
                log.hit("soldier's garrison does not exist", today, || format!("soldier {} garrison {} duty {:?}", s.id, s.garrison, s.duty));
            }
            let i = w.idx((s.x as usize).min(w.size - 1), (s.y as usize).min(w.size - 1));
            if is_water(w.ground[i]) && !is_bridge(w.cover[i]) && s.duty != Duty::Garrison {
                log.hit(&format!("soldier on open water: {:?}", s.duty), today, || format!("soldier {} at ({:.0},{:.0})", s.id, s.x, s.y));
            }
            if s.hunger >= 2 && game.edible() > game.npcs.len() as u32 * 3 {
                log.hit(&format!("soldier hungry 2+ days beside food: {:?}", s.duty), today, || format!("soldier {} hunger {} at ({:.0},{:.0}) merc {}", s.id, s.hunger, s.x, s.y, s.merc));
            }
        }
        for c in &game.companies {
            for m in &c.members {
                if !game.soldiers.iter().any(|s| s.id == *m) {
                    log.hit("company member is no soldier", today, || format!("company {} member {m}", c.id));
                }
            }
        }
        for (ci, camp) in game.war_camps.iter().enumerate() {
            for pc in &camp.pieces {
                if let Some(b) = pc.built {
                    match kind_of(b) {
                        Some(k) if k == pc.pose.kind => {}
                        other => log.hit("war camp piece points at the wrong building", today, || format!("camp {ci} piece {:?} -> {other:?}", pc.pose.kind)),
                    }
                }
            }
        }
        for h in &game.hauls {
            if kind_of(h.from).is_none() || kind_of(h.to).is_none() {
                log.hit("haul to or from no building", today, || format!("{:?} from {:?} to {:?}", h.cargo, kind_of(h.from), kind_of(h.to)));
            }
        }
        // The dead standing about.
        for d in &game.skeletons {
            let e = sk_stood.entry(d.id).or_insert(((d.x, d.y), tick));
            if (d.x - e.0 .0).hypot(d.y - e.0 .1) > 1.0 || d.striking {
                *e = ((d.x, d.y), tick);
            } else if tick - e.1 >= DAY_TICKS as u64 && (tick - e.1) % (DAY_TICKS as u64) < 200 {
                log.hit(&format!("one of the dead stood still a day: {:?}", d.kind), today, || {
                    // (What it is after, and what stands where it stands.)
                    let say = |i: u16| game.buildings.get(i as usize).and_then(|b| b.as_ref()).map(|b| format!("{:?} {i} at ({:.0},{:.0}) door {:?} built {} burning {}", b.kind(), b.pose.x, b.pose.y, b.door, b.built, b.burning));
                    format!("dead {} at ({:.0},{:.0}) rose {:?} (tick, x, y, its field reached it then; now tick {tick}, reaches {}) prey {:?} reached {} wait {} aim {:?} stands on {:?}, {} villagers and {} soldiers within 40 px", d.id, d.x, d.y, rose.get(&d.id), game.dead_far.as_ref().is_some_and(|f| f.reaches(d.x, d.y)), d.prey, d.reached, d.wait, say(d.aim), game.building_at(d.x, d.y).and_then(say), game.npcs.iter().filter(|p| (p.x - d.x).hypot(p.y - d.y) < 40.0).count(), game.soldiers.iter().filter(|p| (p.x - d.x).hypot(p.y - d.y) < 40.0).count())
                });
            }
            if d.x < 0.0 || d.y < 0.0 || d.x >= n as f32 || d.y >= n as f32 {
                log.hit("one of the dead off the map", today, || format!("dead {} at ({},{})", d.id, d.x, d.y));
            }
        }
        if today != day {
            day = today;
            // Every 10 days the iron's way to arms (the owner, 2026-11-26:
            // "when iron weapons"): each kind built and marked, and the goods.
            if today % 10 == 0 {
                let kinds = [Kind::Woodcutter, Kind::Mine, Kind::CoalMine, Kind::CharcoalBurner, Kind::IronMine, Kind::ClayPit, Kind::TileKiln, Kind::Smelter, Kind::Smithy, Kind::Woodwright, Kind::Weaponsmith, Kind::Arrowsmith];
                let of = |k: Kind, built: bool| game.buildings.iter().flatten().filter(|b| b.kind() == k && b.built == built).count();
                let line: Vec<String> = kinds.iter().map(|&k| format!("{} {}+{}", k.name(), of(k, true), of(k, false))).collect();
                let goods: Vec<String> = [Cargo::IronOre, Cargo::Coal, Cargo::Iron, Cargo::RoofTiles, Cargo::Tools, Cargo::Swords, Cargo::Mail, Cargo::Shields, Cargo::WoodSpears, Cargo::WoodShields, Cargo::Bows, Cargo::Arrows, Cargo::WoodArrows].iter().map(|&c| format!("{c:?} {}", game.count(c))).collect();
                eprintln!("IRON {today}: {} | {}", line.join(", "), goods.join(" "));
            }
            // From WALLS (or day 35), a line a day: the army, the dead by kind, what burns.
            if today >= walls_day.max(35) {
                use final_defense::sim::dead::DeadKind;
                let kinds: Vec<String> = [DeadKind::Skeleton, DeadKind::Armoured, DeadKind::Giant, DeadKind::Hound, DeadKind::Crow, DeadKind::Bloated, DeadKind::Necromancer].iter().map(|&k| format!("{:?} {}", k, game.skeletons.iter().filter(|d| d.kind == k).count())).collect();
                let hall = game.hall.and_then(|h| game.buildings[h as usize].as_ref()).map_or((0.0, 0.0), |b| (b.pose.x, b.pose.y));
                let inside = game.skeletons.iter().filter(|d| (d.x - hall.0).hypot(d.y - hall.1) < 400.0).count();
                let walls = game.lines.iter().flatten().map(|l| l.sections.iter().chain(&l.gates).filter(|&&i| game.buildings[i as usize].as_ref().is_some_and(|b| b.built)).count()).sum::<usize>();
                let towers = game.buildings.iter().flatten().filter(|b| b.built && b.kind() == Kind::Tower).count();
                let gates: Vec<&final_defense::sim::building::Building> = game.lines.iter().flatten().flat_map(|l| l.gates.iter()).filter_map(|&k| game.buildings[k as usize].as_ref()).collect();
                let all_gates: usize = game.lines.iter().flatten().map(|l| l.gates.len()).sum();
                eprintln!("GATES {today}: {} in the plan, {} standing, {} built, {} burning, {} sections standing of {}", all_gates, gates.len(), gates.iter().filter(|b| b.built).count(), gates.iter().filter(|b| b.burning > 0).count(), game.lines.iter().flatten().map(|l| l.sections.iter().filter(|&&k| game.buildings[k as usize].as_ref().is_some_and(|b| b.built)).count()).sum::<usize>(), game.lines.iter().flatten().map(|l| l.sections.len()).sum::<usize>());
                let manned = game.towers.iter().filter(|&&t| game.soldiers.iter().any(|s| s.garrison == t)).count();
                let mut top: Vec<_> = gaps.iter().collect();
                top.sort_by(|a, b| b.1.cmp(a.1));
                eprintln!("CAME IN {came_in:?}\nDEEDS {deeds:?}\nWHERE (40 px squares, most first) {:?}", &top[..top.len().min(8)]);
                eprintln!("EACH {today}: people {} soldiers {} | dead {} within 400 px of the hall {inside} [{}] | killed {} fallen {} starved {} burnt {} smashed {} | wall pieces standing {walls}, towers {towers} manned {manned} | food {} arrows {}", game.villagers(), game.soldiers.len(), game.skeletons.len(), kinds.join(", "), game.killed, game.fallen, game.starved, game.burnt, game.smashed, game.edible(), game.arrow_count().total());
            }
            if today % 5 == 0 || today == days {
                let paved = w.ground.iter().filter(|&&g| g == G_PAVED).count();
                eprintln!(
                    "DAY {today:>3} pop {:>4} npcs {:>4} homeless {:>3} houses {:>3} sites {:>2} soldiers {:>3} dead {:>3} | food {:>5} wood {:>4} stone {:>4} coal {:>4} iron {:>3} tools {:>3} | starved {} frozen {} killed {} fallen {} slain {} bodies {} foes {} | paved {paved} over {:?}",
                    game.villagers(),
                    game.npcs.len(),
                    game.homeless(),
                    game.buildings.iter().flatten().filter(|b| b.kind().is_home() && b.built).count(),
                    game.sites.len(),
                    game.soldiers.len(),
                    game.skeletons.len(),
                    game.edible(),
                    game.wood,
                    game.stone,
                    game.coal,
                    game.iron,
                    game.tools,
                    game.starved,
                    game.frozen,
                    game.killed,
                    game.fallen,
                    game.slain,
                    game.bodies.len(),
                    game.foes.len(),
                    game.over
                );
            }
        }
    }
    let game = &sess.game;
    // --- the end: what stands idle, and why -------------------------------
    let mut whys: BTreeMap<String, u32> = BTreeMap::new();
    let mut kinds: BTreeMap<String, (u32, u32, u32)> = BTreeMap::new();
    for (i, b) in game.buildings.iter().enumerate() {
        let Some(b) = b else { continue };
        let e = kinds.entry(format!("{:?}", b.kind())).or_default();
        e.0 += 1;
        e.1 += b.built as u32;
        e.2 += b.workers as u32;
        if let Some(why) = game.why(i as u16) {
            *whys.entry(format!("{:?} {:?}", b.kind(), why)).or_default() += 1;
        }
    }
    eprintln!("KINDS (count, built, workers): {kinds:?}");
    eprintln!("VANISHED (units of each good gone from stores, makers and hands without being used): {:?}", Cargo::ALL.iter().filter(|&&c| vanished[c as usize] > 0).map(|&c| (c, vanished[c as usize])).collect::<Vec<_>>());
    eprintln!("WHY: {whys:?}");
    eprintln!("FINDINGS seed {seed} layout {layout:?} raids {raids} days {days}:");
    for (k, (count, first, d)) in &log.seen {
        eprintln!("  [{count:>6}x, first day {d:>2}] {k}  e.g. {first}");
    }
}
