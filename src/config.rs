//! Every tunable in one place.

// --- World -----------------------------------------------------------------
/// World edge length in pixels (default map).
pub const WORLD_SIZE: usize = 4096;
/// Chunk edge in pixels; chunks carry the "has wear" flag.
pub const CHUNK: usize = 64;
/// Navigation cell edge in pixels.
pub const CELL: usize = 4;

// --- Time ------------------------------------------------------------------
pub const TICKS_PER_SEC: u32 = 20;
/// One day = 3 minutes at speed x1.
pub const DAY_TICKS: u32 = 3600;
pub const SEASON_DAYS: u32 = 3;
pub const YEAR_DAYS: u32 = SEASON_DAYS * 4;
pub const YEAR_TICKS: u32 = YEAR_DAYS * DAY_TICKS;
/// Simulation speeds selectable with keys 1-4.
pub const SPEEDS: [u32; 4] = [1, 2, 4, 8];

// --- Daily schedule (fractions of a day, 0 = midnight) ---------------------
pub const T_WAKE: f32 = 0.24;
pub const T_EVENING: f32 = 0.66;
pub const T_SLEEP: f32 = 0.88;
/// Each villager shifts the schedule by up to this much, so they do not move as one.
pub const T_STAGGER: f32 = 0.05;

// --- Wear / roads ----------------------------------------------------------
/// Wear added to the pixel an NPC steps on, and to its 4 neighbours.
pub const WEAR_STEP: u8 = 7;
pub const WEAR_SPILL: u8 = 2;
/// Every pixel of a worn chunk decays once per this many ticks, by max(1, wear/32).
pub const WEAR_DECAY_TICKS: u32 = 400;
/// Wear levels at which the ground changes look.
pub const WEAR_TRAMPLED: u8 = 24;
pub const WEAR_DIRT: u8 = 80;
pub const WEAR_PACKED: u8 = 160;
/// Wheat dies above this wear; fields do not spread onto ground above WEAR_NO_SOW.
pub const WEAR_KILLS_CROP: u8 = 56;
pub const WEAR_NO_SOW: u8 = 36;
/// Tree canopy is worn away above this wear, so forest trails become visible.
pub const WEAR_KILLS_CANOPY: u8 = 120;

// --- Navigation costs (per cell; 0 = blocked) ------------------------------
/// A cell is blocked when at least this many of its 16 pixels are built on.
/// Lower and narrow gaps between houses seal shut; higher and people cut corners.
pub const BLOCK_PIXELS: u32 = 7;
pub const COST_ROAD: u32 = 10;
pub const COST_GRASS: u32 = 20;
pub const COST_ROUGH: u32 = 24;
pub const COST_FIELD: u32 = 32;
pub const COST_FOREST: u32 = 34;
/// Cell-average wear at which ground is as cheap as it gets.
pub const WEAR_FULL_ROAD: u32 = 110;
/// Fields are rebuilt this often (ticks) and installed INSTALL_DELAY ticks later.
pub const NAV_REFRESH_TICKS: u64 = 120;
pub const NAV_INSTALL_DELAY: u64 = 40;
/// Radius (cells) of the windowed flow field around farms and fire pits.
pub const HUB_RADIUS: usize = 144;
/// Most windowed fields rebuilt per refresh round.
pub const HUB_FIELDS_PER_ROUND: usize = 96;
/// A straight chord replaces a grid path when it costs at most this factor more.
pub const CHORD_SLACK: f32 = 1.02;

// --- People ----------------------------------------------------------------
/// Walking speed in pixels per tick.
pub const NPC_SPEED: f32 = 0.7;
pub const START_SETTLERS: u32 = 6;
pub const START_FOOD: u32 = 300;
pub const HOUSE_CAPACITY: u8 = 5;
pub const FARM_SLOTS: u8 = 4;
/// Days without food before a villager dies.
pub const STARVE_DAYS: u8 = 4;
/// Immigrants are considered this often. They come if stored food exceeds
/// population x IMMIGRANT_FOOD_DAYS and not too many are already homeless.
pub const IMMIGRATION_TICKS: u64 = 300;
pub const IMMIGRANT_FOOD_DAYS: u32 = 6;

// --- Building --------------------------------------------------------------
/// The player marks sites; villagers do the building. Left to themselves they
/// also found what they lack, but never more than this many sites at once, so
/// what has been started (the player's sites included) is finished first.
pub const MAX_OPEN_SITES: usize = 4;
/// Villagers found another farm when there are more than this many of them per farm.
pub const PEOPLE_PER_FARM: usize = 20;
/// A fire pit is founded for homes with none within this many pixels.
pub const FIRE_REACH: f32 = 200.0;
/// Newcomers stop arriving while this many people have no roof.
pub const MAX_HOMELESS: usize = 8;

// --- Farms -----------------------------------------------------------------
/// Most pixels one farm sows per year, and how far from the barn it reaches.
pub const FIELD_CAP: u32 = 3000;
pub const FIELD_RADIUS: i32 = 72;
/// Ticks of work per pixel sown / harvested, per farmer.
pub const SOW_TICKS: u32 = 3;
pub const HARVEST_TICKS: u32 = 2;
pub const HARVEST_PX_PER_FOOD: u32 = 10;
/// Food a farmer carries before walking it to the town hall.
pub const CARRY_MAX: u8 = 10;

// --- Rendering -------------------------------------------------------------
/// Screen pixels per framebuffer pixel (F2 cycles).
pub const PIXEL_SCALES: [u32; 5] = [4, 5, 6, 2, 3];
/// World pixels per framebuffer pixel (mouse wheel).
pub const ZOOMS: [i32; 4] = [1, 2, 4, 8];
pub const MAX_SMOKE: usize = 4000;
