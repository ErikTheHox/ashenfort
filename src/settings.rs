//! The player's settings and key bindings, kept in `settings.txt` beside the
//! saves (`save::folder`). Keys go by name ("H", "F4", "SPACE", "PERIOD"):
//! the window turns names into its own key codes (`app.rs`); "CTRL+C" is a
//! key with Ctrl held (SHIFT+ and ALT+ too), "MIDDLE" a click of the middle
//! mouse button. Esc cannot be bound: it puts the tool away, closes what is
//! open, and then opens the game menu (`Settings::fixed_keys`).

use crate::config::{MINIMAP, MINIMAP_MAX, MINIMAP_MIN, PIXEL_SCALES, SPEEDS};
use crate::ui::{Key, Tool};

/// Something a key does: a key the game reads, or one the window reads.
#[derive(Clone, Copy, PartialEq, Eq)]
pub enum Action {
    Game(Key),
    PixelSize,
    Fullscreen,
    /// The debug tools' window on or off (`ui::tools`; the sound list is
    /// its first tab, and all of it till 2026-11-29).
    Sounds,
    /// Moves the view: up, down, left, right (the arrow keys always do too).
    Pan(u8),
    /// The painted world on or off (a test: `Settings::painted`).
    Painted,
    /// Turns the building in hand: anticlockwise (-1) or clockwise (1).
    Turn(i8),
    /// Held down: the status overlay, a sign over every building in trouble.
    Status,
    /// A step in (1) or out (-1) on the zoom, about the middle of the view
    /// (the wheel's about the mouse).
    Zoom(i8),
}

impl Action {
    /// Its name in the key list and in `settings.txt`.
    pub fn label(self) -> String {
        match self {
            Action::Game(Key::Pause) => "PAUSE".into(),
            Action::Game(Key::Speed(i)) => format!("SPEED X{}", SPEEDS[i]),
            Action::Game(Key::Tool(Tool::Build(kind))) => format!("BUILD {}", kind.name()),
            Action::Game(Key::Tool(Tool::Bulldoze)) => "REMOVE A BUILDING".into(),
            Action::Game(Key::Copy) => "COPY THE BUILDING POINTED AT".into(),
            Action::Game(Key::Flip) => "FLIP THE BUILDING IN HAND".into(),
            Action::Game(Key::Confirm) => "CONFIRM".into(),
            Action::Game(Key::Help) => "HELP".into(),
            Action::Game(Key::People) => "TOWN SCREEN".into(),
            Action::Game(Key::Snap) => "HOUSES SNAP INTO ROWS".into(),
            Action::Game(Key::WarMap) => "WAR MAP".into(),
            Action::Game(Key::Group(g)) => format!("GROUP OF COMPANIES {}", g + 1),
            Action::Game(Key::Debug) => "DEBUG VIEW".into(),
            Action::Game(Key::Category(c)) => format!("BUILD MENU: {}", crate::ui::category_name(c)),
            Action::Game(Key::NextSpeed) => "GAME SPEED: NEXT".into(),
            Action::Game(_) => "?".into(),
            Action::PixelSize => "PIXEL SIZE".into(),
            Action::Fullscreen => "FULLSCREEN".into(),
            Action::Sounds => "DEBUG TOOLS".into(),
            Action::Painted => "PAINTED WORLD (TEST)".into(),
            Action::Pan(d) => format!("MOVE THE VIEW {}", ["UP", "DOWN", "LEFT", "RIGHT"][d as usize & 3]),
            Action::Turn(-1) => "TURN ANTICLOCKWISE".into(),
            Action::Turn(_) => "TURN CLOCKWISE".into(),
            Action::Status => "STATUS SIGNS (HOLD)".into(),
            Action::Zoom(1) => "ZOOM IN".into(),
            Action::Zoom(_) => "ZOOM OUT".into(),
        }
    }
}

/// The key list's layout, written to `settings.txt`: 2 since the build
/// menu's tabs had digits, the buildings no keys and the speed F
/// (2026-11-23); 3 since the tabs are the bottom row, < Z X C V B N M, the
/// speeds 1 to 4 and F flips (2026-11-24); 4 since the food is two tabs,
/// HARVEST and KITCHENS, and every tab after them a key further along -
/// the military on , (2026-12-02).
const KEY_LAYOUT: u32 = 4;

/// How many keys an action may have: a main key and a second one.
pub const SLOTS: usize = 2;

/// The keys as the game comes: each action's main key, and for a few a
/// second one (the arrow keys move the view too, Delete removes a building).
pub fn default_keys() -> Vec<(Action, [String; SLOTS])> {
    let list = [
        (Action::Game(Key::Pause), "SPACE"),
        // The speeds by digit, while no build menu list is open (with one
        // open a digit picks from it).
        (Action::Game(Key::Speed(0)), "1"),
        (Action::Game(Key::Speed(1)), "2"),
        (Action::Game(Key::Speed(2)), "3"),
        (Action::Game(Key::Speed(3)), "4"),
        (Action::Game(Key::NextSpeed), ""),
        (Action::Pan(0), "W UP"),
        (Action::Pan(1), "S DOWN"),
        (Action::Pan(2), "A LEFT"),
        (Action::Pan(3), "D RIGHT"),
        // The numpad's + and -, and Page Up and Down (no numpad; any
        // layout: the owner, 2026-11-30, "can we bind + - buttons on the
        // nunmpad for zooming in and out").
        (Action::Zoom(1), "KPADD PAGEUP"),
        (Action::Zoom(-1), "KPSUBTRACT PAGEDOWN"),
        (Action::Turn(-1), "Q"),
        (Action::Turn(1), "E"),
        (Action::Game(Key::Flip), "F"),
        (Action::Status, "R"),
        (Action::Game(Key::Tool(Tool::Bulldoze)), "DELETE G"),
        (Action::Game(Key::Copy), "MIDDLE CTRL+C"),
        (Action::Game(Key::Confirm), "ENTER"),
        (Action::Game(Key::Help), "F1"),
        (Action::Game(Key::People), "TAB"),
        (Action::Game(Key::Snap), "J"),
        (Action::Game(Key::WarMap), "T"),
        // (Beside the speeds: the owner, 2026-12-04.)
        (Action::Game(Key::Group(0)), "5"),
        (Action::Game(Key::Group(1)), "6"),
        (Action::Game(Key::Group(2)), "7"),
        (Action::Game(Key::Group(3)), "8"),
        (Action::Game(Key::Group(4)), "9"),
        (Action::Game(Key::Debug), "APOSTROPHE"),
        (Action::PixelSize, "F2"),
        (Action::Painted, "F3"),
        (Action::Fullscreen, "F11"),
        (Action::Sounds, "F8"),
        // The build menu's tabs by the keyboard's bottom row, as they stand
        // left to right - the key left of Z first (the owner, 2026-11-24;
        // digits from 2026-11-23); with a list open a digit picks from it.
        // No building has a key of its own: the town hall is 1.
        (Action::Game(Key::Category(0)), "LESS"),
        (Action::Game(Key::Category(1)), "Z"),
        (Action::Game(Key::Category(2)), "X"),
        (Action::Game(Key::Category(3)), "C"),
        (Action::Game(Key::Category(4)), "V"),
        (Action::Game(Key::Category(5)), "B"),
        (Action::Game(Key::Category(6)), "N"),
        (Action::Game(Key::Category(7)), "M"),
        // (A ninth since 2026-12-02, the food in two: the next key along.)
        (Action::Game(Key::Category(8)), "COMMA"),
        // (A tenth since 2026-12-04, the walls.)
        (Action::Game(Key::Category(9)), "PERIOD"),
    ];
    list.iter()
        .map(|&(a, k)| {
            let (main, second) = k.split_once(' ').unwrap_or((k, ""));
            (a, [main.to_string(), second.to_string()])
        })
        .collect()
}

/// A key's name as the menus show it: one character where it has one.
pub fn shown(name: &str) -> String {
    // (With a key held: "CTRL+" and the other's.)
    if let Some((with, key)) = name.split_once('+') {
        return format!("{with}+{}", shown(key));
    }
    if let Some(digit) = name.strip_prefix("KP").filter(|d| d.len() == 1) {
        return format!("NUM {digit}");
    }
    match name {
        "PERIOD" => ".",
        "COMMA" => ",",
        "SLASH" => "/",
        "MINUS" => "-",
        "EQUAL" => "=",
        "SEMICOLON" => ";",
        "APOSTROPHE" => "'",
        "DELETE" => "DEL",
        "LESS" => "<",
        "KPADD" => "NUM +",
        "KPSUBTRACT" => "NUM -",
        "PAGEUP" => "PG UP",
        "PAGEDOWN" => "PG DN",
        "MIDDLE" => "MID MOUSE",
        "INSERT" => "INS",
        "BACKSPACE" => "BKSP",
        "LBRACKET" => "[",
        "RBRACKET" => "]",
        "BACKSLASH" => "\\",
        "GRAVE" => "`",
        _ => name,
    }
    .to_string()
}

#[derive(Clone, PartialEq)]
pub struct Settings {
    /// Which of `PIXEL_SCALES` the world is drawn at.
    pub pixel: usize,
    pub fullscreen: bool,
    pub autosave: bool,
    /// The volume of everything, 0 (off) to 10, over the three below (the
    /// owner, 2026-11-25).
    pub master: u8,
    /// The sound effects' volume, 0 (off) to 10.
    pub effects: u8,
    /// The ambience's volume (the town, the forest, the river, work and animals), 0 to 10.
    pub ambience: u8,
    /// The music's volume, 0 to 10.
    pub music: u8,
    /// Each action and the names of its keys, main and second ("" for none).
    pub keys: Vec<(Action, [String; SLOTS])>,
    /// The minimap's side in UI pixels, as its corner was last dragged
    /// (`config::MINIMAP`, 2026-12-02).
    pub minimap: i32,
    /// The world painted, with real textures, where it has them (a test of
    /// the look the owner wants, 2026-12-05: `dokumentation/painted-plan.md`).
    pub painted: bool,
}

impl Default for Settings {
    fn default() -> Settings {
        Settings { pixel: 0, fullscreen: false, autosave: true, master: 10, effects: 8, ambience: 8, music: 8, keys: default_keys(), minimap: MINIMAP, painted: false }
    }
}

impl Settings {
    /// The game's own keys and the name each is shown by (the first bound):
    /// what the build menu shows beside each building.
    pub fn game_keys(&self) -> Vec<(Key, String)> {
        self.keys.iter().filter_map(|(a, names)| if let Action::Game(k) = a { Some((*k, shown(names.iter().find(|n| !n.is_empty()).map_or("", |n| n.as_str())))) } else { None }).collect()
    }

    /// The first key `action` is bound to, if any.
    pub fn key(&self, action: Action) -> Option<&str> {
        self.keys_of(action).next()
    }

    /// Every key `action` is bound to.
    pub fn keys_of(&self, action: Action) -> impl Iterator<Item = &str> {
        self.keys.iter().filter(move |(a, _)| *a == action).flat_map(|(_, k)| k.iter()).filter(|k| !k.is_empty()).map(|k| k.as_str())
    }

    /// The keys that cannot be changed, as the key list shows them under the
    /// others: what they do, and the keys.
    pub fn fixed_keys(&self) -> Vec<(String, [String; SLOTS])> {
        let key = |action| self.key(action).map_or("-".to_string(), shown);
        // (The status signs' key held and the town screen's: both can be bound.)
        let layer = format!("{}+{}", key(Action::Status), key(Action::Game(Key::People)));
        [
            ("CLOSE, OR THE GAME MENU", "ESC", ""),
            ("PICK FROM THE BUILD LIST", "1 - 9", "0"),
            ("NEXT STATUS SIGNS", &layer, ""),
            ("PLACE A HOUSE FREELY (HOLD)", "SHIFT", ""),
            ("PICK ONE MORE COMPANY", "SHIFT+CLICK", ""),
            ("DROP A PICKED COMPANY", "CTRL+CLICK", ""),
            ("KEEP THE PICKED IN A GROUP", "CTRL+GROUP", "SHIFT+GROUP"),
            ("MOVE AND FIGHT", "CTRL+RIGHT-CLICK", ""),
            ("ADD A STOP TO THE WAY", "SHIFT+RIGHT-CLICK", ""),
            ("STAR ALL SITES OF A KIND", "CTRL+CLICK", ""),
            ("BIGGER STEPS ON - AND +", "SHIFT+CLICK", "CTRL+CLICK"),
        ]
        .map(|(what, main, second)| (what.to_string(), [main.to_string(), second.to_string()]))
        .to_vec()
    }

    /// Whether anything is bound to the key `name`.
    pub fn bound(&self, name: &str) -> bool {
        self.keys.iter().any(|(_, keys)| keys.iter().any(|k| k == name))
    }

    /// Binds key `slot` (0 main, 1 second) of row `row` of the key list to
    /// `name`; whatever had that key - another action, or the row's other
    /// slot - takes this slot's old key instead (none, if it had none).
    pub fn rebind(&mut self, row: usize, slot: usize, name: &str) {
        let old = std::mem::replace(&mut self.keys[row].1[slot], name.to_string());
        for (k, (_, keys)) in self.keys.iter_mut().enumerate() {
            for (j, key) in keys.iter_mut().enumerate() {
                if (k, j) != (row, slot) && key == name {
                    *key = old.clone();
                }
            }
        }
    }

    /// Takes key `slot` of row `row` away.
    pub fn clear(&mut self, row: usize, slot: usize) {
        self.keys[row].1[slot].clear();
    }

    /// As `settings.txt` keeps them: one `name = value` a line.
    pub fn to_text(&self) -> String {
        let on = |b: bool| if b { "on" } else { "off" };
        let mut out = format!("pixel size = {}\nfullscreen = {}\nautosave = {}\nmaster volume = {}\neffects volume = {}\nambience volume = {}\nmusic volume = {}\nminimap size = {}\npainted world = {}\nkey layout = {KEY_LAYOUT}\n", PIXEL_SCALES[self.pixel], on(self.fullscreen), on(self.autosave), self.master, self.effects, self.ambience, self.music, self.minimap, on(self.painted));
        // Each action's keys, main first; NONE for a slot left empty. (A
        // second left empty is written out where the game has one, which a
        // line with one key keeps.)
        let defaults = default_keys();
        for (action, keys) in &self.keys {
            let name = |k: &String| if k.is_empty() { "NONE".to_string() } else { k.clone() };
            let has_second = defaults.iter().any(|(a, d)| a == action && !d[1].is_empty());
            let line = if keys[1].is_empty() && !has_second { name(&keys[0]) } else { format!("{}, {}", name(&keys[0]), name(&keys[1])) };
            out += &format!("key {} = {line}\n", action.label());
        }
        out
    }

    /// From `settings.txt`: what it does not say, or says wrongly, stays as
    /// the game comes.
    pub fn from_text(text: &str) -> Settings {
        let mut s = Settings::default();
        // (Keys written before the build menu's tabs had digits are left:
        // they would clash - 1 to 4, F, T - so the game's own come back.)
        let current = text.lines().any(|l| l.split_once('=').is_some_and(|(n, v)| n.trim() == "key layout" && v.trim() == KEY_LAYOUT.to_string()));
        for line in text.lines() {
            let Some((name, value)) = line.split_once('=').map(|(n, v)| (n.trim(), v.trim())) else { continue };
            match name {
                "pixel size" => s.pixel = PIXEL_SCALES.iter().position(|p| p.to_string() == value).unwrap_or(s.pixel),
                "fullscreen" => s.fullscreen = value == "on",
                "autosave" => s.autosave = value != "off",
                "master volume" => s.master = value.parse::<u8>().map_or(s.master, |v| v.min(10)),
                "effects volume" => s.effects = value.parse::<u8>().map_or(s.effects, |v| v.min(10)),
                "ambience volume" => s.ambience = value.parse::<u8>().map_or(s.ambience, |v| v.min(10)),
                "music volume" => s.music = value.parse::<u8>().map_or(s.music, |v| v.min(10)),
                "painted world" => s.painted = value == "on",
                "minimap size" => s.minimap = value.parse::<i32>().map_or(s.minimap, |v| v.clamp(MINIMAP_MIN, MINIMAP_MAX)),
                _ => {
                    // "X" (one key, as before 2026-11-20: the second stays the
                    // game's), or "X, DELETE"; NONE for an empty slot.
                    // (The debug tools' key was the sound list's till 2026-11-29.)
                    let now = |label: &str| if label == "SOUND LIST" { "DEBUG TOOLS".to_string() } else { label.to_string() };
                    if let Some(row) = name.strip_prefix("key ").filter(|_| current).and_then(|label| s.keys.iter().position(|(a, _)| a.label() == now(label)))
                        && !value.is_empty()
                    {
                        for (slot, key) in value.split(',').map(str::trim).take(SLOTS).enumerate() {
                            s.keys[row].1[slot] = if key == "NONE" { String::new() } else { key.to_string() };
                        }
                    }
                }
            }
        }
        s
    }

    fn path() -> std::path::PathBuf {
        crate::save::folder().join("settings.txt")
    }

    /// The player's settings, or the game's own if there are none.
    pub fn load() -> Settings {
        std::fs::read_to_string(Settings::path()).map(|t| Settings::from_text(&t)).unwrap_or_default()
    }

    pub fn store(&self) -> std::io::Result<()> {
        std::fs::create_dir_all(crate::save::folder())?;
        std::fs::write(Settings::path(), self.to_text())
    }
}
