//! What villagers are saying and thinking: a small picture in a bubble over
//! the head. Those who have stopped to talk show what they talk of - their
//! trade, what they are short of, or nothing much (a heart) - those looking
//! at a building just finished show hearts and cheers, and now and then
//! someone on their own shows what is on their mind. Drawn over the
//! night's darkness, at full zoom only, and never more than MAX_BUBBLES.

use super::{Camera, Frame};
use crate::rng::hash2;
use crate::sim::building::Kind;
use crate::sim::npc::{Npc, State};
use crate::sim::Game;

const MAX_BUBBLES: usize = 12;
/// Game ticks a lone thought shows for, and one villager in so many has one.
const THOUGHT_TICKS: u64 = 100;
const THOUGHT_ODDS: u32 = 50;

#[derive(Clone, Copy)]
pub enum Icon {
    Food,
    Water,
    House,
    Tools,
    Heart,
    Miner,
    Soldier,
    Farmer,
    Traveller,
    Trader,
    Alarm,
}

/// Five rows of five: `.` is the bubble, each letter a colour.
const ICONS: [[&str; 5]; 11] = [
    ["..g..", ".rrr.", "rrrrr", "rrrrr", ".rrr."],
    ["..b..", "..b..", ".bbb.", "bbbbb", ".bbb."],
    ["..r..", ".rrr.", "rrrrr", ".www.", ".wdw."],
    [".iii.", ".iii.", "..w..", "..w..", "..w.."],
    [".r.r.", "rrrrr", "rrrrr", ".rrr.", "..r.."],
    [".iii.", "i.w.i", "..w..", "..w..", "..w.."],
    ["..i..", "..i..", "..i..", ".www.", "..w.."],
    [".y.y.", "yyyyy", ".yyy.", "..y..", "..y.."],
    ["...ww", "..wbb", ".w.bb", "w....", "....."],
    [".yyy.", "yyoyy", "yoyoy", "yyoyy", ".yyy."],
    ["..r..", "..r..", "..r..", ".....", "..r.."],
];

fn colour(c: u8) -> Option<[u8; 3]> {
    Some(match c {
        b'r' => [196, 58, 48],
        b'g' => [70, 130, 60],
        b'b' => [64, 120, 190],
        b'w' => [126, 88, 52],
        b'd' => [60, 44, 34],
        b'i' => [96, 98, 108],
        b'y' => [206, 160, 50],
        b'o' => [150, 104, 30],
        _ => return None,
    })
}

/// A 7 x 7 bubble with its tail down to (x, y), the top of a head.
pub fn draw(frame: &mut Frame, x: i32, y: i32, icon: Icon) {
    let (left, top) = (x - 3, y - 9);
    for dy in 0..7 {
        for dx in 0..7 {
            // Rounded: no corners.
            if (dx == 0 || dx == 6) && (dy == 0 || dy == 6) {
                continue;
            }
            let inside = (1..6).contains(&dx) && (1..6).contains(&dy);
            let c = if inside { colour(ICONS[icon as usize][dy as usize - 1].as_bytes()[dx as usize - 1]) } else { None };
            frame.put(left + dx, top + dy, c.unwrap_or([244, 240, 226]));
        }
    }
    frame.put(x, y - 2, [244, 240, 226]);
    frame.put(x + 1, y - 2, [60, 52, 46]);
}

/// What someone talks or thinks of: their trade, half the time; else what
/// they lack; else nothing much.
fn topic(game: &Game, n: &Npc, salt: u32) -> Icon {
    let h = hash2(n.id, salt, 71);
    if n.guest {
        return if h.is_multiple_of(2) { Icon::Traveller } else { Icon::Heart };
    }
    if n.hunger > 0 {
        return Icon::Food;
    }
    if n.home == crate::sim::building::NONE {
        return Icon::House;
    }
    let trade = match game.buildings.get(n.job as usize).and_then(|b| b.as_ref()).map(|b| b.kind()) {
        Some(Kind::Mine | Kind::CoalMine | Kind::IronMine | Kind::SulphurMine | Kind::CrystalMine) => Some(Icon::Miner),
        Some(Kind::TownHall) => Some(Icon::Soldier),
        Some(Kind::Farm) => Some(Icon::Farmer),
        Some(Kind::Market) => Some(Icon::Trader),
        Some(Kind::Smithy | Kind::Carpenter | Kind::Woodcutter) => Some(Icon::Tools),
        _ => None,
    };
    match (h % 8, trade) {
        (0..=3, Some(icon)) => icon,
        (4, _) => Icon::Food,
        (5, _) => Icon::Water,
        (6, _) => Icon::House,
        _ => Icon::Heart,
    }
}

pub fn bubbles_pass(game: &Game, cam: &Camera, time: f32, frame: &mut Frame) {
    if cam.zoom > 1 {
        return;
    }
    let (w, h) = (frame.w as i32, frame.h as i32);
    let tick = game.clock.tick;
    // Everyone keeps their own time - each villager, and each pair talking
    // (by when their talk ends) - so the bubbles don't all come and go at once.
    let beat = |phase: u32| (time * 0.8 + (phase % 16) as f32 / 16.0) as u32;
    let mut shown = 0;
    // Those talking first - each pair by turns - and then the lone thoughts.
    for talking in [true, false] {
        for n in game.npcs.iter().filter(|n| game.known(n.x, n.y)) {
            if shown >= MAX_BUBBLES {
                return;
            }
            let icon = if talking && n.state == State::Cheer {
                // A burst of hearts and cheers at a building just finished.
                let beat = beat(hash2(n.id, 0, 74));
                if (beat + n.id).is_multiple_of(3) {
                    continue;
                }
                if hash2(n.id, beat, 73).is_multiple_of(2) { Icon::Heart } else { Icon::Alarm }
            } else if talking {
                // The one further west (or north) speaks first, then the other.
                let beat = beat(n.chat_until as u32);
                let first = (n.x, n.y) < n.look;
                if n.state != State::Chat || beat.is_multiple_of(2) != first {
                    continue;
                }
                topic(game, n, n.chat_until as u32 + beat / 2)
            } else {
                let window = ((tick + hash2(n.id, 0, 62) as u64 % THOUGHT_TICKS) / THOUGHT_TICKS) as u32;
                let idle = matches!(n.state, State::Loiter | State::Porch | State::ToLoiter | State::ToHome | State::ToWork | State::ToStore | State::Wait);
                if !idle || !hash2(n.id, window, 61).is_multiple_of(THOUGHT_ODDS) {
                    continue;
                }
                topic(game, n, window)
            };
            let (fx, fy) = cam.to_frame(frame.w, frame.h, n.x, n.y);
            if fx < 4 || fy < 12 || fx > w - 5 || fy > h - 2 {
                continue;
            }
            draw(frame, fx, fy - 3, icon);
            shown += 1;
        }
    }
}
