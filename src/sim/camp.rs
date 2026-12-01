//! A company's camp. From the evening a company out at its post, with none
//! of the dead in reach, plans a camp behind its line - tents round camp
//! fires, a kitchen tent (`Kind::FieldCamp`, its store) and a wood pile -
//! and its soldiers pitch it piece by piece, felling the trees on its ground
//! first. At night all but the watch sleep in the tents; the watch stands
//! round the camp, facing out. The company does not move off its post while
//! tents stand: it strikes them first. Left behind, its kitchen tent and
//! wood pile are emptied by the haulers and then taken down.

use super::Game;
use super::building::{Flow, Kind, Pose};
use super::npc::Cargo;
use super::war::{Duty, NO_COMPANY, Order, Soldier};
use crate::config::*;
use crate::world::*;

/// Sixteen ways round, for laying things out in a ring (no sin or cos in
/// the sim).
pub(crate) const ROUND: [(f32, f32); 16] = [
    (1.0, 0.0),
    (0.923_879_5, 0.382_683_43),
    (0.707_106_77, 0.707_106_77),
    (0.382_683_43, 0.923_879_5),
    (0.0, 1.0),
    (-0.382_683_43, 0.923_879_5),
    (-0.707_106_77, 0.707_106_77),
    (-0.923_879_5, 0.382_683_43),
    (-1.0, 0.0),
    (-0.923_879_5, -0.382_683_43),
    (-0.707_106_77, -0.707_106_77),
    (-0.382_683_43, -0.923_879_5),
    (0.0, -1.0),
    (0.382_683_43, -0.923_879_5),
    (0.707_106_77, -0.707_106_77),
    (0.923_879_5, -0.382_683_43),
];

/// Six ways round, each thirty degrees off the ways to a fire's neighbours
/// in the honeycomb of a camp's fires: where its ring of tents stands
/// (across, back).
const HEX: [(f32, f32); 6] = [(0.866_025_4, 0.5), (0.0, 1.0), (-0.866_025_4, 0.5), (-0.866_025_4, -0.5), (0.0, -1.0), (0.866_025_4, -0.5)];
/// A honeycomb row's depth, against the fires' spacing along it.
const HEX_ROW: f32 = 0.866_025_4;

/// The first `f` cells of a honeycomb, as (q, r): the middle, then ring
/// after ring round it, each walked the same way round - so the fires of a
/// camp keep together whatever their number.
fn hive(f: usize) -> Vec<(i32, i32)> {
    let mut cells = vec![(0, 0)];
    let mut k = 1;
    while cells.len() < f {
        let mut at = (k, 0);
        for (dq, dr) in [(-1, 1), (-1, 0), (0, -1), (1, -1), (1, 0), (0, 1)] {
            for _ in 0..k {
                at = (at.0 + dq, at.1 + dr);
                cells.push(at);
            }
        }
        k += 1;
    }
    cells.truncate(f);
    cells
}

/// The gaps between the rings of tents round a honeycomb's fires, where a
/// tent more fits: the hollow amid three neighbouring rings, as the three
/// cells about it. (Its tent's door looks out between the rings of the
/// second and third; between only two rings a tent would wall in a door.)
fn hive_gaps(cells: &[(i32, i32)]) -> Vec<[(i32, i32); 3]> {
    let has = |c: (i32, i32)| cells.contains(&c);
    let mut gaps = Vec::new();
    for &(q, r) in cells {
        for [b, c] in [[(q + 1, r), (q, r + 1)], [(q, r + 1), (q - 1, r + 1)]] {
            if has(b) && has(c) {
                gaps.push([(q, r), b, c]);
            }
        }
    }
    gaps
}

/// One thing a camp is to have: where it stands, the building once pitched,
/// whether it is done with (struck, or found blocked), and the tick till
/// which a soldier has it in hand.
#[derive(Clone, Copy, serde::Serialize, serde::Deserialize)]
pub struct Pitch {
    pub pose: Pose,
    pub built: Option<u16>,
    pub done: bool,
    pub taken: u64,
}

/// A company's camp.
#[derive(serde::Serialize, serde::Deserialize)]
pub struct Camp {
    /// The company's id; NO_COMPANY once it is left behind.
    pub company: u32,
    pub centre: (f32, f32),
    /// The day it was pitched; the radius of the fence it gets on its
    /// third day, and the way to its gap (toward the post).
    pub day: u32,
    pub ring: f32,
    pub gap: (f32, f32),
    /// The kitchen tent and wood pile first, then the fires, then the tents.
    pub pieces: Vec<Pitch>,
    /// The watch's posts, and the way each faces.
    pub posts: Vec<((f32, f32), (f32, f32))>,
    /// Coming down: the tents and fires are being struck.
    pub striking: bool,
    /// The night its fires were last lit (the day it began).
    pub lit: u32,
    /// The day it was left behind (u32::MAX while its company keeps it).
    pub left: u32,
    /// What has grown up round it while it stood (only for the look, drawn
    /// by `render::life::war_camp_pass`): a fence from its third day, a little
    /// watchtower at each watch post from its fifth, and crates and barrels
    /// collecting, a couple a day. And how far that has rotted away since it
    /// was left: 0 whole, 1 gone.
    pub fence: bool,
    pub towers: bool,
    pub clutter: u8,
    pub rot: f32,
}

impl Camp {
    /// Is every piece up (or done with)?
    pub fn pitched(&self) -> bool {
        self.pieces.iter().all(|p| p.built.is_some() || p.done)
    }

    /// Does a tent or fire of it stand?
    pub fn standing(&self) -> bool {
        self.pieces.iter().any(|p| p.built.is_some() && matches!(p.pose.kind, Kind::Tent | Kind::CampFire))
    }

    /// Its pitched buildings of one kind.
    pub fn built(&self, kind: Kind) -> impl Iterator<Item = u16> + '_ {
        self.pieces.iter().filter(move |p| p.pose.kind == kind).filter_map(|p| p.built)
    }
}

/// What a soldier is doing for the camp.
#[derive(Clone, Copy, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Work {
    Pitch(u16),
    Strike(u16),
    Wood,
}

/// How many of a company of `n` keep the watch in camp (the last of its
/// roll): in a ring round a big camp, by the fire in a small one.
fn watch_of(n: usize) -> usize {
    if n > WATCH_RING_FROM { (n / WATCH_EVERY).clamp(WATCH_LEAST, 16) } else { WATCH_SMALL.min(n) }
}

/// Where to stand to work on a piece: before its front.
fn stand_at(pose: &Pose) -> (f32, f32) {
    pose.world(0.0, pose.kind.front() + 2.0)
}

impl Game {
    /// The camp of company `id`, if it has one.
    pub fn camp_of(&self, id: u32) -> Option<usize> {
        self.war_camps.iter().position(|c| c.company == id && id != NO_COMPANY)
    }

    /// The kitchen tent of company `id`'s camp, pitched.
    pub(super) fn kitchen_of(&self, id: u32) -> Option<u16> {
        self.camp_of(id).and_then(|c| self.war_camps[c].built(Kind::FieldCamp).next())
    }

    /// The soldiers' night: from SOLDIER_LATE after the villagers' evening
    /// to SOLDIER_EARLY before their morning.
    pub(super) fn soldiers_night(&self) -> bool {
        let t = self.clock.day_frac();
        let (wake, evening, _) = self.clock.schedule();
        t >= evening + SOLDIER_LATE || t < wake - SOLDIER_EARLY
    }

    /// From the villagers' evening to their morning: time to make camp.
    fn camp_time(&self) -> bool {
        let t = self.clock.day_frac();
        let (wake, evening, _) = self.clock.schedule();
        t >= evening || t < wake
    }

    /// The dead are near company `id`'s camp: the soldiers wake.
    pub(super) fn camp_alarm(&self, ci: usize) -> bool {
        let c = self.war_camps[ci].centre;
        self.dead_near(c.0, c.1, GUARD_REACH)
    }

    /// May company `k` make camp: out and standing at its post, done
    /// mustering, and none of the dead in reach (on attack, none at all).
    fn may_camp(&self, k: usize) -> bool {
        let c = &self.companies[k];
        let at_post = (c.anchor.0 - c.post.0).hypot(c.anchor.1 - c.post.1) < 3.0;
        let clear = match c.order {
            Order::Attack => self.skeletons.is_empty(),
            Order::Hold | Order::Guard => !self.dead_near(c.post.0, c.post.1, GUARD_REACH),
        };
        // (Mercenaries make camp too, though nothing of the town's is
        // carried to it: `merc_camp_pieces`. Owner, 2026-11-21.)
        c.formed && c.out && !c.members.is_empty() && at_post && c.mustering.is_none() && clear
    }

    /// The pitched pieces of the mercenaries' camps: they take nothing from
    /// the town's stores - no food, arrows or hay carried to them (the
    /// trader's mercenaries want nothing but their pay).
    pub(super) fn merc_camp_pieces(&self) -> Vec<u16> {
        self.war_camps
            .iter()
            .filter(|k| self.company(k.company).is_some_and(|c| c.free()))
            .flat_map(|k| k.pieces.iter().filter_map(|p| p.built))
            .collect()
    }

    /// In the evening, every company that may make camp and has none plans
    /// one, for its soldiers to pitch. One that has grown past its camp's
    /// tents strikes it, to pitch a bigger one.
    pub(super) fn plan_camps(&mut self) {
        if !self.camping || !self.camp_time() {
            return;
        }
        for k in 0..self.companies.len() {
            if !self.may_camp(k) {
                continue;
            }
            let n = self.companies[k].members.len();
            match self.camp_of(self.companies[k].id) {
                Some(ci) => {
                    let tents = self.war_camps[ci].pieces.iter().filter(|p| p.pose.kind == Kind::Tent).count();
                    if tents * TENT_SLEEPS + watch_of(n) < n {
                        self.strike_camp(k);
                    }
                }
                None => {
                    if let Some(ci) = self.camp_to_reuse(k) {
                        self.reuse_camp(k, ci);
                    } else if let Some(camp) = self.plan_camp(k) {
                        self.war_camps.push(camp);
                    }
                }
            }
        }
    }

    /// A camp left behind that company `k` may move into instead of
    /// pitching a new one (the owner, 2026-11-23): within CAMP_REACH of its
    /// post, not rotted away, with tents enough for it - the nearest.
    fn camp_to_reuse(&self, k: usize) -> Option<usize> {
        let c = &self.companies[k];
        let n = c.members.len();
        let d = |ci: usize| (self.war_camps[ci].centre.0 - c.post.0).hypot(self.war_camps[ci].centre.1 - c.post.1);
        (0..self.war_camps.len())
            .filter(|&ci| {
                let camp = &self.war_camps[ci];
                let tents = camp.pieces.iter().filter(|p| p.pose.kind == Kind::Tent).count();
                camp.company == NO_COMPANY && camp.rot < 1.0 && d(ci) <= CAMP_REACH && tents * TENT_SLEEPS + watch_of(n) >= n
            })
            .min_by(|&a, &b| d(a).total_cmp(&d(b)))
    }

    /// Company `k` moves into camp `ci`, left behind: its tents and fires to
    /// be pitched again where they stood, what still stands of it (the
    /// kitchen tent, wood pile, pens, and what they hold) its own again, its
    /// fence and watchtowers as they were.
    fn reuse_camp(&mut self, k: usize, ci: usize) {
        let id = self.companies[k].id;
        let camp = &mut self.war_camps[ci];
        (camp.company, camp.left, camp.striking, camp.rot, camp.lit) = (id, u32::MAX, false, 0.0, u32::MAX);
        for p in camp.pieces.iter_mut().filter(|p| p.built.is_none()) {
            p.done = false;
        }
        for b in self.war_camps[ci].pieces.clone().iter().filter_map(|p| p.built) {
            if let Some(b) = self.buildings[b as usize].as_mut() {
                b.policy = [Flow::Auto; GOODS];
            }
        }
        self.layout.0 = usize::MAX;
    }

    /// A camp for company `k`: within CAMP_REACH behind its line (on a wall,
    /// on the inside), where the fewest trees stand, then the nearest - and
    /// never across a wall from its post: with nowhere behind it on the
    /// post's side, the other ways round. None if nowhere fits.
    fn plan_camp(&self, k: usize) -> Option<Camp> {
        let c = &self.companies[k];
        let (post, n) = (c.post, c.members.len());
        let back = (-c.facing.0, -c.facing.1);
        let side = (-back.1, back.0);
        let mut best: Option<(f32, (f32, f32), Vec<Pose>, Vec<((f32, f32), (f32, f32))>, f32)> = None;
        // Straight behind, and turned up to 45 degrees either side; then the
        // rest of the way round. (A company left facing into a walled town
        // after a fight there planned its camp behind it - beyond the wall -
        // and went out by the gatehouse to sleep among the dead: 2026-12-01.)
        for (ways, behind) in [(&[0, 1, 15, 2, 14][..], true), (&[3, 13, 4, 12, 5, 11, 6, 10, 7, 9, 8][..], false)] {
            for d in [40.0f32, 52.0, 64.0, 76.0, CAMP_REACH] {
                for (ca, sa) in ways.iter().map(|&i| ROUND[i]) {
                    let dir = (back.0 * ca + side.0 * sa, back.1 * ca + side.1 * sa);
                    let centre = ((post.0 + dir.0 * d).floor() + 0.5, (post.1 + dir.1 * d).floor() + 0.5);
                    if self.wall_between(post, centre) {
                        continue;
                    }
                    let Some((poses, posts, trees, ring)) = self.lay_camp(centre, if behind { back } else { dir }, n) else { continue };
                    let score = trees as f32 * 4.0 + d;
                    if best.as_ref().is_none_or(|b| score < b.0) {
                        best = Some((score, centre, poses, posts, ring));
                    }
                }
            }
            if best.is_some() {
                break;
            }
        }
        let (_, centre, poses, posts, ring) = best?;
        let pieces = poses.into_iter().map(|pose| Pitch { pose, built: None, done: false, taken: 0 }).collect();
        let (gx, gy) = (post.0 - centre.0, post.1 - centre.1);
        let gl = gx.hypot(gy).max(0.01);
        Some(Camp { company: c.id, centre, day: self.clock.day(), ring, gap: (gx / gl, gy / gl), pieces, posts, striking: false, lit: u32::MAX, left: u32::MAX, fence: false, towers: false, clutter: 0, rot: 0.0 })
    }

    /// Does the straight line from `a` to `b` meet a wall or gate - once
    /// off any `a` stands on (a company posted on a wall camps off it)?
    fn wall_between(&self, a: (f32, f32), b: (f32, f32)) -> bool {
        let w = &self.world;
        let (dx, dy) = (b.0 - a.0, b.1 - a.1);
        let steps = dx.abs().max(dy.abs()).ceil().max(1.0) as u32;
        let mut off = false;
        for k in 0..=steps {
            let t = k as f32 / steps as f32;
            let (x, y) = ((a.0 + dx * t) as i32, (a.1 + dy * t) as i32);
            if !w.inside(x, y) {
                return false;
            }
            let wall = is_wall(w.cover[w.idx(x as usize, y as usize)]);
            if wall && off {
                return true;
            }
            off |= !wall;
        }
        false
    }

    /// A camp laid out round `centre` for `n` soldiers: the kitchen tent
    /// and wood pile beyond it, away
    /// from the post; the fires in a honeycomb, a ring of up to six tents
    /// round each facing it, and the tents left over in the hollows amid
    /// three rings (owner, 2026-11-21); and the watch's posts. With how many tree
    /// pixels stand on and round it, and the radius of its fence; None if a
    /// piece cannot stand there.
    fn lay_camp(&self, centre: (f32, f32), back: (f32, f32), n: usize) -> Option<(Vec<Pose>, Vec<((f32, f32), (f32, f32))>, u32, f32)> {
        let w = &self.world;
        let side = (-back.1, back.0);
        let tents = n.div_ceil(TENT_SLEEPS).max(1);
        // As few fires as hold the tents in their rings and the gaps between.
        let fires = (1..).find(|&f| 6 * f + hive_gaps(&hive(f)).len() >= tents).unwrap_or(1);
        let cells = hive(fires);
        let gaps = hive_gaps(&cells);
        // A cell's place, about the honeycomb's middle: across and back.
        let mid = cells.iter().fold((0.0, 0.0), |m, &(q, r)| (m.0 + q as f32 + r as f32 * 0.5, m.1 + r as f32 * HEX_ROW));
        let mid = (mid.0 / fires as f32, mid.1 / fires as f32);
        let place = |(q, r): (i32, i32)| ((q as f32 + r as f32 * 0.5 - mid.0) * CAMP_FIRES_APART, (r as f32 * HEX_ROW - mid.1) * CAMP_FIRES_APART);
        let snap = |p: (f32, f32)| (p.0.floor() + 0.5, p.1.floor() + 0.5);
        let pose = |kind: Kind, at: (f32, f32), face: (f32, f32)| {
            let at = snap(at);
            Pose { mirror: false, span: 0, kind, x: at.0, y: at.1, dx: face.0, dy: face.1 }
        };
        let mut poses = Vec::new();
        // Beyond the fires, away from the line: the kitchen tent, facing the
        // camp, and the wood pile beside it.
        let deep = cells.iter().map(|&c| place(c).1).fold(0.0, f32::max);
        let reach = deep + WAR_RING_R + 15.0;
        let rear = snap((centre.0 + back.0 * reach, centre.1 + back.1 * reach));
        poses.push(pose(Kind::FieldCamp, rear, (-back.0, -back.1)));
        poses.push(pose(Kind::WoodPile, (rear.0 + side.0 * 14.0, rear.1 + side.1 * 14.0), (-back.0, -back.1)));
        // (Across and back from the centre, to the world.)
        let at = |(a, b): (f32, f32)| (centre.0 + side.0 * a + back.0 * b, centre.1 + side.1 * a + back.1 * b);
        let fire_at: Vec<(f32, f32)> = cells.iter().map(|&c| snap(at(place(c)))).collect();
        for &f in &fire_at {
            poses.push(pose(Kind::CampFire, f, back));
        }
        // The hollows amid three rings filled first, the rest shared out
        // evenly over the fires: round each, spread evenly between the ways
        // to its neighbours.
        let hollow = gaps.len().min(tents);
        let ringed = tents - hollow;
        for (i, &c) in cells.iter().enumerate() {
            let here = ringed / fires + (i < ringed % fires) as usize;
            let (fa, fb) = place(c);
            for j in 0..here {
                let (ux, uy) = HEX[j * 6 / here];
                let t = at((fa + ux * WAR_RING_R, fb + uy * WAR_RING_R));
                poses.push(pose(Kind::Tent, t, (-(side.0 * ux + back.0 * uy), -(side.1 * ux + back.1 * uy))));
            }
        }
        // The hollows' tents, each looking out between the second and third
        // ring about it.
        for gap in gaps.iter().take(hollow) {
            let [p, q, r] = gap.map(place);
            let g = ((p.0 + q.0 + r.0) / 3.0, (p.1 + q.1 + r.1) / 3.0);
            let (da, db) = ((q.0 + r.0) / 2.0 - g.0, (q.1 + r.1) / 2.0 - g.1);
            let d = da.hypot(db).max(0.01);
            poses.push(pose(Kind::Tent, at(g), ((side.0 * da + back.0 * db) / d, (side.1 * da + back.1 * db) / d)));
        }
        // Each piece on open ground, none on another, none on an old road -
        // and none before a door (`blocks_a_door`: a tent stood in a
        // hauler's way in, 2026-11-23).
        let mut taken = std::collections::HashSet::new();
        let mut ok = true;
        for p in &poses {
            ok &= p.can_place(w, &self.buildings).is_ok() && !self.blocks_a_door(p);
            p.pixels(0.0, |x, y, _, _| {
                ok &= w.inside(x, y) && !is_laid(w.ground[w.idx(x as usize, y as usize)]) && taken.insert((x, y));
            });
            if !ok {
                return None;
            }
        }
        // How wooded it is, on and round it.
        let span = cells.iter().map(|&c| place(c).0.hypot(place(c).1)).fold(0.0, f32::max) + WAR_RING_R + 8.0;
        let r = span.max(reach + 8.0) as i32;
        // Never in an animal farm's pen (the owner, 2026-11-21): no piece in
        // one (`can_place`, above: a pen is kept ground), and the camp's
        // ring - its fence - clear of every one, built or a site.
        let ring = r as f32 + 5.0;
        if self.buildings.iter().flatten().filter_map(|b| b.pose.pen_gap(centre.0, centre.1)).any(|d| d < ring) {
            return None;
        }
        let mut trees = 0;
        for dy in (-r..=r).step_by(2) {
            for dx in (-r..=r).step_by(2) {
                let (x, y) = (centre.0 as i32 + dx, centre.1 as i32 + dy);
                if dx * dx + dy * dy <= r * r && w.inside(x, y) && w.canopy[w.idx(x as usize, y as usize)] != 0 {
                    trees += 1;
                }
            }
        }
        // The watch: in a ring round a big camp, facing out; two by the fire
        // in a small one. (A post across a wall, a house or water from the
        // camp is kept on the camp's side, as a place in a formation is:
        // `near_side` - a watch on a camp behind the wall went out by the
        // gatehouse to a post beyond it, 2026-11-30.)
        let mut posts = Vec::new();
        if n > WATCH_RING_FROM {
            let count = watch_of(n);
            for k in 0..count {
                let (ux, uy) = ROUND[k * 16 / count];
                posts.push((self.near_side(centre, (centre.0 + ux * (r as f32), centre.1 + uy * (r as f32))), (ux, uy)));
            }
        } else {
            let f = fire_at[0];
            for s in [-1.0f32, 1.0] {
                let out = (side.0 * s, side.1 * s);
                posts.push(((f.0 + out.0 * 5.0, f.1 + out.1 * 5.0), out));
            }
        }
        Some((poses, posts, trees, r as f32 + 5.0))
    }

    /// A soldier's work for their company's camp, a step of it: striking
    /// the tents, pitching what is not up yet, or fetching firewood. False
    /// when there is nothing for them to do.
    pub(super) fn camp_work(&mut self, s: &mut Soldier, ci: usize, place: usize) -> bool {
        let tick = self.clock.tick;
        if s.work.is_none() {
            s.work = self.camp_job(s, ci, place);
            s.timer = 0;
        }
        let Some(work) = s.work else { return false };
        match work {
            Work::Pitch(p) | Work::Strike(p) => {
                let piece = self.war_camps[ci].pieces[p as usize];
                let striking = matches!(work, Work::Strike(_));
                let wanted = if striking { piece.built.is_some() && self.war_camps[ci].striking } else { piece.built.is_none() && !piece.done && !self.war_camps[ci].striking };
                if !wanted {
                    s.work = None;
                    return false;
                }
                self.war_camps[ci].pieces[p as usize].taken = tick + 2;
                let at = stand_at(&piece.pose);
                let off = (s.x - at.0).hypot(s.y - at.1);
                // (Once at work they stay at it.)
                if off > 1.5 && s.timer == 0 {
                    self.go_to(s, at);
                    // (With their spot shut off - built over, say - they work
                    // from as near as they get: a tent left standing for want
                    // of a step kept its company from ever moving off. As
                    // near as they get: no nearer for the step - one sliding
                    // to and fro before a spot they could not step onto
                    // moved every tick and never began, the owner's bowmen
                    // held at their camp for days by their last tent,
                    // 2026-11-24. And a tent to strike with no way to it
                    // found at all comes down from where they stand: it
                    // must not keep the company.)
                    let nearer = off - (s.x - at.0).hypot(s.y - at.1) > 0.02;
                    let near = (s.x - piece.pose.x).hypot(s.y - piece.pose.y) <= 16.0;
                    let no_way = striking && s.lost > tick;
                    if !no_way && (nearer || !near) {
                        return true;
                    }
                }
                s.look = (piece.pose.x, piece.pose.y);
                if s.timer == 0 {
                    s.timer = (if striking { UNPITCH_TICKS } else { PITCH_TICKS }) as u16;
                    return true;
                }
                s.timer -= 1;
                if s.timer > 0 {
                    return true;
                }
                if striking {
                    let _ = self.bulldoze(piece.pose.x, piece.pose.y);
                    let pc = &mut self.war_camps[ci].pieces[p as usize];
                    (pc.built, pc.done) = (None, true);
                    s.work = None;
                    return true;
                }
                // The trees on its ground first, a tree at a time.
                let mut tree = None;
                piece.pose.pixels(0.0, |x, y, _, _| {
                    if tree.is_none() && self.world.canopy[self.world.idx(x as usize, y as usize)] != 0 {
                        tree = Some((x as f32 + 0.5, y as f32 + 0.5));
                    }
                });
                if let Some((x, y)) = tree {
                    s.wood = s.wood.saturating_add(self.fell(x, y));
                    return true;
                }
                match self.place_built(piece.pose) {
                    Ok(b) => self.war_camps[ci].pieces[p as usize].built = Some(b),
                    Err(_) => self.war_camps[ci].pieces[p as usize].done = true,
                }
                // Wood from the trees felled goes to the pile.
                s.work = (s.wood > 0).then_some(Work::Wood);
                true
            }
            Work::Wood => self.fetch_wood(s, ci),
        }
    }

    /// What a soldier of camp `ci` should do for it, if anything: strike a
    /// tent or fire while the camp comes down; pitch the next piece while it
    /// goes up (the kitchen tent and wood pile first); after dark, the first
    /// two of the roll fetch firewood while the pile is short of a night's.
    pub(super) fn camp_job(&self, s: &Soldier, ci: usize, place: usize) -> Option<Work> {
        let camp = &self.war_camps[ci];
        let tick = self.clock.tick;
        let near = |p: &Pitch| {
            let at = stand_at(&p.pose);
            (at.0 - s.x).hypot(at.1 - s.y)
        };
        let free = |p: &&Pitch| p.taken < tick;
        let pick = |want: &dyn Fn(&Pitch) -> bool| {
            camp.pieces.iter().enumerate().filter(|(_, p)| want(p)).filter(|(_, p)| free(p)).min_by(|a, b| {
                let rank = |p: &Pitch| matches!(p.pose.kind, Kind::Tent) as u8 + matches!(p.pose.kind, Kind::CampFire) as u8;
                rank(a.1).cmp(&rank(b.1)).then(near(a.1).total_cmp(&near(b.1)))
            }).map(|(i, _)| i as u16)
        };
        if camp.striking {
            return pick(&|p| p.built.is_some() && matches!(p.pose.kind, Kind::Tent | Kind::CampFire)).map(Work::Strike);
        }
        if !camp.pitched() {
            // (No tent or fire before the kitchen tent and wood pile are up:
            // the first tent stands before the kitchen tent's door, and
            // pitched first it left no room for one - 2026-11-21.)
            let first = camp.pieces.iter().any(|p| p.built.is_none() && !p.done && !matches!(p.pose.kind, Kind::Tent | Kind::CampFire));
            return pick(&|p| p.built.is_none() && !p.done && (!first || !matches!(p.pose.kind, Kind::Tent | Kind::CampFire))).map(Work::Pitch);
        }
        let fires = camp.built(Kind::CampFire).count() as u32;
        let pile = camp.built(Kind::WoodPile).next()?;
        let short = self.buildings[pile as usize].as_ref().is_some_and(|b| b.goods[Cargo::Wood as usize] < fires);
        (place < 2 && self.camp_time() && camp.lit != self.night() && short).then_some(Work::Wood)
    }

    /// The night now (the day it began on).
    fn night(&self) -> u32 {
        let (_, evening, _) = self.clock.schedule();
        if self.clock.day_frac() >= evening { self.clock.day() } else { self.clock.day().saturating_sub(1) }
    }

    /// Firewood: felled near the camp till they have enough for a night,
    /// then carried to the pile and stacked there.
    fn fetch_wood(&mut self, s: &mut Soldier, ci: usize) -> bool {
        let fires = self.war_camps[ci].built(Kind::CampFire).count().max(1) as u8;
        let pile = self.war_camps[ci].built(Kind::WoodPile).next();
        let tree = if s.wood < fires { self.tree_near(s.x, s.y, true).or_else(|| self.tree_near(self.war_camps[ci].centre.0, self.war_camps[ci].centre.1, true)) } else { None };
        match (tree, pile) {
            (Some(t), _) => {
                if (s.x - t.0).hypot(s.y - t.1) > 2.0 {
                    self.go_to(s, t);
                    return true;
                }
                s.look = t;
                if s.timer == 0 {
                    s.timer = PITCH_TICKS as u16;
                    return true;
                }
                s.timer -= 1;
                if s.timer == 0 {
                    s.wood = s.wood.saturating_add(self.fell(t.0, t.1).max(1));
                }
                true
            }
            (None, Some(pile)) if s.wood > 0 => {
                let Some(door) = self.buildings[pile as usize].as_ref().map(|b| b.door_px()) else { return false };
                if (s.x - door.0).hypot(s.y - door.1) > 2.0 {
                    self.go_to(s, door);
                    return true;
                }
                // (All of it: what the pile has no room for lies beside it.)
                let put = self.put(pile, Cargo::Wood, s.wood as u32);
                self.put_over(pile, Cargo::Wood, s.wood as u32 - put);
                (s.wood, s.work) = (0, None);
                true
            }
            _ => {
                s.work = None;
                false
            }
        }
    }

    /// Every so often: each camp's fires lit for the night from its wood
    /// pile (and out by day); a camp whose company is gone left behind; a
    /// camp left behind loses its tents and fires at once, its kitchen tent
    /// and wood pile are emptied by the haulers and taken down when empty
    /// (or once it has rotted, what is left in them set down in the stores),
    /// and once nothing of it stands it is forgotten.
    pub(super) fn keep_camps(&mut self) {
        let night = self.night();
        let dark = self.soldiers_night();
        for ci in 0..self.war_camps.len() {
            let id = self.war_camps[ci].company;
            if id != NO_COMPANY && self.company(id).is_none_or(|c| !c.formed || c.members.is_empty()) {
                self.leave_camp(ci);
            }
            if self.war_camps[ci].company == NO_COMPANY {
                // Its fence, watchtowers and clutter rot away over CAMP_ROT_DAYS.
                let k = &mut self.war_camps[ci];
                k.rot = (k.rot + 100.0 / (CAMP_ROT_DAYS * DAY_TICKS) as f32).min(1.0);
                // Kept for a company to move into for CAMP_ROT_DAYS, what is
                // in it with it (the owner, 2026-11-23) - but carried off to
                // another camp while one is pitched; and once it has rotted
                // it is taken down, what it still holds set down in the
                // stores (`pull_down`: nothing it held is gone - till
                // 2026-11-24 what no store had room for was lost
                // CAMP_LEFT_DAYS on).
                let left = self.war_camps[ci].left;
                let rotted = self.clock.day() >= left.saturating_add(CAMP_ROT_DAYS);
                let other = self.war_camps.iter().any(|k| k.company != NO_COMPANY && k.built(Kind::FieldCamp).next().is_some());
                let moving = rotted || other;
                let flow = if moving { Flow::Empty } else { Flow::Keep };
                for p in 0..self.war_camps[ci].pieces.len() {
                    let pc = self.war_camps[ci].pieces[p];
                    let Some(b) = pc.built else { continue };
                    let empty = self.buildings[b as usize].as_ref().is_none_or(|b| b.goods.iter().all(|&g| g == 0));
                    if matches!(pc.pose.kind, Kind::Tent | Kind::CampFire) || (empty && moving) || rotted {
                        let _ = self.bulldoze(pc.pose.x, pc.pose.y);
                        self.war_camps[ci].pieces[p].built = None;
                    } else if let Some(b) = self.buildings[b as usize].as_mut().filter(|b| b.policy[0] != flow) {
                        b.policy = [flow; GOODS];
                        self.layout.0 = usize::MAX;
                    }
                }
                continue;
            }
            // What grows up round a camp that stays.
            let today = self.clock.day();
            let k = &mut self.war_camps[ci];
            if k.pitched() {
                let days = today.saturating_sub(k.day);
                k.fence |= days >= CAMP_FENCE_DAY;
                k.towers |= days >= CAMP_TOWER_DAY;
                k.clutter = k.clutter.max((days * CAMP_CLUTTER_A_DAY).min(CAMP_CLUTTER_MOST) as u8);
            }
            // The fires: lit for the night, a log each from the pile.
            let lit_tonight = self.war_camps[ci].lit == night;
            if dark && !lit_tonight && self.war_camps[ci].pitched() {
                let pile = self.war_camps[ci].built(Kind::WoodPile).next();
                let fires: Vec<u16> = self.war_camps[ci].built(Kind::CampFire).collect();
                let wood = pile.and_then(|p| self.buildings[p as usize].as_ref()).map_or(0, |b| b.goods[Cargo::Wood as usize]);
                if wood >= fires.len() as u32
                    && let Some(p) = pile
                {
                    self.take(p, Cargo::Wood, fires.len() as u32);
                    for f in fires {
                        if let Some(b) = self.buildings[f as usize].as_mut() {
                            b.heat = 1;
                            b.pose.set_heat(&mut self.world, 255);
                        }
                    }
                    self.war_camps[ci].lit = night;
                }
            } else if !dark {
                for f in self.war_camps[ci].built(Kind::CampFire).collect::<Vec<_>>() {
                    if let Some(b) = self.buildings[f as usize].as_mut().filter(|b| b.heat > 0) {
                        b.heat = 0;
                        b.pose.set_heat(&mut self.world, 0);
                    }
                }
            }
        }
        // (A camp left behind is remembered till it has rotted, for a
        // company to move into.)
        self.war_camps.retain(|c| c.company != NO_COMPANY || c.pieces.iter().any(|p| p.built.is_some()) || c.rot < 1.0);
    }

    /// The company leaves camp `ci`: its kitchen tent and wood pile keep
    /// what they hold, for a company to move into (`keep_camps` says when
    /// they are emptied).
    pub(super) fn leave_camp(&mut self, ci: usize) {
        self.war_camps[ci].company = NO_COMPANY;
        self.war_camps[ci].left = self.clock.day();
        for p in self.war_camps[ci].pieces.clone() {
            if let Some(b) = p.built.and_then(|b| self.buildings[b as usize].as_mut()) {
                b.policy = [Flow::Keep; GOODS];
            }
        }
        self.layout.0 = usize::MAX;
    }

    /// Company `k` wants to move off its post: with tents of its camp still
    /// standing it strikes them first (true: wait); with none standing the
    /// camp is left behind.
    pub(super) fn strike_camp(&mut self, k: usize) -> bool {
        let Some(ci) = self.camp_of(self.companies[k].id) else { return false };
        if self.war_camps[ci].standing() {
            self.war_camps[ci].striking = true;
            return true;
        }
        self.leave_camp(ci);
        false
    }

    /// Where a soldier of company `k` in `place` spends the night in camp
    /// `ci`: on watch at a post (and which way they face), or in a tent
    /// (its index).
    pub(super) fn night_place(&self, k: usize, ci: usize, place: usize) -> Result<((f32, f32), (f32, f32)), Option<u16>> {
        let n = self.companies[k].members.len();
        let watch = watch_of(n);
        let camp = &self.war_camps[ci];
        if place + watch >= n && !camp.posts.is_empty() {
            let (at, look) = camp.posts[(place + watch - n) % camp.posts.len()];
            return Ok((at, look));
        }
        Err(camp.built(Kind::Tent).nth(place / TENT_SLEEPS))
    }

    /// A soldier asleep wakes: at dawn, when the dead come near, when the
    /// camp comes down or is gone.
    pub(super) fn wakes(&self, s: &Soldier) -> bool {
        let Some(ci) = self.camp_of(s.company) else { return true };
        !self.soldiers_night() || self.war_camps[ci].striking || self.camp_alarm(ci)
    }

    /// To their tent, and in: asleep, out of sight, at its door.
    pub(super) fn turn_in(&self, s: &mut Soldier, tent: u16) {
        let Some(door) = self.buildings[tent as usize].as_ref().map(|b| stand_at(&b.pose)) else { return };
        if (s.x - door.0).hypot(s.y - door.1) > s.speed() {
            self.go_to(s, door);
        } else {
            (s.x, s.y, s.duty) = (door.0, door.1, Duty::Asleep);
        }
    }
}
