//! Every tunable in one place.

// --- World -----------------------------------------------------------------
/// World edge length in pixels (default map).
pub const WORLD_SIZE: usize = 8192;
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

// --- Daily schedule (fractions of a day) --------------------------------------
// Work follows the light: people rise just before sunrise, stop work a while
// before sunset to eat and gather, and go home some time after dark.
pub const WAKE_BEFORE_SUNRISE: f32 = 0.01;
pub const EVENING_BEFORE_SUNSET: f32 = 0.09;
pub const SLEEP_AFTER_SUNSET: f32 = 0.13;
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
pub const COST_ROUGH: u32 = 26;
pub const COST_MARSH: u32 = 56;
pub const COST_FIELD: u32 = 32;
pub const COST_FOREST: u32 = 34;
/// Cell-average wear at which ground is as cheap as it gets.
pub const WEAR_FULL_ROAD: u32 = 110;
/// Fields are rebuilt this often (ticks) and installed INSTALL_DELAY ticks later.
pub const NAV_REFRESH_TICKS: u64 = 120;
pub const NAV_INSTALL_DELAY: u64 = 40;
/// Radius (cells) of the windowed flow field around farms and fire pits, and
/// of the town hall's everyday field.
pub const HUB_RADIUS: usize = 144;
pub const HALL_RADIUS: usize = 384;
/// Woodcutters and hunters go as far as they must: their huts get a field as
/// wide as the hall's, and distance costs them only time.
pub const LODGE_RADIUS: usize = 384;
/// The hall also has a field covering the whole map, for newcomers and anyone
/// far out. It is big, so it is rebuilt rarely and given longer to finish.
pub const FAR_REFRESH_TICKS: u64 = 600;
pub const FAR_INSTALL_DELAY: u64 = 240;
/// Most windowed fields rebuilt per refresh round.
pub const HUB_FIELDS_PER_ROUND: usize = 96;
/// A straight chord replaces a grid path when it costs at most this factor more.
pub const CHORD_SLACK: f32 = 1.02;

// --- People ----------------------------------------------------------------
/// Walking speed in pixels per tick.
pub const NPC_SPEED: f32 = 0.7;
pub const START_SETTLERS: u32 = 6;
pub const START_FOOD: u32 = 300;
pub const START_WOOD: u32 = 60;
/// A house is one household: two adults and their children.
pub const HOUSE_CAPACITY: u8 = 5;
pub const HOUSE_ADULTS: u8 = 2;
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

// --- Life ------------------------------------------------------------------
/// Days of childhood (a year): children do not work.
pub const CHILD_DAYS: i32 = 12;
/// Villagers die of old age somewhere between these ages, in days.
pub const LIFE_DAYS: (u32, u32) = (60, 84);
/// Chance per day that a house with two adults, a free bed and a fed village
/// has a child, by season: spring, summer, autumn, winter.
pub const BIRTH_CHANCE: [f32; 4] = [0.14, 0.07, 0.03, 0.01];
/// Children are only born while stored food exceeds population x this.
pub const BIRTH_FOOD_DAYS: u32 = 3;
/// Cold builds up each winter night: fast without a home, slowly in a home
/// with no fuel. A warm night clears it. At COLD_LIMIT a grown villager
/// freezes to death; children and the very old at COLD_LIMIT_FRAIL, so a
/// winter without fuel takes the weakest rather than everyone.
pub const COLD_HOMELESS: u8 = 3;
pub const COLD_UNHEATED: u8 = 1;
pub const COLD_LIMIT: u8 = 6;
pub const COLD_LIMIT_FRAIL: u8 = 3;
/// The last days of a life count as old age.
pub const FRAIL_DAYS: i32 = 10;
/// Walking speed in deep snow (off the trodden paths), relative to normal.
pub const SNOW_PACE: f32 = 0.7;
/// How eagerly newcomers arrive, by season.
pub const IMMIGRATION_BY_SEASON: [f32; 4] = [1.0, 1.0, 1.0, 0.3];

// --- Farms -----------------------------------------------------------------
/// Every chunk with crops gets a growth turn once per this many ticks.
pub const GROW_TICKS: u32 = 300;
/// Sowing a pixel under trees means clearing it first: this many times the work.
pub const CLEARING_WORK: u32 = 5;
/// Most pixels one farm sows per year, and how far from the barn it reaches.
pub const FIELD_CAP: u32 = 3000;
pub const FIELD_RADIUS: i32 = 72;
/// Ticks of work per pixel sown / harvested, per farmer.
pub const SOW_TICKS: u32 = 3;
pub const HARVEST_TICKS: u32 = 2;
pub const HARVEST_PX_PER_FOOD: u32 = 10;
/// Food a farmer carries before walking it to the town hall.
pub const CARRY_MAX: u8 = 10;

// --- Forest, game and stone ------------------------------------------------
/// Ticks to fell one tree, the wood it gives, and how much is carried before
/// walking it to the hall.
pub const CHOP_TICKS: u32 = 150;
pub const WOOD_PER_TREE: u8 = 2;
pub const WOOD_CARRY: u8 = 6;
/// Woodcutters rest while the village has this much wood per house and fire.
pub const WOOD_PER_HEARTH: u32 = 6;
/// Trees return to land left alone: saplings tried per day, per million pixels.
pub const SAPLINGS_PER_MILLION: usize = 500;
/// Game lives in the forest, counted per GAME_REGION-pixel square: at most
/// GAME_MAX animals where it is all trees, growing back by GAME_REGROWTH a day.
pub const GAME_REGION: usize = 128;
pub const GAME_MAX: f32 = 4.0;
pub const GAME_REGROWTH: f32 = 0.5;
/// Ticks spent stalking, and food from one kill.
pub const HUNT_TICKS: u32 = 300;
pub const GAME_FOOD: u8 = 5;
/// Hunters rest while the village has this many days of food.
pub const HUNT_UNTIL_FOOD_DAYS: u32 = 10;
/// How far a mine reaches, ticks per pixel quarried, and pixels per unit.
pub const QUARRY_RADIUS: i32 = 56;
pub const QUARRY_TICKS: u32 = 12;
pub const QUARRY_PX_PER_UNIT: u32 = 20;
/// Villagers found a woodcutter when there are more hearths than this per hut,
/// and a hunter when farms and hunters together cannot feed everyone.
pub const HEARTHS_PER_WOODCUTTER: usize = 10;
pub const PEOPLE_PER_HUNTER: usize = 8;

// --- Rendering -------------------------------------------------------------
/// Screen pixels per framebuffer pixel (F2 cycles).
pub const PIXEL_SCALES: [u32; 5] = [4, 5, 6, 2, 3];
/// World pixels per framebuffer pixel (mouse wheel).
pub const ZOOMS: [i32; 5] = [1, 2, 4, 8, 16];
pub const MAX_SMOKE: usize = 4000;
