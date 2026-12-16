//! Every tunable in one place.

// --- Where it runs ---------------------------------------------------------
/// The game is running in a browser (the `wasm32` build, the website's
/// demo; `dokumentation/website-plan.md`): one thread, no files.
/// There it has the small map only, one save (kept by the page:
/// `save.rs`) and cannot quit.
pub const IN_BROWSER: bool = cfg!(target_arch = "wasm32");
/// The black powder feature (the owner, 2026-11-30): the sulphur mine, the
/// black powder maker, the cannon maker, the bomb forge, the explosive
/// storage and the cannon tower, with their goods and the sulphur pits on
/// the map (`dokumentation/black-powder-plan.md`). Off, none of it is in
/// the game: the kinds cannot be placed and are not on the menu, no map
/// gets a sulphur node, and the goods are not shown.
pub const BLACK_POWDER: bool = true;
/// Magic (the owner, 2026-12-01; `dokumentation/magic-plan.md`): crystal
/// veins and the crystal mine, which blasts them with black powder, the stone
/// circle, the mage tower and the thunder mortar, with their goods. On only
/// with black powder, which it stands on; off, none of it is in the game, as
/// with BLACK_POWDER.
pub const MAGIC: bool = BLACK_POWDER;

/// In a browser there is one thread, and the flow fields are worked out on
/// it a little each tick (`sim::work_fields`), never all at once: so many
/// cells of the hubs' fields a tick, and so many of the map-wide ones. (A
/// map-wide field on the small map is some 600,000 cells, and three are
/// made every FAR_REFRESH_TICKS: 3,000 a tick has them ready about when
/// FAR_INSTALL_DELAY is up. A thousand cells take roughly a third of a
/// millisecond.)
pub const FIELD_CELLS_NEAR: usize = 6000;
pub const FIELD_CELLS_FAR: usize = 3000;
/// In a browser the world is drawn on one thread, and drawing is most of a
/// frame's work there: the game opens at the smallest pixel size, from the
/// default up, at which the frame has no more pixels than this (480 x 270,
/// a 1920 x 1080 window at the default, is 129,600), and its frame gets no
/// finer zoomed out.
pub const BROWSER_FRAME_PX: f32 = 150_000.0;

// --- World -----------------------------------------------------------------
/// World edge length in pixels (default map).
pub const WORLD_SIZE: usize = 16384;
/// The map sizes a new game picks from, small, normal and large (the owner,
/// 2026-11-23): each half the side of the next, 4096 to 16384 till
/// 2026-12-01, when the owner halved them ("normal is actually a large map
/// to play on"). The small one is 3072, not 2048: a 2048 map of open land
/// may have no iron or coal at all (2 seeds in 12 no iron, 1 no coal).
pub const MAP_SIZES: [usize; 3] = [3072, WORLD_SIZE / 4, WORLD_SIZE / 2];
/// Chunk edge in pixels; chunks carry the "has wear" flag.
pub const CHUNK: usize = 64;
/// Navigation cell edge in pixels.
pub const CELL: usize = 4;
/// How far a walker strays either way from the line of its path, at each
/// turn of it - so busy routes wear in wide - and a cart, which keeps closer
/// to the line, so its wheels run in the same ruts.
pub const STRAY: f32 = 3.0;
pub const CART_STRAY: f32 = 1.0;
/// Wheel ruts: each wheel that rolls over a pixel wears it RUT_STEP deeper
/// (to 255); every day a rut fills in by a RUT_FILL-th, so it settles at a
/// depth that reflects the cart traffic. Ruts show from RUT_SHOW. The wheels
/// run HAND_CART_GAUGE either side of a hand cart's way, WAGON_GAUGE of a
/// horse cart's or a wagon's.
pub const RUT_STEP: u8 = 20;
pub const RUT_FILL: u8 = 6;
pub const RUT_SHOW: u8 = 40;
pub const HAND_CART_GAUGE: f32 = 2.5;
/// How deep the old roads' ruts are, worn long ago and never filled in.
pub const OLD_RUT: u8 = 110;
pub const WAGON_GAUGE: f32 = 3.0;

// --- Time ------------------------------------------------------------------
pub const TICKS_PER_SEC: u32 = 20;
/// One day = 6 minutes at speed x1. Every rate of work below is set so that a
/// day's work comes to the same whatever the day's length.
pub const DAY_TICKS: u32 = 7200;
/// Eight days to a season, thirty-two to a year.
pub const SEASON_DAYS: u32 = 8;
pub const YEAR_DAYS: u32 = SEASON_DAYS * 4;
pub const YEAR_TICKS: u32 = YEAR_DAYS * DAY_TICKS;
/// Simulation speeds, picked with the keys 1-4 or the buttons in the top bar.
pub const SPEEDS: [u32; 4] = [1, 2, 4, 8];

// --- Daily schedule (fractions of a day) --------------------------------------
// Work follows the light: people rise just before sunrise, stop work a while
// before sunset to eat and gather, and go home some time after dark (since
// 2026-11-18 an hour later than before: shorter nights).
pub const WAKE_BEFORE_SUNRISE: f32 = 0.01;
pub const EVENING_BEFORE_SUNSET: f32 = 0.09;
pub const SLEEP_AFTER_SUNSET: f32 = 0.13 + 1.0 / 24.0;
/// However long the summer day, nobody rises before this, works past this,
/// or stays up past this (work an hour wider each way since 2026-11-20, with
/// the day; bedtime kept, as the evening's rules assume it ends well before
/// midnight - the porch's `bed` at 0.97, `dark` not wrapping).
pub const WORK_EARLIEST: f32 = 0.20 - 1.0 / 24.0;
pub const WORK_LATEST: f32 = 0.75 + 1.0 / 24.0;
pub const SLEEP_LATEST: f32 = 0.90 + 1.0 / 24.0;
/// A builder on the site of a wall, gate or moat works on WALL_OVERTIME
/// past the evening (two hours; the owner, 2026-11-26).
pub const WALL_OVERTIME: f32 = 2.0 / 24.0;
/// Those who spend the evening at their inn (a third of the grown-ups,
/// `Game::inn_goer`) stay on this much longer than the rest, so the inns are
/// the last places astir (the owner, 2026-11-24).
pub const INN_LATE: f32 = 1.0 / 24.0;
/// How long people sit on their porches before going in for the night.
pub const PORCH_TIME: f32 = 0.09;
/// Each villager keeps their own hours, spread over this much of the day:
/// T_EARLY of that before the common hours - the early risers, who also
/// turn in early - and the rest after, so a day starts and ends by degrees.
pub const T_STAGGER: f32 = 0.11;
pub const T_EARLY: f32 = 0.36;
/// Villagers who come within CHAT_REACH of one another by day - on their
/// way somewhere, standing about, or farming side by side - stop to talk,
/// one time in CHAT_ODDS each second they are near, for CHAT_TICKS; and then
/// not again for CHAT_REST.
pub const CHAT_REACH: f32 = 8.0;
pub const CHAT_ODDS: u32 = 12;
pub const CHAT_TICKS: (u32, u32) = (60, 160);
pub const CHAT_REST: u64 = 900;
/// When villagers finish a building, whoever is within CHEER_REACH of it
/// stops to look for CHEER_TICKS; the first to move into a house finished
/// within FLAG_TICKS carries a bundle in. (Till 2026-12-08 a flag flew from
/// it for FLAG_TICKS: taken out, the owner's.)
pub const CHEER_REACH: f32 = 50.0;
pub const CHEER_TICKS: u64 = 100;
pub const FLAG_TICKS: u64 = 2 * DAY_TICKS as u64;
/// Someone standing about within WATCH_REACH of a site where people are
/// building goes over to watch, one time in three they move; and children
/// at play gather by one within their patch.
pub const WATCH_REACH: f32 = 70.0;
/// A worker at a workshop or a mine with a bench outside sits down on it now
/// and then: for BREAK_TICKS, one time in BREAK_ODDS each second at work -
/// about a twentieth of the working day - but never while the village is
/// short of food or of wood.
pub const BREAK_TICKS: u64 = 120;
pub const BREAK_ODDS: u32 = 114;
/// Standing about, a villager waits this long before setting off for a new
/// spot: the pause before the turn reads as a thought.
pub const IDLE_PAUSE: (u32, u32) = (12, 30);

// --- Wear / roads ----------------------------------------------------------
/// Wear added to the pixel an NPC steps on, and to its 4 neighbours.
pub const WEAR_STEP: u8 = 7;
pub const WEAR_SPILL: u8 = 2;
/// Off the roads (ground under WEAR_DIRT that is not an old road) a step
/// wears 1/OFF_ROAD_WEAR as much, rounded up.
pub const OFF_ROAD_WEAR: u8 = 4;
/// Every pixel of a worn chunk decays once per this many ticks, by max(1,
/// wear/32) - packed road (WEAR_PACKED and up) by 1 only, and by 2 from
/// WEAR_FAST_DECAY up, so a road worn as far as it goes stops being a road
/// after some 10 days unwalked (13-14 before 2026-11-29, the owner).
pub const WEAR_DECAY_TICKS: u32 = 800;
pub const WEAR_FAST_DECAY: u8 = 192;
/// Wear levels at which the ground changes look.
pub const WEAR_TRAMPLED: u8 = 24;
pub const WEAR_DIRT: u8 = 80;
/// How much darker a way worn over bare rock is drawn at its most trodden
/// (WEAR_PACKED), from nothing at WEAR_TRAMPLED (the owner, 2026-12-05:
/// roads on stone shown by making them darker).
pub const ROCK_WORN_DARK: f32 = 0.35;
pub const WEAR_PACKED: u8 = 160;
/// Wheat dies above this wear; fields do not spread onto ground above WEAR_NO_SOW.
pub const WEAR_KILLS_CROP: u8 = 56;
pub const WEAR_NO_SOW: u8 = 36;
/// Tree canopy is worn away above this wear, so forest trails become visible.
pub const WEAR_KILLS_CANOPY: u8 = 120;
/// The tree map (`world::Tree`): a tree to each TREE_CELL x TREE_CELL square
/// at most, as the forests are grown; its crown 1.0 to 7.0 px across in
/// steps of TREE_R_STEP.
pub const TREE_CELL: usize = 5;
/// How thick the forests grow, as a share of what the land would bear
/// (`World::forest_chance`: the trees grown on a map, and the seedlings that
/// take root): a fifth thinner since 2026-12-05, the owner: "lets make the
/// future generated forestes alot let dens like 20% less dens, now there is
/// to many trees" - a tree gives the logs it did ("no change to the logs cut
/// down needed"). Saved games too: their forests are grown anew on loading
/// (`save::MAP_TURN` not raised), what was felled, planted or built kept.
pub const FOREST_SHARE: f32 = 0.8;
pub const TREE_R_STEP: f32 = 0.4;

// --- Navigation costs (per cell; 0 = blocked) ------------------------------
/// A cell is blocked when at least this many of its 16 pixels are built on.
/// Lower and narrow gaps between houses seal shut; higher and people cut corners.
pub const BLOCK_PIXELS: u32 = 7;
/// A pasture's fence stops this far short of a building in its way: room
/// for the cell its door opens onto and a cell to walk past (px).
pub const FENCE_BERTH: f32 = 10.0;
/// A road is five times cheaper to walk than grass (the owner, 2026-11-20):
/// people keep to the roads unless the way round is five times as long.
pub const COST_ROAD: u32 = 4;
/// A bridge costs as a road to cross (the owner, 2026-12-06: people take one
/// as gladly as any road, a stream's too - at ten times ordinary ground till
/// then, 200, crossed only where the water had to be, and never where a
/// stream could be waded). One more than a road's: a bridge's cell is told
/// by its cost (`nav`).
pub const COST_BRIDGE: u32 = 5;
/// Across a storage yard: only to fetch or stack there, never on the way through.
pub const COST_YARD: u32 = 160;
/// The dead climb a wall's timber (its stairs, a tower on it) at
/// WALL_CLIMB_PACE of their walking pace and wade a moat at MOAT_WADE_PACE;
/// on their way a cell of wall or moat costs them COST_CLIMB, so they
/// rather go by a gatehouse near by. A stone wall a skeleton climbs where
/// its way leads over it: WALL_CLIMB_TICKS at its foot, the way up - 20 s,
/// out of reach of the blades up there as the soldiers are of its own -
/// then over it at its walking pace (the owner, 2026-11-29: "20s before the first
/// blow, on the wall they will move normal speed again"; till then at
/// WALL_CLIMB_PACE all the way over, 16 px in some 760 ticks, a blow at
/// the front rank after 143).
pub const WALL_CLIMB_TICKS: u16 = 400;
pub const COST_CLIMB: u32 = 240;
/// A cell shut by a stone wall costs the dead COST_STONE: they go by any
/// other way, and come to the wall only where there is none, for a giant.
pub const COST_STONE: u32 = 254;
pub const WALL_CLIMB_PACE: f32 = 0.06;
pub const MOAT_WADE_PACE: f32 = 0.3;
/// The living wade a moat too (the owner, 2026-11-30: "normal soldiers,
/// and npcs can walk across moats slowly") - villagers, their carts and
/// every soldier - at MOAT_WADE_PACE; a cell of it costs them COST_MOAT on
/// their way, as much dearer than grass as it is slower, so they take it
/// only where the way round is some three times as long. To the dead it
/// stays COST_CLIMB.
pub const COST_MOAT: u32 = 66;
/// A cell of a trap's ground (`sim::trap`) costs the living this; the dead
/// see no trap.
pub const COST_TRAP: u32 = 64;
pub const COST_GRASS: u32 = 20;
pub const COST_ROUGH: u32 = 26;
pub const COST_WADE: u32 = 56;
/// What the dead pay more to cross a cell for natural hard ground close by
/// (`nav::clearance`; a play tester, 2026-11-29: the 10 px nearest a
/// mountain, 5 px from a river - siege-plan.md, R1): by how many cells off
/// the rock lies - one, two, three - and beside water.
pub const CLEAR_ROCK: [u32; 3] = [120, 60, 30];
/// How far out, in walking cells, the dead's nav measures each cell's room
/// from rock and water no one wades (`nav::Nav::room`), and how far about
/// a cell it looks for the most room - the middle of the valley or pass it
/// lies in (`nav::Nav::ridge`).
pub const ROOM_MOST: u32 = 40;
pub const RIDGE: usize = WIDE_CELLS as usize;
/// The wide berth the dead keep from rock and water no one wades on the
/// march (the owner, 2026-12-01: "keeping away from the mountain should be
/// promoted ... walk quite some distance so the army does not scrape the
/// walls"; `nav::wide`, `dokumentation/horde-plan.md`, *The wide berth*):
/// a cell WIDE_CELLS walking cells (128 px) off it costs them nothing more,
/// one beside it WIDE_PEAK more, as the square of how near between. It
/// fades by the town: whole beyond WIDE_FADE_OUT px of its works and doors,
/// none within WIDE_FADE_IN (`tide::TideAsk::make`) - there they go for the
/// stretch of wall they come to. And on the march, far from the town, one
/// of a raid nearer it than WIDE_KEEP cells (96 px) - no more than
/// WIDE_BERTH of the room the middle of its valley or pass has - is not
/// pushed across to its place in the column, and steps away from it, up
/// to WIDE_REPEL px a tick, the nearer the harder (`Game::keeps_rank`): the
/// column narrows there and its flank keeps off the land. Picked on the S
/// valley and the valleys of the raid trials (`svalley`, `raidtrials
/// --layout valley`, 2026-12-01): a walker within 8/16/32 px of rock or a
/// lake on the march 0.0/0.3/3.2% of the time on the S valley, 4.2/16.5/35%
/// before.
pub const WIDE_CELLS: f32 = 32.0;
pub const WIDE_PEAK: f32 = 90.0;
pub const WIDE_FADE_IN: f32 = 100.0;
pub const WIDE_FADE_OUT: f32 = 400.0;
pub const WIDE_KEEP: f32 = 24.0;
pub const WIDE_BERTH: f32 = 0.5;
pub const WIDE_REPEL: f32 = 0.3;
pub const CLEAR_BANK: u32 = 60;
/// Soldiers and the dead wade a stream (the owner, 2026-11-26: "giants, and
/// soldiers should not have issues with these small streams"): water no
/// wider across than WADE_WIDEST px, none of it deep - the streams run 1 to
/// 5.6 px, rivers 7 and up. Slowly, at MOAT_WADE_PACE; a cell of it costs
/// them COST_WADE. Villagers keep to the bridges and fords.
pub const WADE_WIDEST: u32 = 6;
/// The dead wade a river too (the owner, 2026-11-29: "we make the enemy be
/// able to walk rivers, but not lakes, they will just be slow like in the
/// moats. walls needs to be build over the rivers now"): water no wider
/// across than RIVER_WIDEST px - the broadest river is 40, a wall crosses
/// water up to WALL_WATER_SPAN - shallow or deep, but not the sea; a lake,
/// broader than that, stops them as before (a pond no broader is waded).
/// At MOAT_WADE_PACE; a cell of it costs them COST_RIVER on their way, as
/// much dearer than open ground as it is slower. A river no longer shuts a
/// town off, and its wall has to go over it. Soldiers wade one too since
/// 2026-12-05 (the owner: "lets make rivers fordable for soldiers like the
/// enmy can" - "but lakes is not fordable, or passable"), but not a company
/// on guard (`war::Ground`); villagers keep to the bridges.
pub const RIVER_WIDEST: u32 = 48;
/// And a river is a channel: so many px of water on along its course,
/// either way, from the middle of the way across it (`nav::narrow`) - which
/// a lake's rim is not, however short a run through it.
pub const RIVER_COURSE: u32 = 12;
pub const COST_RIVER: u32 = 68;
/// A giant strides through a river or a stream at GIANT_WADE_PACE of its
/// pace (the owner, 2026-11-29: "giants can keep there speed threw rivers,
/// or just like 20-25% slower") - not a moat, which slows it as it does
/// the rest.
pub const GIANT_WADE_PACE: f32 = 0.78;
pub const COST_FIELD: u32 = 32;
pub const COST_FOREST: u32 = 34;
/// Cell-average wear at which ground is as cheap as it gets.
pub const WEAR_FULL_ROAD: u32 = 80;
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
/// A felled tree lying no farther from a forester's hut than its nearest standing tree and this
/// is its own to chop up; one farther off is left (another hut's).
pub const TRUNK_SLACK: f32 = 32.0;
/// Within this of its hut, a felled tree lying is always a forester's own.
pub const TRUNK_OWN: f32 = 160.0;
/// How often a logistics center's, the hall's or a mine's horses not fed at dawn are fed, once hay is there.
pub const LATE_FEED_TICKS: u64 = 150;
/// Of each weapon (shields, swords, bows) the town always wants at least this many,
/// garrisons or not: the smiths make them whenever there are fewer.
pub const ARMS_FLOOR: u32 = 10;
/// Villagers found a hay cutter while the horses want more hay, and another for every so many horses
/// (12 till 2026-11-30, the owner's: "decrease them by 50%, first one can stay";
/// 24 till 2026-12-02, the owner: one in a town of 350 "produced far more than i needed").
pub const HORSES_PER_HAY_CUTTER: u32 = 96;
/// Sunrise and sunset as fractions of the day, the same in every season:
/// 03:12 and 20:48 (an hour earlier and an hour later since 2026-11-20, the
/// owner: a longer day, at both ends).
pub const SUNRISE: f32 = 0.175 - 1.0 / 24.0;
pub const SUNSET: f32 = 0.825 + 1.0 / 24.0;
/// A building in hand takes one of TURNS angles (every 15 degrees since 2026-11-20; 30 before): Q and E
/// step through them, a drag aims to the nearest (the owner, 2026-11-20).
pub const TURNS: f32 = 24.0;
/// The mouse must move DRAG_AIM screen pixels from where it went down before
/// dragging aims a building: a click that slips - the hand already off to
/// the next spot as the button comes up - or the view moving under a still
/// mouse, turns nothing. (Until 2026-11-20 it was 3 world pixels, 12 screen
/// pixels zoomed in, and counted the view moving: houses turned by
/// themselves, and the next kept the turn.)
pub const DRAG_AIM: f32 = 40.0;
/// A house in hand snaps beside a house only while turned to within this
/// of the row's way (radians): turned further it is free.
pub const SNAP_TURN: f32 = 0.2;
/// At most this many notices show under the top bar; a new one lets the oldest go.
pub const NOTES_MOST: usize = 4;
/// The minimap's side, in UI pixels; it is drawn again from the world every MINIMAP_TICKS.
/// The player drags its top left corner to make it smaller or larger, from
/// MINIMAP_MIN to MINIMAP_MAX and no more than a third of the screen's
/// height (room for the cards at the right above it), kept in
/// `settings.txt` (the owner, 2026-12-02). (94 till then: 90 leaves the
/// tabs room beside it on a 1920 x 1080 screen.)
pub const MINIMAP: i32 = 90;
pub const MINIMAP_MIN: i32 = 48;
pub const MINIMAP_MAX: i32 = 160;
/// The town hall's gold ring on the minimap: its radius in the minimap's
/// fine pixels (a quarter of a UI pixel each).
pub const MINIMAP_HOME: i32 = 6;
pub const MINIMAP_TICKS: u64 = 40;
/// Buildings on the minimap (since 2026-11-21): a pixel of it under any is
/// looked at every MINIMAP_LOOK world pixels, and tinted toward MINIMAP_ROOF
/// from MINIMAP_BUILT.0 (a corner of a house) to MINIMAP_BUILT.1 (built over
/// by 1 / MINIMAP_BUILT_FULL or more) - never full, so the land shows through.
pub const MINIMAP_LOOK: f32 = 4.0;
pub const MINIMAP_ROOF: [u8; 3] = [196, 64, 48];
pub const MINIMAP_BUILT: (f32, f32) = (0.55, 0.8);
pub const MINIMAP_BUILT_FULL: f32 = 3.0;
/// The hall also has a field covering the whole map, for newcomers and anyone
/// far out. It is big, so it is rebuilt rarely and given longer to finish.
pub const FAR_REFRESH_TICKS: u64 = 1800;
pub const FAR_INSTALL_DELAY: u64 = 1200;
/// Most windowed fields rebuilt per refresh round.
pub const HUB_FIELDS_PER_ROUND: usize = 96;
/// Of those, at most HUB_FIELDS_IN_TURN a round that only feet have changed since (roads worn):
/// those whose ground changed (a building placed) come first and are not limited by it.
pub const HUB_FIELDS_IN_TURN: usize = 8;
/// A straight chord replaces a grid path when it costs at most this factor more.
pub const CHORD_SLACK: f32 = 1.05;

// --- People ----------------------------------------------------------------
/// Walking speed in pixels per tick.
pub const NPC_SPEED: f32 = 1.4;
/// Walking is faster on ground others have walked before, and the more it has
/// been walked the faster: from nothing extra on fresh ground up to this much
/// on a road worn as far as it goes. Faster paths draw more feet, which wears
/// them further.
pub const ROAD_PACE: f32 = 1.7;
/// (30 since 2026-12-01, the owner's; 35 from 2026-11-26, 30% fewer, the
/// owner: "the game needs to slow down"; 50 and 8 till then.)
pub const START_SETTLERS: u32 = 30;
/// And the militia and bowmen there from the start, to explore with (the
/// owner, 2026-12-07: 2 of each; 4 militia from 2026-12-04 till then). The
/// bowmen with a full quiver of wooden arrows each.
pub const START_MILITIA: u8 = 2;
pub const START_BOWMEN: u8 = 2;
/// The settlers' wagons bring arms for START_KIT more of the militia and as
/// many bowmen (the owner, 2026-12-07): a wooden spear, a wooden shield and
/// a bow each, and a quiver of wooden arrows (ARROWS_CARRIED) for each bow.
pub const START_KIT: u32 = 4;
/// Every building but a house and a wall section costs this much more wood,
/// stone and bricks than its table says (the owner, 2026-11-26: "20-40%").
pub const COST_RAISE: f32 = 1.3;
pub const START_CHILDREN: u32 = 6;
/// (As much as the barn beside the town hall holds: about 17 days for all
/// of them.)
pub const START_FOOD: u32 = 1000;
/// Wood for fifteen houses (200 until 2026-11-21, the owner's) - and on a
/// generated map STEPPE_WOOD more since 2026-11-26: its start is a steppe
/// (`world::START_STEPPE`), no trees on the first sites to fell for their
/// wood.
/// 600 in all with START_WOOD_EXTRA since 2026-11-29 (960 before), so it
/// fits in the one yard beside the hall (YARD_HOLDS). (The owner asked for
/// at most 500; with 500 a town of its own had no stone quarry by
/// midsummer, `tests/roads.rs`, and he took 600.)
pub const START_WOOD: u32 = 300;
pub const STEPPE_WOOD: u32 = 240;
/// The goods table's production and consumption are averages over the last
/// FLOW_DAYS days; its arrows the latest half of them against the half
/// before (owner, 2026-11-21: four days, trend over two).
pub const FLOW_DAYS: usize = 4;
/// And 60 more when the player places the hall to start a game (`Command::Place`).
pub const START_WOOD_EXTRA: u32 = 60;
/// Every so many ticks, sites marked as under the trees are looked at again (their outline).
pub const SITE_TREES_CHECK: u64 = 40;
/// Hay for the first horses, until there is a farm to mow.
pub const START_HAY: u32 = 40;
/// How far round a building its trees are felled and its loose stones mined
/// first (clearance): a strip of open ground about it (the owner,
/// 2026-12-04: "we should also auto clear a small area around the building";
/// 2 till then, so that no crown hung over it).
pub const SITE_MARGIN: f32 = 6.0;
/// And how far round its door (`Building::ground`).
pub const DOORWAY: i32 = 5;
/// A clearer fells a crown from within this of it.
pub const CLEAR_REACH: f32 = 2.5;
/// A feller stopped short of a tree's middle - a wall, water in the way -
/// fells it from within this of it (no crown is wider than 7).
pub const AXE_REACH: f32 = 8.0;
/// A villager mowing for hay carries this many units back.
pub const HAY_CARRY: u8 = 5;
/// A pen feeds its horses in spring and summer while at least this share of it is grass.
pub const PEN_GRASS: f32 = 0.3;
/// A house is one household: two adults and their children.
pub const HOUSE_CAPACITY: u8 = 5;
pub const HOUSE_ADULTS: u8 = 2;
/// A town house - from TOWN_HOUSE_PEOPLE villagers, when there is stone -
/// sleeps TOWN_HOUSE_CAPACITY people, up to TOWN_HOUSE_ADULTS grown-ups (6
/// since 2026-11-25, the owner's; 10 before, and 4 before 2026-11-21). Villagers
/// open a stone quarry at STONE_MINE_PEOPLE (80 until 2026-11-24: the first
/// stone roads came only late in summer, or not at all; 60 until 2026-11-26,
/// when the owner had it come before any coal or iron mine, which open at 40). From TOWN_HOUSE_PEOPLE too, two
/// cottages side by side in a row are joined into one (`Game::plan_joins`),
/// JOINS_AT_ONCE pairs at a time, for JOIN_WOOD wood (no stone: the town
/// seldom keeps any).
pub const TOWN_HOUSE_CAPACITY: u8 = 25;
pub const TOWN_HOUSE_ADULTS: u8 = 6;
pub const JOINS_AT_ONCE: usize = 2;
pub const JOIN_WOOD: u32 = 30;
pub const TOWN_HOUSE_PEOPLE: usize = 100;
pub const STONE_MINE_PEOPLE: usize = 40;
/// Days without food before a villager dies.
pub const STARVE_DAYS: u8 = 4;
/// Immigrants stream in every day (the owner, 2026-11-26: "don't make them
/// all pop in at once"). Each morning, while there is food in store to see
/// everyone through to the next harvest, the day's newcomers make up their
/// minds - IMMIGRANTS_PER_DAY and more by the town's size, winter the same
/// (`IMMIGRATION_BY_SEASON`) - and the day's groups set out one by one,
/// spread from morning to late afternoon; a group whose hour comes while
/// MAX_HOMELESS are without a roof, the stores are short or the population
/// is locked full does not come, nor wait: nothing is kept for another day
/// (till then up to IMMIGRANTS_WAITING waited, and came all together). At
/// least GROUP_MIN to a group - about a third of them children if that
/// leaves more than two grown. A group of
/// WAGON_GROUP or more brings a horse-drawn wagon with WAGON_FOOD food; the
/// horse and the wagon stay. The roads are looked down every IMMIGRATION_TICKS.
pub const IMMIGRATION_TICKS: u64 = 600;
/// (Doubled 2026-11-18, for a town that grows faster; and 30% more again
/// on 2026-11-21, the owner - with the same groups a day, each a third
/// larger.)
/// (Since 2026-11-26, the owner: "the game needs to slow down ... make sure
/// everyone streams in no matter what every day, in a group per day". With
/// nothing holding them back - till then eight homeless did - 15.6 and 13%
/// of the people, or even 30% fewer, grew a town to 1300 by the first raid
/// and 4000 by the end of Y2, which then starved: 4 a day and 1% of the
/// people aim at about 200 by the end of Y1, 450 by the end of Y2.)
/// (Since 2026-12-03 both 1.4 times what they were, 4 and 1%: what the
/// town's happiness drew, gone that day.)
pub const IMMIGRANTS_PER_DAY: f32 = 5.6;
/// Immigration rises after the first year (the owner, 2026-12-16: "after
/// year one we want to increase the population gain by 10% the first six
/// months ... the next six months of that year ... 20% from ... what we
/// have right now. Then the year after that we do 30%"): the day's
/// newcomers by half year - Y1's two, Y2's two - and IMMIGRATION_LATER
/// from Y3 on. Immigration only, not births.
pub const IMMIGRATION_BY_HALF_YEAR: [f32; 4] = [1.0, 1.0, 1.1, 1.2];
pub const IMMIGRATION_LATER: f32 = 1.3;

/// What the day's newcomers are multiplied by on `day` (IMMIGRATION_BY_HALF_YEAR).
pub fn immigration_growth(day: u32) -> f32 {
    IMMIGRATION_BY_HALF_YEAR.get((day / (YEAR_DAYS / 2)) as usize).copied().unwrap_or(IMMIGRATION_LATER)
}
pub const IMMIGRANTS_WAITING: f32 = 16.0;
pub const GROUP_MIN: u32 = 4;

/// The population lock's cap goes up and down by this on the town screen
/// (the owner, 2026-11-24), and no higher than POP_CAP_MOST.
pub const POP_CAP_STEP: u32 = 100;
pub const POP_CAP_MOST: u32 = 99_900;
pub const GROUPS_PER_DAY: u8 = 1;
/// Immigration grows with the town (owner, 2026-11-19): IMMIGRANT_SHARE of
/// its people more a day, up to IMMIGRANT_DAYS days' worth waiting, one
/// more group a day for every GROUP_PEOPLE people (the day's wave split
/// between them, each by its own road), and one more without a roof
/// allowed for every HOMELESS_PEOPLE.
pub const IMMIGRANT_SHARE: f32 = 0.014;
pub const IMMIGRANT_DAYS: f32 = 4.0;
pub const GROUP_PEOPLE: usize = 50;
pub const HOMELESS_PEOPLE: usize = 20;
pub const WAGON_GROUP: u32 = 6;
/// A group of HORSE_GROUP or more leads a second horse in besides.
pub const HORSE_GROUP: u32 = 10;
/// A farm keeps up to FARM_HORSES spare horses (none since 2026-11-20: farms have no pen for them).
pub const FARM_HORSES: u8 = 0;
pub const WAGON_FOOD: u32 = 60;
/// Nobody walks the roads by night: whoever is still more than CAMP_FAR from
/// the town hall at bedtime makes camp - a fire, and a tent for every two -
/// with those of their group within CAMP_STOP, and goes on in the morning.
pub const CAMP_FAR: f32 = 400.0;
/// From CAMP_LOOK of the day (an hour) before dark, a group far from the
/// town looks along its road ahead, up to CAMP_LOOK_REACH, and up to
/// CAMP_ASIDE either side of it, for a clearing CAMP_ROOM across (from its
/// middle) to camp in; the first with no tree is its camp, where each stops
/// on coming within CAMP_STOP of it. At dark, with none found, they camp
/// where they are - the spot with fewest trees within CAMP_ASIDE - and its grown-ups
/// fell trees on it until no more than CAMP_TREES_LEFT of its ground (in
/// pixels counted every other one, of about 310) is under them - room
/// enough. Of the logs, CAMP_FIRE_LOGS feed the fire; the rest are left
/// lying, rotting away in LOGS_DAYS.
pub const CAMP_LOOK: f32 = 1.0 / 24.0;
pub const CAMP_LOOK_REACH: f32 = 150.0;
pub const CAMP_ASIDE: f32 = 40.0;
pub const CAMP_STOP: f32 = 50.0;
pub const CAMP_ROOM: f32 = 20.0;
pub const CAMP_FIRE_LOGS: u8 = 2;
pub const CAMP_TREES_LEFT: u32 = 30;
/// Groups on the road within CAMP_JOIN of each other at dusk camp together -
/// twenty minutes' walk (100 ticks at NPC_SPEED): the group nearer the map's
/// edge holds off looking for a clearing and joins the other's camp, as one
/// of its guests (`Camp::guests`, up to three groups besides its own).
pub const CAMP_JOIN: f32 = 140.0;
pub const LOGS_DAYS: u32 = 60;

// --- Old roads -------------------------------------------------------------------
/// Roads laid long ago run from this many gates at the map's edges in toward
/// the start. They never fade, are quick to walk, and nothing is built or sown
/// on them; travellers and newcomers come and go by them.
pub const OLD_ROADS: u32 = 4;
/// Of OLD_ROAD_WAYS ways an old road might wind, it takes the one with the
/// least water to cross. Every bridge counts as OLD_BRIDGE_COST steps of
/// road besides its length, and a long one more again (its length squared
/// over OLD_BRIDGE_SPAN) - so a road would rather wind round than bridge,
/// and rather bridge a stream twice than a lake once. Where it must cross,
/// it looks up to OLD_BRIDGE_REACH steps along both banks for where the
/// water is narrowest - past a river's pool, if need be.
pub const OLD_ROAD_WAYS: u32 = 24;
pub const OLD_BRIDGE_COST: usize = 150;
pub const OLD_BRIDGE_SPAN: usize = 40;
pub const OLD_BRIDGE_REACH: usize = 120;
/// Before it bridges, an old road looks for a way round on dry land, within
/// OLD_DETOUR_MARGIN pixels of the crossing; it goes round if that is no more
/// than OLD_DETOUR times as long as the way across.
pub const OLD_DETOUR: f32 = 4.0;
pub const OLD_DETOUR_MARGIN: f32 = 640.0;
/// Walking speed on an old road, relative to grass.
pub const OLD_ROAD_PACE: f32 = 1.6;

// --- Stone roads -------------------------------------------------------------
/// Walking speed on a stone road, relative to grass (the owner, 2026-11-22).
pub const PAVED_PACE: f32 = 2.0;
/// Stone a day the town spends on stone roads (the town plan's ROADS
/// slider): at most ROAD_BUDGET_MAX, ROAD_BUDGET to start with.
pub const ROAD_BUDGET_MAX: u8 = 100;
pub const ROAD_BUDGET: u8 = 10;
/// Pixels of road one stone paves (13 since 2026-11-30, the owner: "increase
/// by 30% pavement per stone"; 10 before).
pub const PAVE_PX: u32 = 13;
/// Ticks to lay one pixel of stone road.
pub const PAVE_TICKS: u32 = 20;
/// Only the busy ways are paved (the owner, 2026-11-22): a stretch is
/// begun on a path worn to PAVE_WEAR (240 until 2026-11-23, when the owner
/// saw few roads by day 8: then also ROAD_BUDGET 5 and PAVE_PX 4), and
/// followed out as far as the path is worn to PAVE_EDGE - packed road, not
/// a lightly walked one.
pub const PAVE_WEAR: u8 = 200;
/// Up to ROAD_PAVERS free hands, and one more for every PEOPLE_PER_PAVER
/// people, pave before taking any other errand while the day's road stone
/// lasts (the owner, 2026-11-24: before, paving was the last odd job, and
/// a growing town never got to it).
pub const ROAD_PAVERS: usize = 2;
pub const PEOPLE_PER_PAVER: usize = 50;
pub const PAVE_EDGE: u8 = WEAR_PACKED;
/// After a look for a path to pave found none, ticks before the next.
pub const PAVE_RETRY: u64 = 600;

// --- Alehouses --------------------------------------------------------------
/// Each alehouse seats as many drinkers of an evening as its tables do
/// (`Pose::seats`): 24 (16 till 2026-12-02). (The tavern, 32 seats and 20
/// beds, and the travellers it lodged went that day, the owner's: "remove
/// the tavern ... drop the tavern completely and travelers to".)
/// Villagers found the first alehouse by the hall once the town is
/// ALEHOUSE_PEOPLE; then one among the houses that have no inn within
/// TAVERN_WALK_SECS, once ALEHOUSE_HOUSES of them are lived in.
pub const ALEHOUSE_HOUSES: usize = 6;
pub const ALEHOUSE_PEOPLE: usize = 100;
/// Where the houses with no inn stand thickest (the owner, 2026-11-22): the
/// spot with the most of them within ALEHOUSE_GATHER px, ALEHOUSE_HOUSES of
/// them at least within ALEHOUSE_NEAR; never within ALEHOUSE_SPACING px of
/// another alehouse, built or a site.
pub const ALEHOUSE_GATHER: f32 = 100.0;
pub const ALEHOUSE_NEAR: f32 = 150.0;
pub const ALEHOUSE_SPACING: f32 = 200.0;
/// How far (cells) an inn's flow field reaches: room for a walk of
/// TAVERN_WALK_SECS along the roads.
pub const INN_RADIUS: usize = 240;

// --- Market, mill, bakery and dock ----------------------------------------------
/// Markets hand out food to the houses around them: households eat at a
/// market within MARKET_REACH. Villagers found one wherever MARKET_UNSERVED
/// houses or more, within MARKET_CLUSTER of one another, have none in reach
/// (since 2026-11-26; one for every MARKET_PEOPLE of them, in a
/// neighbourhood with none within MARKET_SPACING, before). Carters
/// keep each one stocked with up to MARKET_FOOD food from the stores.
pub const MARKET_PEOPLE: usize = 40;
pub const MARKET_SPACING: f32 = 250.0;
pub const MARKET_REACH: f32 = 250.0;
pub const MARKET_UNSERVED: usize = 6;
pub const MARKET_CLUSTER: f32 = 200.0;
pub const MARKET_FOOD: u32 = 60;
/// A mill grinds a unit of grain to flour in MILL_TICKS, MILL_BATCH units a
/// batch (the owner, 2026-12-01: "make the mill batch produce flour in 5
/// instead of 1" - five times as long, the same flour a day; MILL_TICKS 60
/// till 2026-12-03, the owner: "make windmill 50% slower"); a bakery bakes
/// two of flour and BAKE_COAL coal into three loaves in BAKE_TICKS (no coal
/// till 2026-12-01, the owner: "make bakery take flour + coal to make
/// bread"; BAKE_TICKS 120 till 2026-12-02, the owner: "half the production
/// of a bakery per day" - the same batch, twice as long; 240 till 2026-12-03,
/// the owner: "40% longer to produce a single batch"). Villagers found a mill once
/// there is this much grain in store, a bakery for every mill, and a pair of
/// them for every PEOPLE_PER_MILL people (100 till 2026-11-30, the owner's:
/// "decrease the mills by 30%, first can stay unchanged" - the first comes
/// at any size; past the first few the grain, not the cap, set how many, so
/// the cap is set below what the towns had: two grown 80 days had one per
/// 145 people).
pub const MILL_TICKS: u32 = 120;
pub const MILL_BATCH: u8 = 5;
/// The wind changes over about this many ticks (some hours of a day). A
/// windmill turns at a speed set by the wind: in a gale it grinds WIND_MILL.1
/// times as fast as in a calm, where it grinds WIND_MILL.0 times as fast.
pub const WIND_TICKS: f32 = 1800.0;
/// Rain: the ground dries over DRY_DAYS of a day once it stops. In a storm
/// lightning may strike once in every LIGHTNING_TICKS.
pub const DRY_DAYS: f32 = 0.33;
pub const LIGHTNING_TICKS: u64 = 240;
pub const WIND_MILL: (f32, f32) = (0.4, 1.6);
/// A brewery makes two ale from two wheat, potatoes or honey every
/// BREW_TICKS. Villagers found one once they are BREWERY_PEOPLE and have
/// something to brew, and another for every BREWERY_MORE more. Ale is drunk
/// at the alehouse: of an evening every grown-up there has one while there is
/// any (ALE_PACE). (At supper too, and the whole town's work faster by how
/// many drank, till 2026-12-03.)
pub const BREW_TICKS: u32 = 480;
pub const BREWERY_MORE: usize = 150;
/// A horse farm raises a horse every HORSE_TICKS of work, while there are
/// fewer than HORSES_PER_MINE for every mine and its horses are fed. Each
/// mine's pair walks its capstan, which then digs HORSE_BOOST times as fast
/// - on days the pair has been fed: a unit of hay a horse a day (hay only),
/// MINE_HAY_PER_HORSE at a mine. Villagers found a horse farm by the stores
/// once they have a mine and HORSE_PEOPLE people. (The boost 1.5 until
/// 2026-12-03, the owner: "only get 30% boost from horses".)
pub const HORSE_TICKS: u32 = 4800;
pub const HORSE_BOOST: f32 = 1.3;
pub const HORSES_PER_MINE: u32 = 2;
/// The hay a horse at a mine or quarry eats a day, gin and cart horses alike
/// (the owner, 2026-12-02: "2x in all the mines / quarrys"); 1 elsewhere.
pub const MINE_HAY_PER_HORSE: u32 = 2;
/// A smith walks a round of the work yard's spots (`building::FORGE_SPOTS`)
/// once a batch, but never quicker than WORK_ROUND_MIN ticks: for the eye
/// only, the work counts all the same.
pub const WORK_ROUND_MIN: u32 = 160;
/// A breeder's round of the horse farm takes STABLE_ROUND ticks.
pub const STABLE_ROUND: u32 = 600;
/// A miner's round (down the shaft, the ore cart, the pick) takes MINE_ROUND ticks.
pub const MINE_ROUND: u32 = 480;
/// A mine also keeps a horse cart of its own and MINE_CART_HORSES more horse
/// to draw it: once MINE_CART_LOAD of its stone, coal or ore waits, its
/// first miner drives it to the nearest store with room and brings the
/// cart back. Haulers leave a mine with its own cart alone.
pub const MINE_CART_HORSES: u32 = 1;
pub const MINE_CART_LOAD: u8 = 10;
/// A horse farm starts with a breeding pair, and never lets go of it.
pub const STABLE_KEEPS: u8 = 2;
/// Stores work out afresh what to pull and what to empty every FLOW_TICKS
/// (and whenever something is built or removed). At most HAUL_LOADS loads
/// are set out at a time between any two stores.
pub const FLOW_TICKS: u64 = 1200;
pub const HAUL_LOADS: u32 = 4;
/// A hauler weighs each load by what it can carry of it over the walk to
/// the store and on to where it goes, plus HAUL_WALK px (so that the very
/// nearest do not win on a step or two alone).
pub const HAUL_WALK: f32 = 40.0;
/// Of all the errands taken on, at least one in TARGET_TRIPS is a load by
/// the player's targets and ticks on the yards and barns, while there is one
/// to carry (the owner, 2026-12-03: "a minimum of like 10% of all work").
pub const TARGET_TRIPS: u32 = 10;
/// Less than a full load is carried to a target only from a store within
/// this many px ("so he does not travel across the world for 5 leather").
pub const TARGET_NEAR: f32 = 300.0;
/// A carpenter makes from wood: two barrels from a unit, a cart from three,
/// a horse cart from five, each batch in so many ticks.
pub const BARREL_TICKS: u32 = 240;
pub const CART_TICKS: u32 = 600;
pub const HORSE_CART_TICKS: u32 = 900;
/// Barrels in a store: each keeps BARREL_KEEPS of fish and meat from
/// spoiling (without, a third of a catch handed in spoils), and each of the
/// first BARRELS_COUNTED adds BARREL_ROOM of room for food, meat, fish and ale.
/// A brewery fills one with every batch. The first settlers bring START_BARRELS.
pub const BARREL_KEEPS: u32 = 20;
pub const BARRELS_COUNTED: u32 = 20;
pub const BARREL_ROOM: u32 = 10;
pub const START_BARRELS: u32 = 10;
/// Villagers found a carpenter's once they are CARPENTER_PEOPLE; it makes
/// barrels for one in BARREL_PEOPLE (no more than BARRELS_COUNTED for each
/// main store, and four for each brewery), carts for one in CART_PEOPLE (no
/// more than CARTS_LOOSE and one for each logistics hauler) and horse carts
/// for one in HORSE_CART_PEOPLE (no more than a logistics center's rail holds).
pub const CARPENTER_PEOPLE: usize = 40;
pub const BARREL_PEOPLE: u32 = 3;
pub const CART_PEOPLE: u32 = 25;
pub const CARTS_LOOSE: u32 = 4;
pub const HORSE_CART_PEOPLE: u32 = 30;
/// A hauler with a cart carries CART_LOADS times as much; with a horse cart
/// HORSE_CART_LOADS times, at HORSE_CART_PACE. A horse cart needs one of
/// the spare horses - those not at a mine's gin - fed that day.
pub const CART_LOADS: u32 = 3;
pub const HORSE_CART_LOADS: u32 = 6;
pub const HORSE_CART_PACE: f32 = 1.4;
/// The hauler (`Kind::Logistics`): room for carts, horse carts and hay;
/// villagers found one for every LOGISTICS_PEOPLE people (since 2026-11-20;
/// before, one at 120 people once there was a cart).
/// Room for 12 horse carts since 2026-11-24 (8 before): one for each of an
/// upgraded center's haulers.
pub const LOGISTICS_STORE: (u32, u32, u32) = (12, 12, 60);
/// A hauler's haulers (owner, 2026-11-20): LOGISTICS_STAFF of its own,
/// always, first in the work order, never let go for want of work; no temps
/// (LOGISTICS_TEMPS; until then 2 staff and up to 4 temps from the jobless).
/// 6 since 2026-11-24 (4 before; the owner's), 12 upgraded.
pub const LOGISTICS_STAFF: u8 = 6;
/// War is on from this many days before a raid (`Game::at_war`): the
/// soldiers' stores are filled first.
pub const WAR_WARNING_DAYS: u32 = 1;
pub const LOGISTICS_TEMPS: u8 = 0;
pub const LOGISTICS_PEOPLE: usize = 80;
/// Where villagers found a hauler (the owner, 2026-11-22): where the most
/// industry jobs are within LOGISTICS_GATHER px, and never within
/// LOGISTICS_SPACING px of another hauler.
pub const LOGISTICS_GATHER: f32 = 200.0;
pub const LOGISTICS_SPACING: f32 = 250.0;
/// And with at least one side along a road (the owner, 2026-11-24): a side
/// of its outline is on the road where at least half of it has road within
/// ROADSIDE_GAP px outside it - past the 5 px of open ground the villagers
/// leave round what they build. Such a spot is worth LOGISTICS_ROADSIDE
/// industry jobs more within LOGISTICS_GATHER than one without.
pub const ROADSIDE_GAP: i32 = 10;
pub const LOGISTICS_ROADSIDE: f32 = 10.0;
/// A logistics center upgraded (on its card) takes twice LOGISTICS_STAFF
/// haulers of its own (owner, 2026-11-21) - for LOGISTICS_UPGRADE, brought
/// and built in (`UPGRADE_WORK`; 100 gold till 2026-11-26).
/// (Twice what it was since 2026-11-27, the owner: "make upgrades 2x
/// expensive, that will promote new buildings instead of just upgrading";
/// 40 wood and 20 stone before; and UPGRADE_BRICKS bricks.)
pub const LOGISTICS_UPGRADE: [(crate::sim::npc::Cargo, u32); 3] = [(crate::sim::npc::Cargo::Wood, 80), (crate::sim::npc::Cargo::Stone, 40), (crate::sim::npc::Cargo::RoofTiles, UPGRADE_BRICKS)];
pub const HORSE_PEOPLE: usize = 70;
pub const BREWERY_PEOPLE: usize = 60;
/// A spinner spins a unit of wool or hemp into a unit of yarn in SPIN_TICKS:
/// about 15 a day with both its places filled (since 2026-12-04, the owner's;
/// 240 ticks and 34 a day before).
pub const SPIN_TICKS: u32 = 540;

// --- Clothing (`dokumentation/clothing-plan.md`) ------------------------------
/// A weaver weaves 2 yarn into a set of clothes in WEAVE_TICKS.
pub const WEAVE_TICKS: u32 = 480;
/// A set of clothes lasts CLOTHES_DAYS; newcomers arrive in clothes as good.
pub const CLOTHES_DAYS: i32 = 2 * YEAR_DAYS as i32;
/// A weaver works while the stores hold fewer coats and clothes, together,
/// than the people who will have nothing warm to wear by spring, and
/// CLOTHES_KEEP more.
pub const CLOTHES_KEEP: u32 = 10;
/// In winter a villager with no coat walks at COLD_PACE, one in a plain coat
/// at COAT_PACE, one in a warm coat as fast as ever (the owner, 2026-12-03);
/// with none they gain COLD_UNDRESSED more cold each cold night. In the
/// CHILL_DAYS before and after winter, not in the first spring, they are
/// slowed CHILL_SHARE as much.
pub const COLD_PACE: f32 = 0.8;
pub const COAT_PACE: f32 = 0.9;
pub const CHILL_DAYS: u32 = 4;
pub const CHILL_SHARE: f32 = 0.5;
pub const COLD_UNDRESSED: u8 = 1;
/// Villagers found a weaver once the stores hold WEAVER_YARN yarn and
/// someone will have nothing warm to wear by spring.
pub const WEAVER_YARN: u32 = 10;

// --- Bonuses (`dokumentation/gameplay.md`, Bonuses) -----------------------------
/// What makes a villager faster or slower (the owner, 2026-12-03, in place of
/// happiness; `Game::work_bonuses`, `Npc::walk_bonuses`). At work: ALE_PACE
/// with ale at an alehouse in the past ALE_DAYS days, VARIETY_PACE with
/// VARIETY_KINDS kinds of food in the pantry, ROOF_PACE by the house's tier
/// and HUNGRY_PACE after a day without a meal. Walking: FIRE_PACE the day
/// after an evening by a fire pit, HUNGRY_WALK after a day without a meal,
/// and in the cold COLD_PACE and COAT_PACE.
pub const ALE_DAYS: u32 = 3;
pub const ALE_PACE: f32 = 1.05;
pub const VARIETY_KINDS: usize = 3;
pub const VARIETY_PACE: f32 = 1.05;
pub const ROOF_PACE: [f32; 3] = [1.0, 1.0, 1.05];
pub const HUNGRY_PACE: f32 = 0.9;
pub const HUNGRY_WALK: f32 = 0.95;
pub const FIRE_PACE: f32 = 1.05;
/// A house's drinkers go to an alehouse within TAVERN_WALK_SECS' walk of its
/// door (along the way there, roads quicker: `Game::walk_secs`). One as near
/// a garrison's is where its soldiers go. One with ale hits TAVERN_FIGHT
/// harder - a hit of n points one more with a chance of n x TAVERN_FIGHT, a
/// tenth more on average (the owner, 2026-11-25).
pub const TAVERN_WALK_SECS: f32 = 20.0;
pub const TAVERN_FIGHT: f32 = 0.1;
/// A soldier with ale in the past ALE_DAYS days hits that much harder, and a
/// bowman's arrows fly ALE_ARROW px a tick (20 px/s) faster (the owner,
/// 2026-12-03). It is brought to the camps' kitchen tents (CAMP_ALE) and the
/// posts with a crew of their own (POST_ALE); those at home in a garrison go
/// to their alehouse of an evening, SOLDIER_MUG ticks there.
pub const ALE_ARROW: f32 = 1.0;
pub const CAMP_ALE: u32 = 30;
pub const POST_ALE: u32 = 10;
pub const SOLDIER_MUG: u16 = 600;
/// A house's next roof (the owner, 2026-12-03: a flat price): ROOF_STONE
/// stone for shingles, ROOF_TILES bricks for tiles, twice as much at a town
/// house, carried to it, and ROOF_WORK ticks of a roofer's work. The
/// villagers see to it while the stores hold ROOF_STONE_KEPT stone and
/// TILES_KEEP bricks over what the sites want. (15 of each since 2026-12-04,
/// the owner's; 10 before.)
pub const ROOF_STONE: u32 = 15;
pub const ROOF_STONE_KEPT: u32 = 100;
pub const ROOF_WORK: u32 = 1200;

// --- Clay and roof tiles (`dokumentation/happiness-plan.md`, phase 5) -------
/// A clay pit stands by water: river, lake or sea water within CLAY_WATER
/// px of it (the owner, 2026-11-30; 8 px till 2026-11-26, then anywhere
/// till 2026-11-30: the villagers had dug one among the farms) - and its
/// diggers bring up a unit of clay every CLAY_TICKS, CLAY_BATCH at a time
/// (since 2026-11-26, the owner's; one at a time before, at the same pace),
/// while the stores hold under CLAY_KEEP. The villagers found one at the
/// shore nearest the town hall inside any planner's build area
/// (`Game::found_clay_pit`; within 1,280 px of the hall till 2026-11-30, and
/// by the town when no shore was that near) - the first as soon as the
/// first days are over, to stand by the sixth day of spring (the owner,
/// 2026-11-26) - and the kilns when bricks are wanted: from the end of the
/// first spring, or once there is an iron mine, a house of tier 2, a kiln
/// or a potter - and then BRICK_KILNS kilns (one before summer), ahead of
/// the town's other sites (`Game::settle`).
pub const CLAY_WATER: f32 = 40.0;
/// While a clay pit is being placed, its overlay's dots stand this many
/// of the frame's pixels apart each way (the farm's dither: every other).
pub const CLAY_DOTS: usize = 3;
/// The villagers' shore search keeps one spot to each CLAY_SHORE_CELL px
/// square and tries the CLAY_SHORE_TRIES nearest the hall.
pub const CLAY_SHORE_CELL: i32 = 16;
pub const CLAY_SHORE_TRIES: usize = 120;
/// How far inland of the shore the villagers set a clay pit's middle, each
/// tried in turn (`Game::found_clay_pit`).
pub const CLAY_INLAND: [f32; 2] = [30.0, 36.0];
pub const CLAY_TICKS: u32 = 240;
pub const CLAY_BATCH: u8 = 5;
pub const CLAY_KEEP: u32 = 40;
pub const BRICK_KILNS: usize = 2;
/// Arms by summer (the owner, 2026-11-26): the villagers mark the first
/// arrowsmith from ARROWSMITH_DAY (summer's 4th), the first woodwright
/// from WOODWRIGHT_DAY (summer's 6th; the weaponsmith too till 2026-11-27)
/// - each the day before the one named, so it stands marked out by then -
/// and from the first day of summer what the weaponsmith needs: a stone
/// quarry (the coal and iron mines' lock), a coal mine (a charcoal burner
/// from CHARCOAL_DAY if none could be marked), then as each opens - the one
/// before it built (`Kind::built_first`, the owner, 2026-11-29) - an iron
/// mine, a smelter and the weaponsmith. The player's own counted.
pub const ARROWSMITH_DAY: u32 = SEASON_DAYS + 3;
pub const WOODWRIGHT_DAY: u32 = SEASON_DAYS + 5;
pub const CHARCOAL_DAY: u32 = SEASON_DAYS + 2;
// No building waits for a day (the owner, 2026-12-01: "Iron mine should
// not be locked to a timestamp, no building should be locked to a
// timestamp"). From 2026-11-27 an iron mine waited for the first day of
// the first wave's autumn and a weaponsmith for that wave's day, the
// ballista and mail for the third wave's till earlier that day ("i dont
// like artificial locks").

/// A brick kiln (the tile kiln, and its roof tiles bricks, until 2026-11-25:
/// the owner) fires 2 clay into 2 bricks, with a unit of coal (of wood till
/// 2026-12-02, the owner: "use coal instead of weed to burn"), every
/// TILE_TICKS, while the stores hold fewer than the houses roofing in tiles
/// and the sites built of bricks still want, and TILES_KEEP more. A tiled
/// roof takes ROOF_TILES; a smithy, smelter or weaponsmith SMITH_BRICKS to
/// build (`Kind::brick_cost`), and none can be placed before a brick kiln.
/// TILES_KEEP is enough for all three (10 until 2026-11-26, the owner's:
/// bricks ready for the smelter as soon as it is wanted). And it fires till
/// the town holds BRICKS_LEAST at least (the owner, 2026-12-01: "We want
/// more bricks produced by default, like atleast 80"; MIN_STOCK's 40 till
/// then).
/// (720 since 2026-12-02, the owner: "brick kiln, half the production speed"; 360 before.)
pub const TILE_TICKS: u32 = 720;
pub const TILES_KEEP: u32 = 30;
pub const BRICKS_LEAST: u32 = 80;
pub const ROOF_TILES: u32 = 15;
pub const SMITH_BRICKS: u32 = 10;
/// The smelter's and the weaponsmith's bricks (the owner, 2026-11-26:
/// "increase the brick usage of the weaponsmith and smelter"), before
/// COST_RAISE.
pub const ARMS_BRICKS: u32 = 20;
/// The least the stores are kept stocked with of what a workshop makes as
/// it is wanted - pottery, roof tiles, clothes and coats (`Game::stock_aim`):
/// its makers work on, whatever is wanted now, until the stores hold
/// MIN_STOCK.0, or MIN_STOCK.1 a head of the people if that is more - 40 to
/// begin with, 240 at 800 people (the owner, 2026-11-25: 12 pots in the
/// stores and nobody at the potter's). Tools take iron the arms want too:
/// MIN_TOOLS, 40 at 800 people.
pub const MIN_STOCK: (u32, f32) = (40, 0.3);
pub const MIN_TOOLS: (u32, f32) = (10, 0.05);
/// A weaver makes a coat from 2 yarn and a unit of leather in COAT_TICKS -
/// coats before clothes, while there is leather the leatherworker's armour
/// does not want (the owner, 2026-11-30). A coat lasts COAT_DAYS, and keeps
/// COAT_WARMTH of each cold night's cold off.
pub const COAT_TICKS: u32 = 600;
pub const COAT_DAYS: i32 = 3 * YEAR_DAYS as i32;
pub const COAT_WARMTH: u8 = 1;
/// A sheep farm starts with FLOCK_START ewes. Each spring day, while it has
/// a shepherd, a lamb for every three head, up to FLOCK_SIZE; every sheep is
/// shorn of WOOL_PER_HEAD WOOL_SHEARS times in WOOL_ROUND days, all year, each on its own days of
/// the round (since 2026-11-25, the owner: "the game lasts like 3 years";
/// before, once a year from the first day of summer), as the shed has room
/// for the wool; on the first day of
/// autumn it is thinned to FLOCK_KEEP, each culled giving MEAT_PER_SHEEP meat
/// and a hide.
pub const FLOCK_START: u8 = 4;
pub const FLOCK_SIZE: u8 = 16;
/// (Wool and meat twice since 2026-11-27, the owner: "2x the sheep farm"; the
/// wool half of that again since 2026-12-04.)
pub const WOOL_PER_HEAD: u8 = 1;
/// Twice in 9 days - every 4.5 days, 4 and 5 apart in turn (since 2026-12-02,
/// the owner: "2 wool every 4.5 days"; every 6 days till then, 7 before
/// 2026-11-27).
pub const WOOL_ROUND: u32 = 9;
pub const WOOL_SHEARS: u32 = 2;
pub const FLOCK_KEEP: u8 = 12;
pub const MEAT_PER_SHEEP: u8 = 6;
/// A shepherd's round of the pen takes SHEEP_ROUND ticks.
pub const SHEEP_ROUND: u32 = 600;
/// Villagers found a sheep farm from SHEEP_PEOPLE people, one more for every
/// SHEEP_PEOPLE more, while the stores hold under WOOL_WANTED wool.
pub const SHEEP_PEOPLE: usize = 60;
pub const WOOL_WANTED: u32 = 30;
/// A pig farm starts with PIGS_START; each day they are fed, a piglet for every
/// three head up to PIG_HERD; at PIG_HERD, PIGS_CULLED are slaughtered, each
/// giving MEAT_PER_PIG meat and a hide. Villagers found one from PIG_PEOPLE
/// people, one more for every PIG_PEOPLE more, while meat is short and there is
/// feed - any food but meat (`npc::PIG_FEED`).
pub const PIGS_START: u8 = 2;
pub const PIG_HERD: u8 = 12;
pub const PIGS_CULLED: u8 = 2;
/// (Five times since 2026-11-27, the owner: "5x the pig farm" - a full pen
/// ate more than it gave, 4 a pig.) A pig or sheep farm's yard holds
/// HERD_YARD meat (the mines' 15 before: a cull's meat would not fit). (16 a
/// pig since 2026-12-04, 20 before: one keeper does the work of two.)
pub const MEAT_PER_PIG: u8 = 16;
pub const HERD_YARD: u8 = 60;
pub const PIG_PEOPLE: usize = 80;
pub const BAKE_TICKS: u32 = 336;
/// The mushroom farm (the owner, 2026-12-02): mushrooms grown on wood in a
/// dark log shed, all year, winter too - MUSHROOM_WOOD wood into
/// MUSHROOM_FOOD forage a batch, MUSHROOM_BATCHES batches a day for its
/// MUSHROOM_GROWERS growers (each at the work WORK_SHARE of the day): 24
/// forage from 6 wood a day, about 6 meals a worker-day, a forager's or a
/// dock's. It grows while the town is short of food, as a forager gathers.
/// Villagers found one by the food trades while the food will not last to
/// the harvest, from MUSHROOM_PEOPLE people, one more for every
/// MUSHROOM_PEOPLE_MORE more (60 till 2026-12-02, the owner's), while
/// MUSHROOM_SPARE wood is to spare.
pub const MUSHROOM_WOOD: u8 = 2;
pub const MUSHROOM_FOOD: u8 = 8;
pub const MUSHROOM_BATCHES: u32 = 3;
pub const MUSHROOM_GROWERS: u8 = 4;
pub const MUSHROOM_TICKS: u32 = (MUSHROOM_GROWERS as f32 * WORK_SHARE * DAY_TICKS as f32) as u32 / MUSHROOM_BATCHES;
pub const MUSHROOM_PEOPLE: usize = 60;
pub const MUSHROOM_PEOPLE_MORE: usize = 90;
pub const MUSHROOM_SPARE: u32 = 30;
/// A mushroom grower's round of the farm's spots (`building::MUSHROOM_SPOTS`):
/// once every MUSHROOM_ROUND ticks, a batch being most of a day's work -
/// for the eye only, the work counts all the same.
pub const MUSHROOM_ROUND: u32 = 600;
pub const BAKE_COAL: u32 = 1;
pub const MILL_MIN_GRAIN: u32 = 60;
pub const PEOPLE_PER_MILL: usize = 200;
/// A fisher lands FISH_CATCH food every FISH_TICKS (in winter, through the
/// ice, WINTER_FISH_SLOWER times as long), and fishes whenever the stores have room. Villagers found
/// a dock for every PEOPLE_PER_DOCK of them, on a bank within DOCK_SEARCH
/// pixels of the hall.
/// (214 since 2026-12-02, the owner: "fishery increase its catch by 40%"; 300 before.)
pub const FISH_TICKS: u32 = 214;
pub const FISH_CATCH: u8 = 1;
/// In winter the water is frozen: the fishers fish through a hole in the
/// ice off the pier's end, no boat out, a catch every WINTER_FISH_SLOWER
/// times FISH_TICKS (since 2026-11-28, the owner; nothing in winter before).
pub const WINTER_FISH_SLOWER: u32 = 4;
/// The water holds fish: up to FISH_MAX in a GAME_REGION square of open
/// water (less as there is less water), growing back by FISH_REGROWTH of
/// that a day, but not in winter. A dock fishes the water within DOCK_REACH
/// of its pier's tip, its boats going out to wherever there is most, so
/// docks close together share and empty the same water. Except while the
/// salmon run (from SALMON_RUN.0 to SALMON_RUN.1 of the year: late summer
/// into early autumn): then there is plenty for all, every catch is
/// SALMON_CATCH, and the water is not emptied.
/// Villagers keep their docks DOCK_SPACING apart.
/// (60 until 2026-11-25: the owner found docks a little weak; a quarter
/// more, which also makes the water grow back a quarter faster.)
pub const FISH_MAX: f32 = 75.0;
pub const FISH_REGROWTH: f32 = 0.15;
pub const DOCK_REACH: f32 = 200.0;
/// A fishing boat rows out from the pier and back at BOAT_PACE pixels a tick.
pub const BOAT_PACE: f32 = 1.0;
pub const DOCK_SPACING: f32 = 150.0;
/// A fishing dock is founded only on water of at least this many pixels in one body.
pub const DOCK_WATER: usize = 2000;
pub const SALMON_RUN: (f32, f32) = (0.45, 0.62);
pub const SALMON_CATCH: u8 = 3;
pub const PEOPLE_PER_DOCK: usize = 20;
pub const DOCK_SEARCH: f32 = 700.0;

/// How far out water is looked for, at most.
pub const WATER_SEARCH: f32 = 400.0;
/// Fields near water give up to WATER_BONUS percent more, falling to nothing
/// at WATER_REACH pixels; with no water within WATER_SEARCH they give WATER_DRY
/// percent less.
pub const WATER_BONUS: f32 = 25.0;
pub const WATER_REACH: f32 = 200.0;
pub const WATER_DRY: i32 = 10;
/// A mine upgraded (on its card) takes twice the miners, and gets two more
/// sheds behind it where there is room (the owner, 2026-11-21) - for
/// MINE_UPGRADE, brought and built in (100 gold till 2026-11-26, the owner:
/// "materials, built like a site"). An upgrade ordered, the haulers bring
/// its materials to the building, and once all are there up to
/// UPGRADE_BUILDERS builders work it in, UPGRADE_WORK ticks of work in all;
/// the building goes on working meanwhile. Every upgrade takes at least
/// UPGRADE_BRICKS bricks (the owner, 2026-11-27: "all upgrades require at
/// least 40 bricks").
/// (Twice since 2026-11-27, the owner's: 30 wood and 40 stone before.)
pub const MINE_UPGRADE: [(crate::sim::npc::Cargo, u32); 3] = [(crate::sim::npc::Cargo::Wood, 60), (crate::sim::npc::Cargo::Stone, 80), (crate::sim::npc::Cargo::RoofTiles, UPGRADE_BRICKS)];
pub const UPGRADE_BRICKS: u32 = 40;
pub const UPGRADE_WORK: u32 = 2400;
pub const UPGRADE_BUILDERS: u8 = 3;

/// Villagers build a wooden bridge over the river once they are this many,
/// and another for every PEOPLE_PER_BRIDGE more, at least BRIDGE_SPACING
/// pixels from any other and within BRIDGE_SEARCH of the hall.
pub const BRIDGE_PEOPLE: usize = 40;
pub const PEOPLE_PER_BRIDGE: usize = 150;
pub const BRIDGE_SPACING: f32 = 300.0;
pub const BRIDGE_SEARCH: f32 = 800.0;
/// How far a bridge reaches onto each bank past the water, along its axis
/// (3 until 2026-11-27, the owner: "2-3 px more into the land").
pub const BRIDGE_ONTO_LAND: u8 = 6;
/// A bridge is dragged from bank to bank (the owner, 2026-12-06,
/// `Game::bridge_across`), over at most BRIDGE_WATER_MOST px of water. It
/// takes BRIDGE_WOOD_A_PX wood and BRIDGE_WORK_A_PX work a pixel of its
/// length (50 wood and 9,600 work, whatever its length, before: a bridge
/// 60 px long takes as much work as it did).
pub const BRIDGE_WATER_MOST: f32 = 160.0;
pub const BRIDGE_WOOD_A_PX: u32 = 1;
pub const BRIDGE_WORK_A_PX: u32 = 160;
/// A wooden bridge is upgraded to stone (the owner, 2026-12-06: "upgradeable
/// for stone for a faster walk speed") for BRIDGE_STONE_A_PX stone and
/// BRIDGE_STONE_WORK_A_PX work a pixel of its length, and UPGRADE_BRICKS
/// bricks as every upgrade, brought to it and worked in as a mine's
/// upgrade is; then it is walked at PAVED_PACE.
pub const BRIDGE_STONE_A_PX: u32 = 1;
pub const BRIDGE_STONE_WORK_A_PX: u32 = 80;

// --- The mason ----------------------------------------------------------------
/// The mason's (the owner, 2026-12-03): MASONS masons who mend what is
/// damaged first, then build, and else are free hands (`sim::mason`). Its
/// yard keeps MASON_STORE for sites and mending - of each good only while the
/// stores hold MASON_SPARE times as much, so that it hoards nothing the
/// town is short of - and MASON_HORSES horses, each with a cart. With tools
/// they build and mend MASON_TOOL_BOOST faster than anyone else. Villagers
/// found one for every MASON_PEOPLE people.
pub const MASONS: u8 = 4;
pub const MASON_STORE: [(crate::sim::npc::Cargo, u32); 4] = [(crate::sim::npc::Cargo::Wood, 50), (crate::sim::npc::Cargo::Stone, 100), (crate::sim::npc::Cargo::RoofTiles, 50), (crate::sim::npc::Cargo::Iron, 20)];
pub const MASON_SPARE: u32 = 2;
pub const MASON_HORSES: u32 = 2;
pub const MASON_TOOL_BOOST: f32 = 0.3;
pub const MASON_PEOPLE: usize = 120;
/// Iron ingots it takes to build one (the owner, 2026-12-03).
pub const MASON_IRON: u32 = 5;
/// What the mason's upgrade takes - twice MASONS places (the owner,
/// 2026-12-16: "so it can hold twice the amount of workers"): twice what
/// one is built of and 20 bricks (his: "2x its own cost + 20 bricks", so
/// fewer than the UPGRADE_BRICKS of the others).
pub const MASON_UPGRADE: [(crate::sim::npc::Cargo, u32); 4] = [(crate::sim::npc::Cargo::Wood, 40), (crate::sim::npc::Cargo::Stone, 50), (crate::sim::npc::Cargo::Iron, 2 * MASON_IRON), (crate::sim::npc::Cargo::RoofTiles, 20)];
/// How many masons mend one building at a time.
pub const MASON_MENDERS: u8 = 2;

// --- Tools --------------------------------------------------------------------
/// A smithy forges two tools from a unit of iron in TOOL_TICKS, for the
/// stores. From there they are carried to the farms, foresters and mines
/// - and since 2026-11-30 the workshops of WORKSHOP_TOOL_BOOST -
/// each keeping TOOLS_PER_JOB for every place of work (`haul::supplies`):
/// with a tool for every place, its work goes TOOL_BOOST faster (less in
/// proportion with fewer). Each worker with a tool wears it out after
/// TOOL_LIFE days of work there (the owner, 2026-11-23). A load of tools is
/// urgent while a workplace has fewer than one a place, and weighs
/// TOOL_HAUL_WEIGHT times its count in a hauler's choice. Villagers found a smithy once there is this
/// much iron in store, where its tools are wanted (SMITHY_GATHER) - and open a
/// coal mine and an iron mine themselves once they are this many.
pub const TOOL_TICKS: u32 = 480;
/// A smelter makes an iron ingot from a unit of ore and one of coal every
/// SMELT_TICKS of work, SMELT_BATCH at a time (five ore and five coal in,
/// five ingots out, since 2026-11-21, the owner's: as the mines' batches).
pub const SMELT_TICKS: u32 = 240;
pub const SMELT_BATCH: u8 = 5;
/// A charcoal kiln is filled with KILN_WOOD wood, felled and carried there by
/// its burner, then burns on its own for KILN_DAYS and leaves KILN_COAL coal,
/// which waits at the kiln for carts to fetch. While it burns or holds coal
/// its burner is free for other work. (Two days since 2026-12-02, the owner:
/// "make charcoal burner produce coal in 2 days, but same output"; four
/// before.)
pub const KILN_WOOD: u32 = 50;
/// (50 since 2026-12-02, the owner: "make wood to coal 1 to 1 ratio"; 25 before.)
pub const KILN_COAL: u32 = 50;
pub const KILN_DAYS: u32 = 2;

// --- Arms ---------------------------------------------------------------------
/// Every military building is the player's to place: the villagers never
/// found one. A weaponsmith makes a shield from two units of wood and one of
/// iron (and swords and iron armour, below); an
/// arrowsmith a bow from two of wood, a
/// sheaf of ARROW_SHEAF arrows from a unit of wood and one of iron. Each
/// makes whatever the garrisons are furthest short of: a kit for every place
/// free in them, a reserve by the people (ARMS_SHARE), and arrows for the bowmen to refill.
/// (No spears since 2026-11-23, the owner's: swordsmen do for the front line.)
/// A shield, a sword, a mail shirt and a bow each take 4 hours of work
/// (1,200 ticks; the owner, 2026-12-02: "all take now 4h instead of 3h" -
/// a shield 480 and a bow 600 till then, a sword and mail 900); mail
/// MAIL_LEATHER of leather besides (none till then). A shield takes none: a
/// unit for a few hours of 2026-12-02, taken off by the owner, as without
/// hides no swordsman could be raised.
pub const SHIELD_TICKS: u32 = 1200;
pub const MAIL_LEATHER: u32 = 2;
/// Of wood alone (the owner, 2026-11-26): a wooden spear from a unit of
/// wood in WOOD_SPEAR_TICKS, a wooden shield from two in WOOD_SHIELD_TICKS -
/// the militia's arms (`war::Arm::Militia`).
pub const WOOD_SPEAR_TICKS: u32 = 300;
pub const WOOD_SHIELD_TICKS: u32 = 360;
pub const BOW_TICKS: u32 = 1200;
pub const ARROW_TICKS: u32 = 480;
/// With no iron, an arrowsmith makes arrows of wood alone, their points
/// hardened in the fire: a sheaf from a unit of wood in WOOD_ARROW_TICKS.
/// Only WOOD_ARROW_BITE of the hits they make do any harm; bowmen shoot the
/// iron-headed ones first.
pub const WOOD_ARROW_TICKS: u32 = 360;
pub const WOOD_ARROW_BITE: f32 = 0.5;
pub const ARROW_SHEAF: u32 = 20;
/// Wooden arrows are given iron heads (the owner, 2026-12-03): an arrowsmith
/// with iron to be had is brought up to WOOD_ARROWS_HELD sheaves of them, and
/// makes its iron-headed ones from those before fresh wood.
pub const WOOD_ARROWS_HELD: u32 = 4;
/// A weaponsmith also makes iron armour from two units of iron, one of
/// coal and MAIL_LEATHER of leather, drawn from the stores; a leatherworker leather armour from two
/// hides. Soldiers put it on at their garrison - bowmen leather first,
/// the front line iron - and fall to LEATHER_WOUNDS or IRON_WOUNDS more blows.
pub const MAIL_TICKS: u32 = 1200;
/// A sword, from two units of iron and one of coal, takes SWORD_TICKS.
/// Swordsmen are the front line: they strike within SWORD_REACH, for
/// SWORD_HIT blows every SWORD_SWING ticks (1 every 36 since 2026-12-01,
/// the owner: "Make swordsmen weaker right now they tear thru the enemy
/// like paper" - 2 every 28 till then, and a drilled swordsman's 3 felled a
/// skeleton at every swing; measured with the `swords` scenario;
/// 1 every 31 since 2026-12-04, as strong in all as before: standing apart,
/// fewer of them reach the dead at once).
pub const SWORD_TICKS: u32 = 1200;
pub const SWORD_REACH: f32 = 5.0;
/// A swordsman or a rider with a blade breaks from the line for the dead
/// within ENGAGE_RANGE of him and fights on his own, back to his place when
/// none is that near; his company halts with the dead half that from it and
/// does not wheel about (the owner, 2026-11-24).
pub const ENGAGE_RANGE: f32 = 40.0;
/// On HOLD blades keep the line instead (the owner, 2026-12-04): each strikes
/// only at the dead within HOLD_REACH of his place in it, and shield to
/// shield they stand HOLD_GUARD more blows - of all but a giant's club.
pub const HOLD_REACH: f32 = 12.0;
pub const HOLD_GUARD: f32 = 1.0;
/// Blades fighting loose keep BLADE_ROOM px from one another and from the
/// rest of the soldiers (2026-12-04: they stood inside each other, a fight
/// one heap). Under the 5 px between the places in a line.
pub const BLADE_ROOM: f32 = 4.0;
pub const SWORD_HIT: u8 = 1;
/// A soldier or one of the dead just struck shows it this many ticks.
pub const HURT_TICKS: u64 = 5;
/// Ticks after the last blow between the dead and the town that the battle
/// lasts, as the music has it (`Game::battle`; the owner, 2026-12-05: five
/// seconds without a blow and its music fades out, over BATTLE_FADE).
pub const BATTLE_LULL: u64 = 5 * TICKS_PER_SEC as u64;
/// The militia (`war::Arm::Militia`, hired at the garrison since 2026-11-30
/// - at the militia hall till then; the owner, 2026-11-26): a weaker front
/// line - MILITIA_HIT blow every MILITIA_SWING, its spear reaching
/// MILITIA_REACH - and a wooden shield takes WOOD_SHIELD_WOUNDS more blows.
/// (Its own swing, half as long again as a sword's, since 2026-12-01, the
/// owner's, so that it stays the weaker with a sword's blow down to one;
/// SWORD_SWING till then.)
pub const MILITIA_HIT: u8 = 1;
pub const MILITIA_REACH: f32 = 6.5;
pub const WOOD_SHIELD_WOUNDS: u8 = 1;
pub const SWORD_SWING: u16 = 31;
pub const MILITIA_SWING: u16 = 48;
pub const LEATHER_TICKS: u32 = 600;
/// A tannery's batch: 3 hides and a unit of wood (the bark) make 3 leather,
/// in TAN_TICKS; it tans every hide there is while there is room for the
/// leather (it stopped at 20 leather in store before 2026-11-20).
pub const TAN_TICKS: u32 = 1200;
pub const LEATHER_WOUNDS: u8 = 1;
pub const IRON_WOUNDS: u8 = 3;
/// The arms kept ready for the garrisons' free places (`Game::arm_wants`): of
/// each weapon one for every tenth villager, ARMS_FLOOR at least, never
/// more than those places (the owner, 2026-11-23; before, 20 a garrison).
pub const ARMS_SHARE: f32 = 0.10;
/// The villagers found no more weaponsmiths than one for every
/// PEOPLE_PER_WEAPONSMITH of them (begun), nor arrowsmiths than one for
/// every PEOPLE_PER_ARROWSMITH (the owner, 2026-11-23: smiths standing
/// ready are no harm, a dozen of them are). The first is founded whatever
/// their number; the player builds as many as he likes.
pub const PEOPLE_PER_WEAPONSMITH: usize = 100;
pub const PEOPLE_PER_ARROWSMITH: usize = 150;
/// Nor leatherworkers than one for every PEOPLE_PER_LEATHERWORKER (the
/// owner, 2026-11-24: four and five stood with nobody at work; 500 since
/// 2026-11-30, the owner's - 150 till then).
pub const PEOPLE_PER_LEATHERWORKER: usize = 500;
/// No armour (mail, leather armour) is made till the stores hold this many
/// weapons - swords and bows together - unless there are soldiers
/// already and more than one workshop making weapons (since 2026-11-18).
pub const ARMOUR_AFTER_WEAPONS: u32 = 10;
/// A garrison houses and recruits up to GARRISON_SIZE soldiers; a bowman
/// carries up to ARROWS_CARRIED arrows.
pub const GARRISON_SIZE: u32 = 60;
pub const ARROWS_CARRIED: u32 = 60;
/// A raider with an empty quiver looks for a store with arrows every
/// QUIVER_LOOK ticks, each on a tick of their own.
pub const QUIVER_LOOK: u64 = 20;
/// The arrowsmiths keep this many quivers' worth in store for every bowman
/// (`Game::arm_wants`). (One: in a long game, with a raid every two days,
/// the town ran out and a third of its bowmen stood with empty quivers;
/// 2026-11-21.)
pub const QUIVERS_IN_STORE: u32 = 3;
/// Each garrison with room enlists a grown villager every RECRUIT_TICKS,
/// while its kit is in store - never more than one in SOLDIER_SHARE of the
/// grown people. A soldier costs no gold (since 2026-11-19: they eat, use up
/// arrows and kit, and keep the haulers busy) and eats from the stores; by day the first DRILL_PLACES of each garrison drill in its yard.
pub const RECRUIT_TICKS: u64 = 1800;
/// A garrison raises the companies the player hires in it, one recruit
/// every LEVY_TICKS, while its kit is in its own store; it keeps
/// GARRISON_KIT of each piece of kit and GARRISON_FOOD of each food for its
/// soldiers. A company is hired HIRE_STEP at a time (the - and + buttons),
/// HIRE_SIZE to begin with.
pub const LEVY_TICKS: u64 = 120;
/// Garrisons enlist every ENLIST_TICKS, as many at once as their companies
/// are short and there is kit for (since 2026-11-24, the owner's: one every
/// LEVY_TICKS before).
pub const ENLIST_TICKS: u64 = 20;
pub const HIRE_STEP: u8 = 5;
pub const HIRE_SIZE: u8 = 10;
/// At the town hall the - and + step 1, Ctrl 5 and Shift 10 (plain, Ctrl,
/// Shift; the owner, 2026-12-07: "make town hall hire +- changes 1. ctr/shift
/// do 5 or 10"); its least company is the first of them.
pub const HALL_HIRE_STEPS: [u8; 3] = [1, 5, 10];
pub const GARRISON_KIT: u32 = 20;
/// A soldier goes for better kit to a store whose door is within KIT_REACH
/// of where they stand (`Game::better_kits`): as far as a workplace's store.
pub const KIT_REACH: f32 = STORE_REACH;
pub const GARRISON_FOOD: u32 = 40;
/// The dead come from the east the first RAIDS_EAST times, then from the
/// south or the north until RAIDS_SIDES, then from any side (on a walled
/// map by its first way in, then its second, then any: `Game::lead_way`).
/// A small way rests (RAID_WAY_RESTS) from RAIDS_SIDES on.
pub const RAIDS_EAST: u32 = 2;
pub const RAIDS_SIDES: u32 = 4;
/// A wave comes by one way till it is RAID_WAYS_FROM[0] strong, by two from
/// there, by three from the next and by four from the last (the owner,
/// 2026-11-29: "select one way, but split first when the wave are 200+ in
/// size"; siege-plan.md, R2) - each way's body rising RAID_WAYS_APART and
/// more from the others on the map's edge.
pub const RAID_WAYS_FROM: [u32; 3] = [200, 600, 2000];
pub const RAID_WAYS_APART: f32 = 600.0;
/// A way's share of its wave: its size times a roll of nought to
/// RAID_SHARE_MOST (the play tester: "the smallest path can take up to 4x
/// one wave, next 0x"); a body of fewer than RAID_BODY_LEAST walks with the
/// largest.
pub const RAID_SHARE_MOST: f32 = 4.0;
pub const RAID_BODY_LEAST: f32 = 12.0;
/// A small way - under RAID_SMALL_WAY of all the ways' sizes together -
/// used by a wave then rests RAID_WAY_RESTS.0 to .1 waves (the owner,
/// 2026-11-29: "on small paths, dont send thing there every time having
/// 2-4 wave holds on small paths is logical").
pub const RAID_SMALL_WAY: f32 = 0.2;
pub const RAID_WAY_RESTS: (u32, u32) = (2, 4);
/// One horn for a wave in several bodies: blown RAID_MUSTER_TICKS after the
/// last of them came to its halt, and no later than RAID_WAVE_TICKS after
/// the first did (a body the player watches walks where one unseen
/// hurries, and comes late: it storms as it arrives).
pub const RAID_WAVE_TICKS: u64 = 3000;
/// From raid RAID_PACKS_FROM on a body's front stands in packs (the owner,
/// 2026-11-29: "if it is the same valley spreading them out when the pathts
/// are close would look realy good, from wave 4"; the play tester: "many
/// many atack paths maybe 20-30px apart"; siege-plan.md, R3): one to every
/// RAID_PACK on foot, RAID_PACKS_MOST at the most, of uneven breadth, a gap
/// of RAID_PACK_GAP to three times that between two of them - both by the
/// wave's dice - and no more than a third of the ground in gaps.
pub const RAID_PACKS_FROM: u32 = 4;
pub const RAID_PACK: u32 = 40;
pub const RAID_PACKS_MOST: u32 = 6;
pub const RAID_PACK_GAP: f32 = 24.0;
/// Ragged, not drilled (siege-plan.md, F: what makes them beasts): each of a
/// raid stands up to RAID_RAGGED px off its place in the front, across and
/// along, its own way; and sways up to RAID_SWAY px across it and back
/// every RAID_SWAY_TICKS, each in its own time. A mob in ranks, not a
/// parade.
pub const RAID_RAGGED: f32 = 3.0;
pub const RAID_SWAY: f32 = 2.0;
pub const RAID_SWAY_TICKS: u64 = 300;
/// A company on guard keeps the ground within GUARD_REACH of its post; one
/// at home that within GUARD_REACH of its garrison - as soldiers walk
/// (since 2026-11-29: as the crow flies before, and a company at a ford
/// went round by a bridge far off after the dead over the river).
pub const GUARD_REACH: f32 = 500.0;
/// The dead a guard looks at, as they come: those within GUARD_REACH and
/// GUARD_LOOK more of the ground it keeps, as the crow flies - each
/// followed along its way ahead (`Game::lie_in_wait`) for up to GUARD_TRACE
/// cells, the GUARD_TRACED nearest at most (by cell: a raid's head).
pub const GUARD_LOOK: f32 = 400.0;
pub const GUARD_TRACE: usize = 300;
pub const GUARD_TRACED: usize = 48;
/// A guard's waiting place is looked at afresh every GUARD_RETHINK ticks,
/// and kept unless the new one is GUARD_SHIFT px from it or more; one
/// within GUARD_SLACK of its post (or garrison's door) is the post itself:
/// it does not move for that.
pub const GUARD_RETHINK: u64 = 20;
pub const GUARD_SHIFT: f32 = 48.0;
pub const GUARD_SLACK: f32 = 32.0;
/// The ground a guard keeps is worked out again every GUARD_GROUND_TICKS
/// (and when its post moves): a bridge built, a wall raised.
pub const GUARD_GROUND_TICKS: u64 = 1_200;
/// A camp's kitchen tent keeps CAMP_FOOD of each food and CAMP_ARROWS
/// sheaves of arrows for its company's soldiers.
pub const CAMP_FOOD: u32 = 60;
pub const CAMP_ARROWS: u32 = 30;
/// And CAMP_HAY of hay for the horses of riders stationed by it.
pub const CAMP_HAY: u32 = 30;
/// A company's camp (`sim::camp`): a tent for every TENT_SLEEPS soldiers
/// (four before 2026-11-21), six round each camp fire, WAR_RING_R from it
/// and facing it (far enough that no tent's door lies on the fire), the
/// fires in a honeycomb CAMP_FIRES_APART apart, and the tents left over in
/// the hollows amid three rings (the owner, 2026-11-21; before, CAMP_RING_R
/// from the fires, and the fires in a row 34 apart); a kitchen tent (its store) and a wood
/// pile keeping CAMP_WOOD wood (one hauler's load), of which each fire burns
/// one a night.
/// Pitched within CAMP_REACH of the company's post, behind its line, where
/// the fewest trees stand. A soldier pitches a tent (or fells a tree on its
/// ground) in PITCH_TICKS, and strikes one in UNPITCH_TICKS. Soldiers turn in
/// SOLDIER_LATE of a day after the villagers and are up SOLDIER_EARLY
/// before them. The watch: in a camp of more than WATCH_RING_FROM, one for
/// each WATCH_EVERY soldiers (at least WATCH_LEAST) in a ring round it,
/// facing out; in a smaller one, WATCH_SMALL by the fire.
pub const TENT_SLEEPS: usize = 2;
/// A fishery's deck reaches DECK_REACH pixels each way along the water's
/// edge from where its pier meets the water.
pub const DECK_REACH: u32 = 25;
/// No plank of a fishery's deck lies within DECK_FAR_CLEAR of the far bank:
/// where the river narrows it reached across, a way over (the owner,
/// 2026-11-24). More than a navigation cell.
pub const DECK_FAR_CLEAR: i32 = 5;
/// The homeless's tent cities (`sim::tents`): TENT_PEOPLE to a tent, laid
/// out as a company's camp round its fire; a city goes on open ground with
/// nothing of the town within TENT_CITY_CLEAR, from TENT_CITY_FROM out to
/// TENT_CITY_REACH from the town hall.
pub const TENT_PEOPLE: u8 = 2;
pub const TENT_CITY_CLEAR: f32 = 40.0;
pub const TENT_CITY_FROM: f32 = 120.0;
pub const TENT_CITY_REACH: f32 = 700.0;
/// A tent city goes on the open ground nearest the town hall counting the
/// way walked, not only as the crow flies (the owner, 2026-11-26: a way
/// round water or a wall more than a quarter longer counts); one more than
/// TENT_CLEARING_WALK px from the hall so counted is not near enough, and
/// the city goes into the forest - by the way walked too - its sleepers
/// felling the trees on their tent's ground, TENT_CHOP_TICKS a tree, before
/// they pitch it. The ground stays cleared for the tents after them.
pub const TENT_CLEARING_WALK: f32 = 700.0;
pub const TENT_CHOP_TICKS: u32 = 120;
pub const CAMP_RING: usize = 6;
pub const CAMP_RING_R: f32 = 14.0;
pub const CAMP_FIRES_APART: f32 = 54.0;
pub const WAR_RING_R: f32 = 19.0;
pub const CAMP_WOOD: u32 = CARRY_MAX as u32;
pub const CAMP_REACH: f32 = 90.0;
pub const PITCH_TICKS: u32 = 40;
pub const UNPITCH_TICKS: u32 = 20;
pub const SOLDIER_LATE: f32 = 0.06;
pub const SOLDIER_EARLY: f32 = 0.03;
pub const WATCH_RING_FROM: usize = 16;
pub const WATCH_EVERY: usize = 8;
pub const WATCH_LEAST: usize = 4;
pub const WATCH_SMALL: usize = 2;
/// A camp that stays grows, only for the look: a fence round it on its
/// CAMP_FENCE_DAY (counted from 0, the day pitched), a little watchtower at
/// each watch post on its CAMP_TOWER_DAY, and CAMP_CLUTTER_A_DAY crates and
/// barrels a day, up to CAMP_CLUTTER_MOST. Left behind, they rot away over
/// CAMP_ROT_DAYS.
pub const CAMP_FENCE_DAY: u32 = 2;
/// A company of fewer than CAMP_SMALL soldiers grows nothing round its camp:
/// tents round a fire, its kitchen tent and wood pile, no fence, watchtowers
/// or clutter (the owner, 2026-12-06: "if <20 soldiers then never build a
/// perimitor just do tents and fire").
pub const CAMP_SMALL: usize = 20;
pub const CAMP_TOWER_DAY: u32 = 4;
pub const CAMP_CLUTTER_A_DAY: u32 = 2;
pub const CAMP_CLUTTER_MOST: u32 = 12;
pub const CAMP_ROT_DAYS: u32 = 6;
/// (Till 2026-11-24 a camp left behind was taken down this long after it
/// had rotted, what no store had room for lost. It is taken down as it
/// rots now, what it holds set down in the stores: nothing is lost. Kept
/// for the tests that wait it out.)
pub const CAMP_LEFT_DAYS: u32 = 2;
pub const SOLDIER_SHARE: usize = 3;
pub const DRILL_PLACES: usize = 16;
/// The training ground (the owner, 2026-11-27: "make it take 16 days of
/// training for them to reach max efficiency ... 50% more defense and
/// damage, make it gradual"): by day the soldiers of a garrison or militia
/// hall within TRAIN_WALK_SECS' walk of one walk there and drill, up to
/// TRAIN_PLACES on it at once, the least trained first. Every day's drill
/// there - wake to evening - is a day of training; after TRAIN_DAYS of them
/// a soldier hits TRAIN_MOST harder and takes TRAIN_MOST more blows to fell,
/// and in between in step (a tenth of the way, a twentieth more). Training
/// is kept as long as they are soldiers. Built for TRAIN_WOOD and
/// TRAIN_STONE (the owner's own figures: no COST_RAISE).
pub const TRAIN_DAYS: f32 = 16.0;
pub const TRAIN_MOST: f32 = 0.5;
pub const TRAIN_WALK_SECS: f32 = 20.0;
pub const TRAIN_PLACES: usize = 64;
pub const TRAIN_WOOD: u32 = 40;
pub const TRAIN_STONE: u32 = 20;
/// How often each garrison's training ground is looked for (`Game::find_grounds`).
pub const TRAIN_LOOK_TICKS: u64 = 100;
/// Fighting trains as drill does (the owner, 2026-12-06: "if any troop
/// engages an enemy they get skill points automatically like the training
/// yard, even staying close to combat gives training points ... a slow
/// progress"; his answers: slow, and the same TRAIN_DAYS as the ground): a
/// tick in a fight - having struck or shot at the dead within FIGHT_WITHIN
/// ticks - is a tick of drill; one within NEAR_FIGHT px of the dead
/// NEAR_TRAIN of one; each of the dead a soldier fells, by blade or arrow,
/// KILL_TRAIN_TICKS of drill (an hour's). Looked at every FIGHT_LOOK ticks,
/// for that many.
pub const FIGHT_WITHIN: u16 = 60;
pub const NEAR_FIGHT: f32 = 90.0;
pub const NEAR_TRAIN: f32 = 0.5;
pub const KILL_TRAIN_TICKS: u32 = DAY_TICKS / 24;
pub const FIGHT_LOOK: u64 = 20;
pub const SOLDIER_SPEED: f32 = NPC_SPEED;
/// While any of the dead are within THREAT_RADIUS of the town hall, nobody
/// drills. A company stands with its front line
/// in ranks of COMPANY_RANK, the bowmen in rows of eight behind; it musters
/// for at most MUSTER_TICKS before it sets out, and marches at COMPANY_PACE
/// of a soldier's pace, by its own flow field (COMPANY_FIELD_CELLS cells
/// either way).
pub const THREAT_RADIUS: f32 = 900.0;
pub const COMPANY_RANK: usize = 10;
pub const MUSTER_TICKS: u64 = 600;
/// (0.9 since 2026-12-02, the owner's; 0.8 before.)
pub const COMPANY_PACE: f32 = 0.9;
/// A company keeps together (the owner, 2026-11-26): while any of its
/// soldiers is more than STRAGGLE px from their place, it marches at
/// STRAGGLE_PACE of its pace, and they go CATCH_UP times their own speed
/// until they are back in it.
pub const STRAGGLE: f32 = 16.0;
/// (0.95 since 2026-12-02, the owner's; 0.9 before.)
pub const STRAGGLE_PACE: f32 = 0.95;
pub const CATCH_UP: f32 = 1.2;
/// Raiders (the owner, 2026-12-16): heavy cavalry, hired at the garrison
/// (`war::Arm::Raider`), each with a sword, a shield, a bow, a sheaf of
/// arrows and a horse from a horse farm, led to the garrison. A horse eats
/// RIDER_HAY of hay a day: fed, it goes RIDE_PACE times a soldier's pace
/// and gallops at CHARGE_PACE; unfed, at a soldier's pace. Their main blow
/// is the charge: a company within CHARGE_FROM of the dead rides straight
/// through them (CHARGE_DEPTH deep at most) to open ground CHARGE_THROUGH
/// beyond, every one of the dead
/// within CHARGE_REACH of a rider's way struck once a pass for CHARGE_HIT
/// (CHARGE_MOST of them at most),
/// then wheels about for CHARGE_REST ticks and charges back. They shoot a
/// few weak arrows while closing in: one sheaf (RAIDER_ARROWS), to
/// RAIDER_RANGE, every RAIDER_SHOT ticks, every one biting as a wooden one
/// does. Horse armour (HORSE_ARMOUR_IRON iron, _COAL coal, _LEATHER leather,
/// HORSE_ARMOUR_TICKS at a weaponsmith: three times mail) adds
/// BARDING_WOUNDS. (The war stable's riders - raiders, cavalry and horse
/// archers - were dropped with it on 2026-11-26, the owner's.)
pub const RIDE_PACE: f32 = 2.0;
pub const CHARGE_PACE: f32 = 3.0;
pub const RIDER_HAY: u32 = 1;
pub const CHARGE_FROM: f32 = 60.0;
pub const CHARGE_THROUGH: f32 = 40.0;
/// How deep into the dead a charge looks for the last of them before it.
pub const CHARGE_DEPTH: f32 = 100.0;
pub const CHARGE_REACH: f32 = 4.0;
pub const CHARGE_HIT: u8 = 3;
/// A rider strikes no more than CHARGE_MOST of the dead a pass: then the
/// press of them has taken the charge's weight.
pub const CHARGE_MOST: usize = 2;
pub const CHARGE_REST: u64 = 40;
/// A rider at the gallop turns aside GALLOP_GUARD of the blows of the dead
/// (not a giant's club).
pub const GALLOP_GUARD: f32 = 0.5;
/// A charge that has not come out the far side after CHARGE_TICKS ends there.
pub const CHARGE_TICKS: u64 = 120;
pub const RAIDER_ARROWS: u32 = ARROW_SHEAF;
pub const RAIDER_RANGE: f32 = BOW_RANGE * 0.6;
pub const RAIDER_SHOT: u16 = SHOOT_TICKS * 2;
pub const HORSE_ARMOUR_IRON: u32 = 6;
pub const HORSE_ARMOUR_COAL: u32 = 3;
pub const HORSE_ARMOUR_LEATHER: u32 = 3 * MAIL_LEATHER;
pub const HORSE_ARMOUR_TICKS: u32 = 3 * MAIL_TICKS;
pub const BARDING_WOUNDS: u8 = 2;
/// Riders in a company stand RIDER_ROOM times as far apart as men afoot.
pub const RIDER_ROOM: f32 = 1.6;
/// A move back (the owner, 2026-12-16: "When I move, I want it to move";
/// `war::Back`): one behind a company - more than BACK_ANGLE's cosine off
/// the way it faces - keeps its ranks as they are, never wheeling about
/// through itself; within STEP_BACK px it steps back facing the dead at
/// STEP_BACK_PACE of its pace. A FALL BACK runs at FALL_BACK_PACE of it,
/// its soldiers hurrying, and a blow at one of them misses FALL_BACK_DODGE
/// of the time.
pub const BACK_ANGLE: f32 = -0.5;
pub const STEP_BACK: f32 = 200.0;
pub const STEP_BACK_PACE: f32 = 0.8;
pub const FALL_BACK_PACE: f32 = 1.2;
pub const FALL_BACK_DODGE: f32 = 0.5;
/// A company in a fight faces the middle of the dead near it - those within
/// a bow's reach of the nearest - and turns only when they are more than
/// FACE_TURN's cosine off the way it faces (2026-12-16: it wheeled after
/// the nearest one, a flanker swinging the whole line). A bowman with one
/// of the dead in reach stands where he is and shoots while he is within
/// BOW_LOOSE px of his place.
pub const FACE_TURN: f32 = 0.82;
pub const BOW_LOOSE: f32 = 48.0;
/// Where the town reaches is worked out on squares of TOWN_SQUARE px
/// (`Game::keep_town_reach`).
pub const TOWN_SQUARE: usize = 64;
pub const COMPANY_FIELD_CELLS: usize = 200;
/// A company's field reaches as far as it has to go, up to COMPANY_FIELD_MAX
/// cells either way (beyond, it goes straight on till it is in reach).
pub const COMPANY_FIELD_MAX: usize = 600;
/// Sent into the dark (the owner, 2026-12-05): a stop on ground nobody can
/// stand on, once seen, moves to the nearest that will do within SCOUT_SNAP
/// px; and a company on the march fights back for FIGHT_BACK_TICKS after
/// one of its own is struck.
pub const SCOUT_SNAP: f32 = 400.0;
pub const FIGHT_BACK_TICKS: u64 = 100;
/// A soldier whose straight way is blocked looks for a way round
/// (`Nav::search`: a rough way over blocks of cells, then the cells' way in
/// a corridor round it) over at most SOLDIER_SEARCH_CELLS cells - ten times
/// the 20,000 of before 2026-11-25 (the owner's: "a magnitude"), for less
/// than those cost: a way round long walls 400 cells off 0.8 ms on the
/// agents' VM (2 ms before at a tenth of the reach), no way at all found
/// out at once from the rough grid. Following one, a new way is looked for
/// (every 20th tick) once their place has moved SOLDIER_REPLAN px from
/// where it leads.
pub const SOLDIER_SEARCH_CELLS: usize = 200_000;
/// One of the dead in the town plans its way to the building it aims at
/// over at most this many cells (`dead::by_a_way_round`; 8,000 before
/// 2026-11-25).
pub const DEAD_SEARCH_CELLS: usize = 80_000;
pub const SOLDIER_REPLAN: f32 = 16.0;
/// After a search that found a soldier no way, none is made for them for
/// SOLDIER_LOST ticks.
pub const SOLDIER_LOST: u64 = 200;
/// The front line closes with the dead to FRONT_HOLD of them (a swordsman's
/// strokes are under *Arms*). A bowman looses an arrow at the dead within BOW_RANGE every
/// SHOOT_TICKS; it flies at ARROW_SPEED, lands up to ARROW_SPREAD off where
/// it was aimed, and strikes if one of the dead is within ARROW_HIT of where
/// it lands. With an empty quiver a bowman out with the company goes for
/// more (`ARROW_RUN`).
pub const FRONT_HOLD: f32 = 10.0;
pub const BOW_RANGE: f32 = 90.0;
/// A bowman out with an empty quiver - up on a wall or on the ground, with
/// a camp or without - runs for more to the nearest store holding arrows
/// whose door is within ARROW_RUN, none of the dead within ARROW_RUN_CLEAR
/// of the way there; with none of the dead within GUARD_REACH, to the
/// nearest anywhere (`Game::quiver_store`; the owner, 2026-12-02: "1.5 bow
/// ranges, closest win ... and enemy is not in the way"). One of the dead
/// coming into the way, they turn back.
pub const ARROW_RUN: f32 = BOW_RANGE * 1.5;
pub const ARROW_RUN_CLEAR: f32 = 24.0;
/// Supply carts (the owner, 2026-12-16; `sim::supply`): every SUPPLY_CHECK
/// ticks a horse cart of arrows is sent to each company of bowmen out in
/// the field with its quivers half empty and no store with arrows within
/// ARROW_RUN. It stands SUPPLY_BEHIND behind the middle of the company's
/// front line, goes only with none of the dead within SUPPLY_CLEAR of that
/// spot (two bow ranges), turns back once one comes within BOW_RANGE of it,
/// and after SUPPLY_WAIT ticks out.
pub const SUPPLY_CHECK: u64 = 50;
pub const SUPPLY_BEHIND: f32 = 40.0;
pub const SUPPLY_CLEAR: f32 = BOW_RANGE * 2.0;
pub const SUPPLY_WAIT: u32 = DAY_TICKS;
/// A company whose supply cart turned back before it got there - the
/// dead by the road - is sent none for this long after (else a hauler
/// loads and unloads all day).
pub const SUPPLY_REST: u64 = DAY_TICKS as u64 / 4;
/// A company of bowmen alone keeping its ground (`Game::bow_aim`, the
/// owner, 2026-11-30) stands where the way of the dead comes within
/// BOW_STAND of it - a little inside its bows' reach - and goes no nearer
/// than that to have them in reach; never within COMPANY_ROOM of another
/// company out.
pub const BOW_STAND: f32 = BOW_RANGE * 0.85;
pub const COMPANY_ROOM: f32 = 40.0;
/// The dead linked by gaps of no more than this make one enemy army, as a
/// right click on one of them sends the picked companies against it; and
/// when the one their flag is on falls, the flag goes on to the nearest of
/// the army no further than this from it - none, and they hold where they
/// stand (the owner, 2026-12-02: "16px might be a better number then 10";
/// 10 till then, with the flag going on to the nearest anywhere; a raid's
/// front stands RAID_FILE apart).
pub const ARMY_LINK: f32 = 16.0;
pub const SHOOT_TICKS: u16 = 50;
/// Bowmen stop to shoot (the owner, 2026-12-07: "run stop shot, run stop
/// shoot and so on"): a company of them walking on with the dead in reach
/// stands BOW_HALT_TICKS for its bows to loose, then walks the rest of
/// SHOOT_TICKS, reloading on the way; a bowman on the move does not shoot.
pub const BOW_HALT_TICKS: u64 = 20;
/// (Since 2026-11-30, the owner: "make arrows move faster, too many misses!
/// even some larger leniency": 6 px a tick and a hit within 4, 4 and 3
/// before - of the arrows loosed in the tide's tests, 63% came down within
/// reach of one of the dead, 49% before.)
pub const ARROW_SPEED: f32 = 6.0;
pub const ARROW_SPREAD: f32 = 3.0;
pub const ARROW_HIT: f32 = 4.0;
/// A hound, quick and turning, is struck by an arrow landing within
/// HOUND_ARROW_HIT of it (the owner, 2026-11-26: arrows a little better at
/// hitting dogs; ARROW_HIT before; 5.5 since 2026-11-30, 4.5 before).
pub const HOUND_ARROW_HIT: f32 = 5.5;

// --- The dead -------------------------------------------------------------------
/// The main army (the owner, 2026-12-02: "a fixed wave size", not by the
/// town's people): MAIN_FIRST plain skeletons at the first wave,
/// MAIN_Y2_LAST at wave MAIN_Y2_WAVE (the last of Y2, `Game::raid_day`),
/// each wave the same share larger than the last - some 20% - and on at
/// that share without end. The armoured and the other kinds come on top.
/// (By the people till then: RAID_GROUP 4 and one for each RAID_PEOPLE 50,
/// FIRST_RAID 1.5 times, RAID_RAMP, RAID_GROWTH 1.05 a wave, from Y2
/// WAVE_PEOPLE by the year, from Y3 WAR_FIRST 100 tenfold a year.)
pub const MAIN_FIRST: f32 = 20.0;
pub const MAIN_Y2_LAST: f32 = 150.0;
pub const MAIN_Y2_WAVE: u32 = 12;
/// Raiding parties (the owner, 2026-12-02; main-army-and-raids-plan.md):
/// from the day after the main army's second wave, a party rises on a day
/// with chance PARTY_CHANCE - every other day on average - at an hour of
/// its own by the day's dice, on a main army's day too. It is PARTY_SHARE
/// of the last main army's plain skeletons and as much again times a roll
/// of 0 to 1 (15% to 30%), its armoured on top by the main army's share.
/// No warning: no horn, no mark. It goes for the least defended building
/// (`Game::least_defended`: farthest from any company and tower, less
/// PARTY_DRIFT of its distance from where the party is when it picks
/// anew), rising on the edge nearest it, and from PARTY_NEAR of it goes
/// straight for it.
pub const PARTY_CHANCE: f32 = 0.5;
pub const PARTY_SHARE: f32 = 0.15;
pub const PARTY_DRIFT: f32 = 0.5;
pub const PARTY_NEAR: f32 = 300.0;
/// The fog of war (`sim/sight.rs`; the owner, 2026-12-04): how far villagers
/// and buildings, soldiers, and towers and the town hall see. A tower sees
/// farther than anything shoots, and a main army where it gathers
/// (RAID_MUSTER). The edge of sight is SIGHT_EDGE broad. Kept by squares of
/// SIGHT_CELL, worked out every SIGHT_TICKS, a square coming or going by
/// SIGHT_FADE of 255 a tick. Land out of sight keeps FOG_LIGHT of 256 of its
/// light.
pub const SIGHT: [f32; 3] = [160.0, 240.0, 450.0];
pub const SIGHT_EDGE: f32 = 48.0;
pub const SIGHT_CELL: usize = 16;
pub const SIGHT_TICKS: u64 = 10;
/// What has been explored is added to every EXPLORE_TICKS.
pub const EXPLORE_TICKS: u64 = 30;
pub const SIGHT_FADE: u64 = 12;
pub const FOG_LIGHT: u32 = 165;
/// Lairs (`sim/lair.rs`; the owner, 2026-12-03): the dead asleep on the map
/// from the start, within LAIR_BAND of the side from its edge (the smallest
/// map's share, the largest's), LAIR_START and more from the start and
/// LAIR_ROAD from an old road (newcomers camp CAMP_ASIDE off it, a hound sees
/// HOUND_SIGHT), LAIR_APART from each other. The home hills' iron, sulphur and
/// crystal are guarded wherever they lie (the iron no more since 2026-12-05:
/// it lies in the safe circle).
pub const LAIR_BAND: (f32, f32) = (0.25, 0.4);
pub const LAIR_START: f32 = 800.0;
pub const LAIR_ROAD: f32 = 200.0;
pub const LAIR_APART: f32 = 250.0;
/// Small groups besides, 2 to 15 skeletons (5 to 15 till 2026-12-05), so many
/// to 1024 x 1024 px (1.5 till then): as far from the start, the roads and
/// each other, LAIR_APART from any ore, but anywhere on the map (the owner,
/// 2026-12-04).
pub const LAIR_SCATTER: f32 = 2.5;
/// The map more dangerous from the start (the owner, 2026-12-05): no enemy
/// within SAFE_START of the start - the home hills' stone, coal and iron -
/// ever. Of each lair ROAM_DAY by day and ROAM_NIGHT by night are out (the
/// skeletons and hounds; rounded up), wandering within ROAM_RANGE of it, to a
/// new spot every ROAM_TICKS, never nearer the start than SAFE_START +
/// ROAM_MARGIN; they go for the living they see, all but newcomers on their
/// way in, and never into the safe circle. Free bands besides, BANDS to
/// 1024 x 1024 px of 1 to 3 skeletons, LAIR_APART from the lairs, always out,
/// wandering within BAND_RANGE of where they began. A lair is cleared
/// when none of it is left at home (it never sends its last one out): those
/// of it still out wander on as a free band; none come anew.
pub const SAFE_START: f32 = 700.0;
pub const ROAM_DAY: f32 = 0.15;
pub const ROAM_NIGHT: f32 = 0.4;
pub const ROAM_RANGE: f32 = 400.0;
pub const ROAM_TICKS: u64 = 1200;
pub const ROAM_MARGIN: f32 = 150.0;
pub const BANDS: f32 = 3.0;
pub const BAND_RANGE: f32 = 300.0;
/// A soldier within LAIR_WAKE of any of it wakes a lair. Awake, they see
/// LAIR_SIGHT far and go for those within LAIR_LEASH of it, then home: within
/// LAIR_REST they sleep. Nothing is built within LAIR_HOLDS (the home hills'
/// coal lies HOME_PAIR from their iron, and is free). Hunters and foragers
/// keep LAIR_SHY from its middle: FEAR_RADIUS from the outermost of a camp.
pub const LAIR_WAKE: f32 = 100.0;
pub const LAIR_SIGHT: f32 = 160.0;
pub const LAIR_LEASH: f32 = 300.0;
pub const LAIR_REST: f32 = 40.0;
pub const LAIR_HOLDS: f32 = 80.0;
pub const LAIR_SHY: f32 = 120.0;
/// A stack on the ground is fetched only once none of the dead are within
/// STACK_SAFE of it or of the way there from the hall (LAIR_SIGHT and a
/// margin), nor a lair's sleepers within LAIR_SHY - the player clears them
/// first: looked at every STACK_LOOK ticks (`Game::stack_safe`; the owner,
/// 2026-12-08).
pub const STACK_SAFE: f32 = 220.0;
pub const STACK_LOOK: u64 = 20;
/// Noise (`dokumentation/danger-plan.md`, the owner, 2026-12-07: "do 1",
/// noise is provocation): within NOISE_REACH px of a lair, each villager
/// felling, chopping up a felled tree or at a mine's face adds NOISE_WORK
/// to its unrest at each look (`keep_lairs`, every 20 ticks), each shot - a
/// cannon, a mortar, a shell bursting, a powder or a mine's blast -
/// NOISE_SHOT; a look with none heard cools it by NOISE_COOL. At NOISE_WAKE
/// it wakes whole, riled: it goes for the works that made the noise. Noise
/// made in the safe circle (SAFE_START), or for a building in it, is not
/// heard. (One woodcutter at it: four hours; quiet, it cools from the mark
/// in sixteen.)
pub const NOISE_REACH: f32 = 300.0;
pub const NOISE_WORK: f32 = 1.0;
pub const NOISE_SHOT: f32 = 5.0;
pub const NOISE_COOL: f32 = 0.25;
pub const NOISE_WAKE: f32 = 60.0;
/// Summoner camps (`dokumentation/danger-plan.md`, the owner, 2026-12-07):
/// one to SUMMONER_AREA squares of 1024 px of map, at least one (1, 2 and 6
/// on the three sizes), laid as the camps are, each SUMMONERS necromancers
/// and a guard of SUMMON_GUARD skeletons that never march, known from the
/// start. From the main army's first wave its necromancers summon: a mass of
/// SUMMON_SHARE of the last wave's plain skeletons (SUMMON_LEAST at the
/// least; from Y2 a giant besides), gathered in SUMMON_DAYS by all of them -
/// in as much more by each fewer - which then marches, a raiding party for
/// the town's building nearest the camp. Cleared once its necromancers have
/// fallen.
pub const SUMMONER_AREA: f32 = 10.0;
pub const SUMMONERS: u32 = 3;
pub const SUMMON_GUARD: u32 = 10;
pub const SUMMON_SHARE: f32 = 0.5;
pub const SUMMON_LEAST: u32 = 10;
pub const SUMMON_DAYS: u32 = 3;
/// From Y2 on the field holds GIANTS_MID_Y2 giants at mid Y2
/// (GIANTS_YEAR), GIANTS_A_YEAR times as many a year later: one at the
/// start of Y2, four by its middle, forty by mid Y3, a hundred and more by
/// its end. (Twice that since 2026-11-30, the owner: "double the amount of
/// giants in every wave": 8 at the mid point, 80 a year on; 4 before.)
pub const GIANTS_MID_Y2: f32 = 8.0;
pub const GIANTS_YEAR: f32 = 2.5;
pub const GIANTS_A_YEAR: f32 = 10.0;
/// From NECROS_YEAR (a quarter into Y2) a raid brings at least one
/// necromancer, one more every 1 / NECROS_A_YEAR of a year: six by mid Y3.
pub const NECROS_YEAR: f32 = 2.25;
pub const NECROS_A_YEAR: f32 = 4.0;
/// Out of sight: beyond this of the town hall and of the town (px).
pub const RAID_DISTANCE: f32 = 1500.0;
/// Since 2026-11-21 (the owner) a raid rises at the edge of the map,
/// RAID_EDGE short of it, the way it comes from - always there, since
/// 2026-11-25 (`Game::find_raid_from`); beyond RAID_DISTANCE of
/// the town hall and of the town, out of sight, the dead come on along their
/// way DEAD_FAR_PACE times as fast as they walk (since 2026-11-30, the
/// owner: "a gentler speed-up"; DEAD_FAR_CELLS cells of 4 px a tick, some
/// ninety times, till then: they seemed to rise half way in) - and the way
/// they come, the whole of it, can be walled.
pub const RAID_EDGE: f32 = 32.0;
/// The losses the town remembers (`Game::losses`): the last so many. Where
/// someone died a small skull floats up LOSS_MARK_RISE of the interface's
/// pixels and fades out, over LOSS_MARK_TICKS (3 s at speed 1; the owner,
/// 2026-11-29 - till then a skull on a plate stood there for a day).
pub const LOSSES_KEPT: usize = 50;
pub const LOSS_MARK_TICKS: u64 = 60;
pub const LOSS_MARK_RISE: i32 = 10;
/// One of the dead where its way does not lead has reached the town only
/// with a building within this of it (px): further out it has strayed, and
/// makes straight for the town.
pub const DEAD_STRAYED: f32 = 200.0;
/// One of the dead off its way looks this many cells round for it again
/// before it makes straight for the town (`Game::way_back`).
pub const DEAD_WAY_BACK: i32 = 4;
/// The dead are drawn to the town's garrisons first, so the soldiers meet
/// them however slow they are (the owner, 2026-11-26: "a magnetic pull"):
/// each goes for the building that pulls hardest - its weight over its
/// distance - a war stable or a bowmen's or swordsmen's garrison
/// GARRISON_PULL, a home HOME_PULL for each living in it. A garrison it
/// makes for along the garrison's own way from wherever that reaches; it
/// looks again every DEAD_PULL_TICKS.
pub const GARRISON_PULL: f32 = 50.0;
pub const HOME_PULL: f32 = 1.0;
pub const DEAD_PULL_TICKS: u64 = 40;
/// How much faster the dead come on far off and unseen (`RAID_EDGE`).
pub const DEAD_FAR_PACE: f32 = 3.0;
/// The dead spread out (the owner, 2026-11-23: so the player sees how many
/// are coming; 12 until 2026-11-24, when the owner had them come a little
/// closer together): each is pushed away from every other within DEAD_SPREAD of
/// it (twice that from a giant), the nearer the harder, by at most
/// DEAD_PUSH a tick - on the way in and round what they attack. Their
/// steps wear the ground DEAD_WEAR times as hard as a villager's, so a way
/// the raids come by widens, turns to dirt and loses its trees.
pub const DEAD_SPREAD: f32 = 8.0;
/// From this many of the dead on, they are pushed apart on every core at
/// once (`Game::step_dead`); fewer are not worth waking the threads for.
pub const DEAD_AT_ONCE: usize = 256;
pub const DEAD_PUSH: f32 = 0.3;
pub const DEAD_WEAR: u8 = 2;
/// A giant tramples every tree in its way (the owner, 2026-11-23): one
/// whose crown comes within GIANT_TRAMPLE of where it steps goes down,
/// its trunk left lying the way the giant went (for a forester to chop),
/// and leaves under its feet are gone too.
pub const GIANT_TRAMPLE: f32 = 4.0;
/// The first RAIDS_SLOW + 1 raids come RAID_DAYS apart (the owner,
/// 2026-11-27: "the first 5 waves have 6 days between them"; the first
/// three till then), the next RAIDS_FOUR every RAID_DAYS_YEAR2, and every
/// RAID_DAYS_MID2 after them - all of it 4 days later than the 2026-11-26
/// pace (every 4 days from Y2, every other day from mid Y2: "from mid year
/// 2 I want a wave every other day"). RAID_DAYS_LATER is the old pace the
/// kinds that come raid by raid still keep (`Game::kinds_wave`).
pub const RAID_DAYS: u32 = 6;
/// When in its day a raid rises (`Game::raise_dead`), as a share of the
/// day: dawn, 06:00. The wave timer counts down to it (the owner,
/// 2026-11-30: it said NOW from midnight, six hours before).
pub const RAID_RISES: f32 = 0.25;
pub const RAIDS_SLOW: u32 = 4;
pub const RAIDS_FOUR: u32 = 2;
pub const RAID_DAYS_LATER: u32 = 6;
pub const RAID_DAYS_YEAR2: u32 = 4;
pub const RAID_DAYS_MID2: u32 = 2;
/// The new game page's FIRST WAVE (the owner, 2026-11-28: "changing the
/// grace period before the first attack by moving it back. default = 0,
/// next is +6days and last is +12 days"): the days the dead come later
/// than in a default game - the first wave and every one after it, and
/// their growth by the years with them (`Game::years_in`), so it is the
/// same game, the dead's clock started later. A save from before is 0.
pub const WAVE_LATER: [u32; 3] = [0, 6, 12];
/// A raid comes on arrayed, gathers, and storms together (the owner,
/// 2026-11-25: "they should spread out, hold together, and try to engage
/// together" - they came in a file by one road and were shot down a few at
/// a time), in a front as broad as the town's defences seen from where it
/// rises (the owner, 2026-11-29: "match up to the wall" - till then in
/// bands of 25 side by side, as wide as its numbers made it): its skeletons
/// rank behind rank RAID_RANK apart, RAID_FILE apart in each - and deep
/// before it is broad (the owner, 2026-11-29, of 99 dead in one rank
/// 1,552 px long: "still bunched and not individuals on a long line"; one
/// every 16 px they were till then): RAID_DEEP ranks at the
/// least, so a small raid is a bunch before a part of a long wall and only
/// one with the numbers fills the town's breadth - and, however small the
/// town, no fewer abreast than twice the square root of their number; in
/// groups, a gap of RAID_GROUP_GAP after every so many files ("maybe some
/// groupings"); its giants, its bloated and its necromancers each
/// in a rank behind, spread along the whole front. That front is what it
/// has before the town. **It marches as a column** - as many abreast as the
/// square root of its number, no more than RAID_COLUMN_DEEP ranks deep -
/// **and opens as it comes near** ("a drop that expands toward the wall"):
/// each walker from the column's place to the front's over the last
/// stretch before the halt, RAID_FAN px of the way for each px the
/// outermost has to step aside (RAID_FAN_MAX at the most: not from
/// before the last bridge), by how far it has to go itself - the head
/// before the tail (`dead::Fold`). And the front is no broader than the
/// open ground where it will halt: the stretch of the halt's line that
/// water and rock do not break, through where its way meets it
/// (`Game::room_before`, looked at again every RAID_ROOM_TICKS) - before a
/// wall between a mountain and a lake a large raid stands deeper, not out
/// on the rock - and as it opens it moves aside as far as it must to stand
/// on that ground: with a mountain close on one side of its way, the drop
/// spreads the other way. Till then the front was a straight line
/// across the way the raid's middle went, from the moment it rose, as
/// broad as the town: laid over rivers and mountains, turning with every
/// bend of the way. Each is kept to its
/// place by a step aside of at most RAID_LANE_PUSH a tick. They halt
/// RAID_MUSTER short of the town's nearest work - 30 px beyond a
/// ballista's reach (the owner, 2026-11-29; 256 px till then, inside it),
/// and with black powder on 30 px beyond a cannon tower's (2026-11-30) -
/// till RAID_MUSTER_SHARE of them and every giant are up - or
/// RAID_MUSTER_TICKS have gone by since the first halted, or
/// RAID_MUSTER_LOSS of them have fallen there - and then storm: the
/// slowest setting off at the horn, the faster as much later as brings them
/// all to the walls at once.
pub const RAID_FILE: f32 = 8.0;
pub const RAID_RANK: f32 = 7.0;
pub const RAID_DEEP: usize = 5;
pub const RAID_GROUP_GAP: f32 = 16.0;
pub const RAID_COLUMN_DEEP: usize = 24;
pub const RAID_FAN: f32 = 2.0;
pub const RAID_FAN_MAX: f32 = 480.0;
pub const RAID_ROOM_TICKS: u64 = 64;
/// A raid goes for a stretch of the town's works of its own (`dead::Aim`;
/// the owner, 2026-12-01: "spread them out against the wall, pick parts
/// that is not fastest to walk by, but are possible to attack"): a spot on
/// the halt's line picked by its dice, no further along the ground before
/// the town than RAID_AIM_REACH from where its way meets that line, walked
/// to over the band RAID_AIM_BAND deep outside it; it gathers within its
/// front's half breadth of the spot, and RAID_AIM_NEAR at the least.
pub const RAID_AIM_BAND: f32 = 320.0;
pub const RAID_AIM_REACH: f32 = 800.0;
pub const RAID_AIM_NEAR: f32 = 48.0;
/// (The step aside to a walker's place, RAID_LANE_PUSH, goes with the dead's
/// pace: on a column's flank the field leads in at a slant, a diagonal step
/// carrying one in by its pace over the square root of two, and the push
/// must keep up or the column narrows to a file. 0.25 till 2026-12-02,
/// tuned on a pace of 0.35; at 0.5 the column stood 42 px broad, not 72.)
pub const RAID_LANE_PUSH: f32 = SKELETON_SPEED * 5.0 / 7.0;
/// One of a raid more than two ranks behind its place before the horn
/// walks DEAD_CATCH_UP times its pace till it is back (the owner,
/// 2026-12-02: "give the slower skeleton a speed boost to catch up"):
/// every kind walks at a skeleton's pace since 2026-11-30, so none was
/// faster for one left behind to catch up with (`Front::hurry`), and a
/// tail left behind at a ford or a bridge stayed behind. Those ahead still
/// hold for it (`Game::hurry`).
pub const DEAD_CATCH_UP: f32 = 1.2;
/// One of the dead that moved less than this last tick on the march stood
/// still: DEAD_STUCK_BEHIND ranks or more behind its rank, it is stuck, and
/// left out of its raid's front (`keep_musters`).
pub const DEAD_STILL: f32 = 0.02;
pub const DEAD_STUCK_BEHIND: f32 = 4.0;
pub const RAID_MUSTER: f32 = if BLACK_POWDER { CANNON_RANGE.max(MORTAR_RANGE) } else { BALLISTA_RANGE } + 30.0;
pub const RAID_MUSTER_SHARE: f32 = 0.8;
pub const RAID_MUSTER_TICKS: u64 = 1500;
pub const RAID_MUSTER_LOSS: f32 = 0.1;
/// After the horn all of it sets off at once, and **the raid comes on at
/// the pace of its slowest** (the owner, 2026-11-29: "the skeletons can
/// keep the same speed as the giants stay with them while getting
/// closer"): one faster than they goes no faster while it is as far ahead
/// of them as its place in the front is. **The skeletons go in first**
/// (the owner, the same day: "high end units should not go first ... make
/// the base skeleton hit the meat grinder first"): they stand in the
/// first ranks, and keep RAID_AFTER ticks' walk more ahead of the rest -
/// the armoured, the giants, the bloated, the necromancers - than the
/// ranks give them. One more than RAID_APART ahead of its place has
/// nobody to stay with (the slowest held up far behind) and goes at its
/// own pace. (Till that day the slowest set off first, so that all came to
/// the walls at once: a giant walked the 300 px ahead of everyone. Then,
/// for a few hours, each of the rest set off so as to come RAID_AFTER
/// behind the skeletons at its own pace: a giant came a thousand ticks
/// after them.) On the march a giant goes no nearer the column's head
/// than RAID_VAN ranks behind it. (RAID_STORM_WAIT: the longest one
/// waited its turn after the horn, till then; none waits now. The tests'
/// measure of how long one of the dead may stand still.) Since every kind
/// walks at a skeleton's pace (2026-11-30) none is slower to keep behind,
/// so the rest set off RAID_AFTER ticks after the skeletons at the horn
/// (2026-12-02: a giant came to the wall with the first skeleton) - 100,
/// 50 px at 0.5; 200 till then, tuned on a giant's 0.18.
pub const RAID_STORM_WAIT: u64 = 900;
pub const RAID_AFTER: u64 = 100;
pub const RAID_APART: f32 = 200.0;
/// The horn does not wait for a giant nearer than this to where it halts.
pub const RAID_GIANT_NEAR: f32 = 100.0;
pub const RAID_VAN: f32 = 4.0;
/// The tide (`sim::tide`): the land's height to the dead, made over a
/// window round the town - its buildings within TIDE_REACH of the hall
/// (straight east-west and north-south), and TIDE_MARGIN more: a raid halts
/// RAID_MUSTER out, well inside it. Made anew when the buildings change,
/// while the dead are about - no oftener than every TIDE_EVERY ticks (in a
/// browser, where it is made on the game's one thread, far less often) -
/// and put in force TIDE_INSTALL ticks after it was asked for.
/// A wall that shuts the town off counts as TIDE_WALL px of walking to
/// one of the dead at its foot (a skeleton was some 760 ticks over one, the
/// time it walks 266 px, when this was set; some 450 since it climbs it
/// in WALL_CLIMB_TICKS): it goes round to a hole in the wall that is no
/// further out of its way. And a standing wall shuts the town off where
/// the ground behind it is within TIDE_THICK through the wall.
/// Any other standing wall - one that stands free, or shuts off nothing -
/// costs TIDE_FREE a cell to cross, open ground's 20: some 30 px of
/// walking for the whole wall, so the way to the town bends round its end
/// from no further off than that.
/// Before the works, the town is the ground within TIDE_TOWN of a
/// building's door, or of the straight line between two doors no further
/// apart than TIDE_CLOSE: come there, one of the dead goes on from house
/// to house by itself.
pub const TIDE_WALL: f32 = 256.0;
pub const TIDE_TOWN: f32 = 48.0;
pub const TIDE_CLOSE: f32 = 128.0;
pub const TIDE_THICK: f32 = 48.0;
pub const TIDE_FREE: u8 = 60;
/// The dead are drawn a little toward where the town's soldiers stand
/// thickest (the owner, 2026-11-29: "just a slight pull"): counted by
/// squares of MIGHT_SQUARE px every MIGHT_TICKS and smoothed over three
/// squares round, the way toward more of them bends a charge by up to
/// DEAD_DRAWN of its own step (some seventeen degrees) - half of that
/// where there are MIGHT_HALF more of them a square that way.
pub const MIGHT_SQUARE: f32 = 64.0;
pub const MIGHT_TICKS: u64 = 20;
pub const MIGHT_HALF: f32 = 0.1;
pub const DEAD_DRAWN: f32 = 0.15;
pub const TIDE_REACH: f32 = 4096.0;
pub const TIDE_MARGIN: f32 = 600.0;
pub const TIDE_EVERY: u64 = if IN_BROWSER { 600 } else { 50 };
pub const TIDE_INSTALL: u64 = 20;
/// A skeleton shambles at SKELETON_SPEED, sees the living within
/// SKELETON_SIGHT and strikes within STRIKE_REACH every STRIKE_TICKS. One
/// blow kills a villager; a soldier falls to SOLDIER_WOUNDS. It takes
/// SKELETON_HP blows (an arrow or a sword's blow is one) to put it down.
/// (0.5 since 2026-12-02, the owner's; 0.35 before. The armoured, the
/// bloated, giants and necromancers walk at it too.)
pub const SKELETON_SPEED: f32 = 0.5;
pub const SKELETON_SIGHT: f32 = 48.0;
pub const STRIKE_REACH: f32 = 4.0;
pub const STRIKE_TICKS: u16 = 60;
pub const SOLDIER_WOUNDS: u8 = 3;
pub const SKELETON_HP: u8 = 3;

/// Giants (`sim/dead.rs`): one of the dead, many times as hard to bring
/// down, who does not climb a wall but clubs it down, and smashes buildings
/// rather than setting them alight.
pub const GIANT_HP: u8 = 40;
/// From raid GIANTS_FROM on (the first is 1) a raid may bring giants:
/// GIANT_ROLLS chances, one more every GIANT_ROLL_EVERY raids, each one a
/// giant with a chance that starts at GIANT_CHANCE and grows by
/// GIANT_CHANCE_GROW a raid, up to GIANT_CHANCE_MOST. From raid GIANT_ALWAYS
/// on at least one comes.
pub const GIANTS_FROM: u32 = 4;
/// Hounds - the dead's dogs - run with a raid at HOUND_SPEED (faster
/// than a villager on open ground, slower than one on a path), scent the
/// living out in the open from
/// HOUND_SIGHT, bite every HOUND_BITE ticks and fall to HOUND_HP blow; a
/// wall stops them, and they run along it (one way for HOUND_PROWL ticks,
/// then back). They burn nothing. The first come with raid HOUNDS_FROM,
/// HOUND_PACK of them, one more every HOUND_PACK_EVERY raids up to
/// HOUND_PACK_MOST.
pub const HOUND_SPEED: f32 = 1.6;
pub const HOUND_SIGHT: f32 = 120.0;
pub const HOUND_BITE: u16 = 40;
/// A hound in the town with nobody in sight goes on to another building
/// every HOUND_ROAM ticks, one within HOUND_ROAM_REACH of it (it sets
/// nothing alight, and stood at the first it came to for good).
pub const HOUND_ROAM: u64 = 600;
pub const HOUND_ROAM_REACH: f32 = 400.0;
pub const HOUND_HP: u8 = 1;
pub const HOUND_PROWL: u64 = 300;
pub const HOUNDS_FROM: u32 = 2;
pub const HOUND_PACK: u32 = 2;
pub const HOUND_PACK_EVERY: u32 = 2;
pub const HOUND_PACK_MOST: u32 = 8;
/// A hound runs with the raid it rose with (`dead::Muster::hounds`; the
/// owner, 2026-12-01: "follow the skeletons, make them hunt around the
/// army it follows"; till then they ran on ahead): to a spot HOUND_RING px
/// about its army's middle, another every HOUND_SNIFF ticks, and after the
/// living it scents no further than HOUND_LEASH from that middle. Further
/// from it than HOUND_LOST, or once its army has fallen, it runs free.
pub const HOUND_RING: (f32, f32) = (40.0, 100.0);
pub const HOUND_SNIFF: u64 = 90;
pub const HOUND_LEASH: f32 = 120.0;
pub const HOUND_LOST: f32 = 360.0;
/// Carrion crows fly straight over anything at CROW_SPEED, a CROW_LIFT px
/// up, and peck at the living out of doors - soldiers on the walls too -
/// seen from CROW_SIGHT, every CROW_PECK ticks; with no one to peck they
/// wheel round the town CROW_CIRCLE px out. One arrow brings one down;
/// blades reach one only while it is down low (CROW_LOW). A flock comes with raid CROWS_FROM:
/// CROW_FLOCK of them, one more every CROW_FLOCK_EVERY raids, up to
/// CROW_FLOCK_MOST.
pub const CROW_SPEED: f32 = 1.2;
pub const CROW_LIFT: i32 = 5;
pub const CROW_SIGHT: f32 = 100.0;
pub const CROW_PECK: u16 = 90;
/// A crow that pecks a soldier stays down low for CROW_LOW ticks after it,
/// and any blade within reach may strike it then - a swordsman's, the
/// militia's, a bowman's sword (3 s; the owner, 2026-12-01: "after a bird
/// attacks a swordsmen they are attackable for 3s by swordsmen"; till then
/// only shots reached a crow).
pub const CROW_LOW: u16 = 3 * TICKS_PER_SEC as u16;
pub const CROW_CIRCLE: f32 = 90.0;
pub const CROW_HP: u8 = 1;
pub const CROWS_FROM: u32 = 5;
/// Crows go for grouped soldiers (`Game::crow_prey`): the soldiers about
/// one are those in the CROW_GROUP px cells round its own.
pub const CROW_GROUP: f32 = 32.0;
/// And none before the third year (`Game::years_in`; the owner,
/// 2026-11-27: "we also dont want any crows until year 3"; Y2's summer
/// since 2026-11-26).
pub const CROWS_YEAR: f32 = 2.0;
pub const CROW_FLOCK: u32 = 6;
pub const CROW_FLOCK_EVERY: u32 = 2;
pub const CROW_FLOCK_MOST: u32 = 20;
/// With crows about, a villager running to hide passes by nearer shelters
/// for one under a manned tower's bows, if it is within COVER_RUN px.
pub const COVER_RUN: f32 = 100.0;
/// The necromancer walks behind its raid at a skeleton's pace toward the
/// fallen lying within NECRO_SEEK, raises one within NECRO_REACH as a
/// skeleton every NECRO_RAISE ticks, steps away from soldiers nearer than
/// NECRO_KEEP_OFF, fights no one and burns nothing, and takes NECRO_HP
/// blows. One comes with raid NECROS_FROM, one more every NECROS_EVERY
/// raids, up to NECROS_MOST.
pub const NECRO_HP: u8 = 10;
pub const NECRO_SEEK: f32 = 400.0;
pub const NECRO_REACH: f32 = 120.0;
pub const NECRO_RAISE: u16 = 300;
pub const NECRO_KEEP_OFF: f32 = 70.0;
pub const NECROS_FROM: u32 = 8;
pub const NECROS_EVERY: u32 = 6;
pub const NECROS_MOST: u32 = 3;
/// The bitten turn (`dokumentation/danger-plan.md`, the owner, 2026-12-07):
/// a villager the dead cut down rises as one of them where they lie,
/// BITE_TICKS (an hour) after they fell - unless a soldier is within
/// BITE_GUARD px of them then, when they are laid to rest for good.
pub const BITE_TICKS: u64 = DAY_TICKS as u64 / 24;
pub const BITE_GUARD: f32 = 100.0;
/// The armoured dead: iron on the bones. Wooden arrows glance off them, an
/// iron one bites one time in ARMOURED_BITE_IN; blades and bolts harm them
/// as a skeleton. ARMOURED_HP blows, ARMOURED_SPEED. From raid
/// ARMOURED_FROM a share of each raid's skeletons wear it: ARMOURED_SHARE,
/// ARMOURED_SHARE_GROW more a raid, up to ARMOURED_SHARE_MOST.
pub const ARMOURED_HP: u8 = 6;
/// (As a skeleton since 2026-11-30, the owner: "no enemy is slower than the
/// base skeleton"; 0.3 before.)
pub const ARMOURED_SPEED: f32 = SKELETON_SPEED;
pub const ARMOURED_BITE_IN: u32 = 3;
pub const ARMOURED_FROM: u32 = 10;
pub const ARMOURED_SHARE: f32 = 0.1;
pub const ARMOURED_SHARE_GROW: f32 = 0.02;
pub const ARMOURED_SHARE_MOST: f32 = 0.5;
/// The bloated dead: swollen, slow (BLOATED_SPEED), BLOATED_HP blows. They
/// do not climb a wall but make their way to it - or to any building in
/// their way - and burst there, or wherever they fall: every building
/// within BLOAT_REACH set alight, every wall's section there knocked down
/// by BLOAT_BLOWS of a giant's blows, the villagers there killed and the
/// soldiers wounded. From raid BLOATED_FROM, BLOATED_BASE of them,
/// BLOATED_GROW more every BLOATED_EVERY raids, up to BLOATED_MOST. (All
/// doubled since 2026-11-30, the owner: "double the enemy that explodes on
/// the wall"; 1, 1 and 8 before.)
pub const BLOATED_HP: u8 = 2;
/// (As a skeleton since 2026-11-30, the owner's; 0.25 before.)
pub const BLOATED_SPEED: f32 = SKELETON_SPEED;
pub const BLOAT_REACH: f32 = 20.0;
pub const BLOAT_BLOWS: u32 = 2;
pub const BLOATED_FROM: u32 = 12;
pub const BLOATED_BASE: u32 = 2;
pub const BLOATED_GROW: u32 = 2;
pub const BLOATED_EVERY: u32 = 3;
pub const BLOATED_MOST: u32 = 16;
pub const GIANT_ROLLS: u32 = 2;
pub const GIANT_ROLL_EVERY: u32 = 6;
pub const GIANT_CHANCE: f32 = 0.25;
pub const GIANT_CHANCE_GROW: f32 = 0.05;
pub const GIANT_CHANCE_MOST: f32 = 0.9;
pub const GIANT_ALWAYS: u32 = 16;
/// Pixels a tick: a skeleton's pace (since 2026-11-30, the owner: "make the
/// giant move the same speed as the base skeleton"; 0.18, about half, before).
pub const GIANT_SPEED: f32 = SKELETON_SPEED;
/// Ticks between blows of its club, and how far the club reaches.
pub const GIANT_SWING: u16 = 100;
pub const GIANT_REACH: f32 = 7.0;
/// The share of a building's build work one blow knocks off.
pub const GIANT_BLOW: f32 = 0.125;
/// A skeleton's blow on a wall's section or a gatehouse still going up
/// knocks off a quarter of what a giant's does (the owner, 2026-11-23): a
/// section levelled by 32 of one's blows.
pub const SKELETON_BLOW: f32 = GIANT_BLOW / 4.0;
/// Shut out at a stone wall, skeletons crowd within GIANT_GUARD of the
/// nearest giant, in front of it, till it clubs a way through.
pub const GIANT_GUARD: f32 = 3.0 * DEAD_SPREAD;
/// Wounds one blow gives a soldier (a skeleton's gives one).
pub const GIANT_WOUNDS: u8 = 2;
/// No one works on a site with one of the dead within this of it.
pub const REPAIR_SAFE: f32 = FEAR_RADIUS;
/// A wall's section or gatehouse knocked down is raised again unless one of
/// the dead is within this of it (the owner, 2026-11-26: "breaches repaired
/// at once").
pub const BREACH_SAFE: f32 = 16.0;
/// The town is under attack while one of the dead is within ALARM_REACH of
/// a building or a soldier (`Game::war`'s battle): then every guard mans
/// the towers, whatever their shift (the owner, 2026-11-26: "if the npc
/// are attacked, manning the tower at any time is needed").
pub const ALARM_REACH: f32 = 300.0;
/// With a flyer within FLYER_CALL of a tower (a tower's bowshot), the
/// grown villagers within TOWER_CALL of it fill its places - from indoors
/// too - and come down once no flyer is within FLYER_CALL * 1.5 (the
/// owner, 2026-11-26: "if flyers are close fill the towers with close by
/// npc, even if they are in building").
pub const FLYER_CALL: f32 = BOW_RANGE * TOWER_REACH;
pub const TOWER_CALL: f32 = 120.0;
/// From the first winter, the villagers found an arrow tower of their own
/// where the houses stand thickest: one for every TOWER_HOUSES houses (an
/// upgraded one counts; 25 gave a town of 45 houses one tower), none
/// within TOWER_APART of another (the owner, 2026-11-26: "when winter year
/// one hits, auto building arrow towers are allowed by the citizens for
/// protecting dense areas").
pub const TOWER_HOUSES: usize = 12;
pub const TOWER_APART: f32 = 150.0;

/// A ballista (`Kind::Ballista`): manned by two town guards, it looses a
/// bolt at once at the nearest giant within BALLISTA_RANGE - three times a
/// bow's (twice until 2026-11-24, the owner: half as far again) -
/// else at the nearest of the dead, and is wound again in BOLT_RELOAD ticks
/// (twice that with one at it). A bolt does BOLT_HIT where it comes down
/// within BOLT_REACH of one (a giant is broad).
pub const BALLISTA_CREW: usize = 2;
pub const BALLISTA_RANGE: f32 = 3.0 * BOW_RANGE;
pub const BOLT_RELOAD: u16 = 160;
pub const BOLT_HIT: u8 = 10;
pub const BOLT_REACH: f32 = 6.0;
pub const BOLT_SPEED: f32 = 8.0;
pub const BOLT_SPREAD: f32 = 2.0;
/// Bolts a ballista keeps.
pub const BALLISTA_BOLTS: u32 = 12;
/// Ticks for an arrowsmith to make a bolt (a unit of wood brought, one of
/// iron from the stores).
pub const BOLT_TICKS: u32 = 600;
/// A building the dead set alight burns for BURN_TICKS, charring as it
/// goes (a step every BURN_STEP ticks), and is gone. Stone does not burn:
/// the town hall and the armory.
pub const BURN_TICKS: u32 = 4200;
/// The dead tear a building down with their hands (a play tester,
/// 2026-11-29: "10 skeletons should tear down a building in
/// 30min-60min"; siege-plan.md, B): a skeleton's blow on a finished
/// building is SKELETON_BLOW of it, as on a gatehouse - thirty-two blows,
/// ten skeletons 38 game minutes - and on a tower, a ballista, a garrison
/// or an armory TEAR_TOUGH of that. No more than TEAR_CROWD tear at
/// one building at once (TEAR_CROWD_HALL at the town hall); one of the dead
/// within DEAD_LURE of a building with room at it turns to it.
pub const TEAR_TOUGH: f32 = 0.25;
pub const TEAR_CROWD: u8 = 10;
pub const TEAR_CROWD_HALL: u8 = 20;
pub const DEAD_LURE: f32 = 50.0;
/// The town hall falls no sooner than HALL_FALL_TICKS after the first blow
/// on it - two game hours, 30 s at the game's own pace - however many tear
/// at it; while a soldier stands within HALL_GUARD of it, at half that
/// rate: HALL_HELD_TICKS (the play tester: "town hall should take minimum
/// of 30s to fall, if defending npc army are close then 60s to fall").
/// With the hall the town falls (the owner, 2026-11-29).
pub const HALL_FALL_TICKS: u32 = 600;
pub const HALL_HELD_TICKS: u32 = 1200;
pub const HALL_GUARD: f32 = 96.0;
/// A damaged building mends by itself, all of it in MEND_DAYS (12 since
/// 2026-12-03, the owner: a mason mends it sooner; 4 till then), while none
/// of the dead are within FEAR_RADIUS of it and it is not on fire.
pub const MEND_DAYS: u32 = 12;
/// A villager who sees one of the dead within FEAR_RADIUS runs for the
/// nearest building that is not on fire and hides in it for at least
/// HIDE_TICKS, until none of the dead is that near.
pub const FEAR_RADIUS: f32 = 64.0;
/// The dead within this of one another, chained, are one group
/// (`Game::dead_groups`: the top bar's skull goes to each in turn).
pub const DEAD_GROUP_REACH: f32 = 120.0;
/// One gone a day without food comes out of hiding for supper unless the
/// dead are this near (`Game::fear_of`).
pub const FEAR_HUNGRY: f32 = 24.0;
/// Villagers with a bow (the owner, 2026-11-23): every grown villager but the
/// town's guard fetches a bow, from a store or the arrowsmith's shelf, while
/// the town holds more bows than the garrisons' reserve wants
/// (`Game::spare_bows`), and keeps it; and VILLAGER_ARROWS arrows - half a
/// sheaf, the other half left at that store for the next - fetched again
/// once they are all shot. One of the dead within BOW_RANGE, they stand and
/// shoot (`State::Shoot`) till it is down or gone or the arrows are; then
/// as before, which may be a run for shelter.
pub const VILLAGER_ARROWS: u8 = 10;
/// One of the dead come within VILLAGER_RUN of a villager shooting at it,
/// they stop and run for shelter (the owner, 2026-11-23: they stood and
/// shot till it struck them down).
pub const VILLAGER_RUN: f32 = 24.0;
pub const HIDE_TICKS: u64 = 600;
pub const BURN_STEP: u64 = 100;
pub const TOOL_BOOST: f32 = 0.5;
/// At the foresters', a tool for every place makes the work
/// FORESTER_TOOL_BOOST faster (the owner, 2026-12-01: TOOL_BOOST before).
pub const FORESTER_TOOL_BOOST: f32 = 0.15;
/// At the workshops that use tools - the black powder maker, cannon maker,
/// bomb forge, carpenter's, arrowsmith's, weaponsmith's, woodwright's,
/// smelter, brick kiln and potter's (the owner, 2026-11-30; the smithy makes
/// its own) - a tool for every place makes the work WORKSHOP_TOOL_BOOST
/// faster.
pub const WORKSHOP_TOOL_BOOST: f32 = 0.15;
/// A tool wears out after TOOL_LIFE days of a worker's work (16 till
/// 2026-12-02, the owner's) where it makes the work TOOL_LIFE_BOOST faster;
/// where it does more it wears out as much faster (the owner, 2026-12-02:
/// "because mines are 30% they will consume the tool 2x faster"): 12 days
/// at a forester's or workshop (15%), 6 at a mine (30%), 3.6 on a farm (50%).
pub const TOOL_LIFE: u32 = 12;
pub const TOOL_LIFE_BOOST: f32 = 0.15;
/// At a mine or quarry a tool for every place makes the digging
/// MINE_TOOL_BOOST faster (the owner, 2026-12-02: TOOL_BOOST before).
pub const MINE_TOOL_BOOST: f32 = 0.3;
pub const TOOLS_PER_JOB: u32 = 2;
pub const TOOL_HAUL_WEIGHT: f32 = 2.0;
/// A hauler's load into a workshop that is not out of it weighs this much
/// of its size: the workshop's own workers fetch for it too (the owner,
/// 2026-11-23).
pub const FILL_HAUL_WEIGHT: f32 = 0.5;
pub const SMITHY_MIN_IRON: u32 = 10;
/// Villagers put a smithy by a store that takes tools and iron, where the
/// most places of work that use tools (at farms, foresters and mines) with
/// no smithy within SMITHY_GATHER of them stand within SMITHY_GATHER of it;
/// never within SMITHY_SPACING of another smithy, built or a site; and
/// after the first only where SMITHY_PLACES such places stand together (the
/// owner, 2026-11-23: where the tools are wanted, and spread out - a smithy
/// forges for some 400 hands, so more of them only shorten the carry).
pub const SMITHY_GATHER: f32 = 400.0;
pub const SMITHY_SPACING: f32 = 400.0;
pub const SMITHY_PLACES: u32 = 12;
/// A weaponsmith goes by a swordsmen's garrison and an arrowsmith by an
/// archery range with none of its kind within SMITH_NEAR; an arrowsmith
/// then by a tower, ballista or arrow supply with none within
/// SMITH_NEAR_WALL (the owner, 2026-11-23).
pub const SMITH_NEAR: f32 = 200.0;
pub const SMITH_NEAR_WALL: f32 = 300.0;
pub const COAL_MINE_PEOPLE: usize = 40;
pub const IRON_MINE_PEOPLE: usize = 40;
/// Villagers set up a charcoal burner at the forest's edge from
/// CHARCOAL_PEOPLE people, while the stores hold less coal than COAL_PER_HEARTH
/// for every hearth and there is wood to spare: one more for every
/// PEOPLE_PER_CHARCOAL.
pub const CHARCOAL_PEOPLE: usize = 20;
pub const COAL_PER_HEARTH: u32 = 4;
pub const PEOPLE_PER_CHARCOAL: usize = 80;
/// Villagers open a mine on a node within MINE_SEARCH of the town hall -
/// iron, which is scarce, within IRON_SEARCH.
pub const MINE_SEARCH: f32 = 900.0;
pub const IRON_SEARCH: f32 = 1600.0;
/// Villagers put a smelter midway between an iron mine and a coal mine on
/// its bank within SMELTER_COAL_NEAR of it; with none that near, beside the
/// iron mine (the owner, 2026-11-22).
pub const SMELTER_COAL_NEAR: f32 = 300.0;

// --- Guards and evenings -------------------------------------------------------
/// No town guards (the owner, 2026-12-09: "drop guards, they are not needed
/// in the current game"): the town hall hires none (`Game::guards_wanted`).
/// Till then it kept one for every 25 people, one to twelve, on day and night
/// shifts, walking the streets and manning the towers.
/// Villagers raise two garrisons (a swordsmen's and a bowmen's before
/// 2026-11-26) from GARRISON_PEOPLE people, the workshops that arm them once
/// a garrison wants kit, and an
/// armory from ARMORY_PEOPLE. Walls, towers and arrow supplies are the
/// player's alone.
pub const GARRISON_PEOPLE: usize = 60;
pub const ARMORY_PEOPLE: usize = 100;

// --- Fortifications ---------------------------------------------------------
/// A moat is MOAT_DEPTH across, dug MOAT_GAP out from the face of the wall
/// it follows (or drawn freely, as a wall is: `sim::wall`). (15 since
/// 2026-11-30, the owner: "50% thicker"; 10 before - a moat dug before
/// keeps its width.)
pub const MOAT_DEPTH: f32 = 15.0;
pub const MOAT_GAP: f32 = 2.0;
/// Walls as lines (`sim::wall`): a stone wall WALL_WIDTH across - its faces
/// WALL_FACE deep, a walkway between - along a curve through
/// the point it is bent by, cut into sections about WALL_SECTION long, each
/// a building of its own. An end meeting rock or water within
/// WALL_GROUND_SNAP is carried on into it and WALL_OVERLAP further, filling
/// the pocket between; an end within WALL_SNAP of another wall's joins it. A
/// wall may be any length and bent as tight as drawn (since 2026-11-25, the
/// owner's: any layout); bent tighter than WALL_MIN_RADIUS its band may
/// have gaps at the bend. Where a road crosses it a gatehouse is set in,
/// GATEHOUSE_LEN along it; crossings within GATEHOUSE_MERGE are one.
pub const WALL_WIDTH: f32 = 16.0;
/// Traps (the owner, 2026-12-04; `sim::trap`, traps-plan.md). Stakes: a band
/// as deep as a moat, STAKES_GAP out from a wall's face when laid along it -
/// outside a moat, and beyond a bloated one's burst (BLOAT_REACH). Each
/// section (WALL_SECTION long) takes STAKES_WOOD and lasts STAKES_WOUNDS
/// wounds given; a giant tramples STAKES_TRAMPLE wounds' worth.
pub const STAKES_GAP: f32 = 24.0;
pub const STAKES_WOOD: u32 = 5;
pub const STAKES_WOUNDS: u32 = 20;
pub const STAKES_TRAMPLE: u32 = 5;
/// A powder mine is looked at every MINE_LOOK ticks, and goes off with
/// CANNON_WORTH of the dead within CANNON_BLAST, as a fire shell does there -
/// or with another mine gone off within CANNON_BLAST, a look later.
pub const MINE_LOOK: u64 = 5;
pub const WALL_FACE: f32 = 2.0;
pub const WALL_SECTION: f32 = 32.0;
pub const WALL_GROUND_SNAP: i32 = 24;
pub const WALL_OVERLAP: f32 = 6.0;
pub const WALL_SNAP: f32 = 12.0;
/// In wall mode the cursor snaps to a remembered end of a wall within
/// WALL_NODE_SNAP (or four screen pixels, zoomed out).
pub const WALL_NODE_SNAP: f32 = 12.0;
/// A wall may cross water up to WALL_WATER_SPAN wide - a river, as far as
/// the longest bridge spans - standing in it; wider water and the sea not.
pub const WALL_WATER_SPAN: f32 = 60.0;
pub const WALL_MIN_RADIUS: f32 = 12.0;
/// A wall drawn through several points is one wall (`wall::path`, the owner,
/// 2026-12-07): straight between them, each point rounded - the bend starts
/// up to WALL_ROUND before it and ends as far after. Where it turns by more
/// than 60 degrees (the cosine of the turn under WALL_TURRET_COS), or the
/// rounding would be tighter than WALL_MIN_RADIUS, the wall keeps its corner
/// at the point and a round stone turret TURRET_R in radius stands on it -
/// of the wall, for the look and the shut corner, with no crew.
pub const WALL_ROUND: f32 = 40.0;
pub const WALL_TURRET_COS: f32 = 0.5;
pub const TURRET_R: f32 = 11.0;
pub const GATEHOUSE_LEN: f32 = 24.0;
/// A gatehouse's corner stones: a square GATE_CORNER px a side at each of
/// its corners, standing half of it proud of its sides, as a tower's
/// bastions do (the owner, 2026-11-30: "add corner stones or protruding
/// corners like the tower has but only at the gate house corners").
pub const GATE_CORNER: f32 = 6.0;
pub const GATEHOUSE_MERGE: f32 = 48.0;
/// A wooden tower, as big as a house, has places on top for TOWER_ARCHERS,
/// and keeps arrows for them five times over (TOWER_ARROWS sheaves). The
/// town guards on duty man the towers, shooting with the tower's own bows
/// TOWER_REACH times as far as from the ground (1.5 until 2026-11-24, the
/// owner: 30% further). A bowman standing on a wall
/// shoots WALL_REACH times as far. Ten to a tower since 2026-11-25 (the
/// owner's; four before).
pub const TOWER_ARCHERS: usize = 10;
/// The stone a tower and a ballista are built of, besides their wood (the
/// owner, 2026-11-30: of stone, so they do not burn), as it is.
pub const TOWER_STONE: u32 = 40;
/// And a tower's iron ingots (the owner, 2026-12-01: "Tower can cost 10
/// iron ingots also"), as it is; a ballista none.
pub const TOWER_IRON: u32 = 10;
/// What a forester and a stone quarry cost in wood, a coal mine in stone
/// and an iron mine in bricks besides their wood (the owner, 2026-11-30:
/// the iron mine's bricks "just to slow it down"), as they are: not raised
/// by COST_RAISE. (20 wood each before, 26 raised; the mines nothing else.)
pub const FORESTER_WOOD: u32 = 25;
pub const QUARRY_WOOD: u32 = 40;
pub const MINE_STONE: u32 = 40;
pub const IRON_MINE_BRICKS: u32 = 10;
/// An iron mine's stone and a smithy's (the owner, 2026-12-01: "iron mine can
/// cost also 40 stone. smithy can const 20 stone also"), as they are.
pub const IRON_MINE_STONE: u32 = 40;
pub const SMITH_STONE: u32 = 20;
/// A building the player pulls down (the owner, 2026-12-01: "On deletion of
/// a building place the material on the ground for it, in its center.
/// return 75% of the building cost/value, all storage materials are kept
/// and placed on the grounds"): SALVAGE_QUARTERS quarters of what it was
/// built of, rounded - of a site, of what was built in - and every good it
/// held, whole, lie in a stack at its middle (`Game::salvage`), within
/// STACK_MERGE of another one, in that. A stack is STACK_R across its
/// middle: a site over one goes up only once it is carried off.
pub const SALVAGE_QUARTERS: u32 = 3;
pub const STACK_MERGE: f32 = 6.0;
pub const STACK_R: f32 = 4.0;
pub const TOWER_ARROWS: u32 = 5 * TOWER_ARCHERS as u32 * ARROWS_CARRIED / ARROW_SHEAF;
pub const TOWER_REACH: f32 = 1.95;
/// A tower trains with its own crew (the owner, 2026-11-30; whoever was up
/// on it till 2026-12-01): each of its crew holds a tenth of it, and after
/// TOWER_TRAIN_TICKS (a year) a full crew of TOWER_ARCHERS has the arrows
/// shot from it hit TRAIN_MOST harder, as a soldier's after TRAIN_DAYS at a
/// training ground; a crew of n at most n tenths of that, in step. Crew let
/// go take their share with them, an empty tower has none, and new crew
/// come untrained (the owner, 2026-12-01: "if 1 stay max training will be
/// 10% if it was 100% when fully staffed"). Guards, villagers and bowmen
/// posted by it shoot from it with its training but add none. A trained
/// soldier on it shoots with the better of the two.
pub const TOWER_TRAIN_TICKS: u32 = YEAR_TICKS;
/// A tower with no crew of its own is manned by bowmen of a company posted
/// within TOWER_NEAR of it.
pub const TOWER_NEAR: f32 = 60.0;
pub const WALL_REACH: f32 = 1.25;
/// Wall stairs (`Kind::Rampart`; the owner, 2026-12-07): the way up to a
/// wall's walkway, each set there by the player - a wall is laid with
/// none. A flight of stone steps lying along the wall's inner face,
/// FLIGHT_LEN along it and FLIGHT_DEPTH out from it, WALL_STAIRS_STONE to
/// build, as it is (no `COST_RAISE`). A soldier climbs them at STAIR_PACE
/// of their pace. On the walkway a company stands in files WALL_FILE apart
/// along it, the front line on the outer half.
pub const FLIGHT_LEN: f32 = 14.0;
pub const FLIGHT_DEPTH: f32 = 5.0;
pub const WALL_STAIRS_STONE: u32 = 5;
/// How far before a flight's lowest step its foot is, on the ground - and
/// STAIR_FOOT out from the wall's face, as every stair's: clear of the
/// cells of the walking grid that the wall and the steps shut.
pub const FLIGHT_FOOT: f32 = 3.0;
pub const STAIR_FOOT: f32 = 8.0;
pub const STAIR_PACE: f32 = 0.5;
/// The timber stairs of a save from before 2026-12-07 - those a wall was
/// laid with, one each side of a gatehouse, near each end and every 96 px
/// between, and the ramparts of 10 wood set between them: STAIR_WIDTH
/// along the wall, sticking STAIR_DEPTH straight out from it. They stand
/// and are climbed as they were.
pub const STAIR_WIDTH: f32 = 6.0;
pub const STAIR_DEPTH: f32 = 6.0;
pub const WALL_FILE: f32 = 4.0;
/// Of an evening people wander over to a neighbouring fire, alehouse or market
/// within STROLL_REACH pixels: a chance of one in STROLL_ODDS each second.
pub const STROLL_ODDS: u32 = 30;
pub const STROLL_REACH: f32 = 260.0;

// --- Stores ----------------------------------------------------------------
/// How many kinds of goods there are (see `sim::npc::Cargo`).
pub const GOODS: usize = 46;
/// A barn (`Kind::Warehouse`) holds BARN_HOLDS items in all, one to an
/// item, of what it keeps (`barn_takes`: food and its makings; carts aside:
/// CART_SLOTS) (the owner, 2026-11-21: until then a limit for each good - 600 forage, 200 wood, 100
/// stone, ... - all at once, 5,066 in all; and 2026-11-22: only food, "to
/// make it distinct from the yard" - until then every good).
pub const BARN_HOLDS: u32 = 1000;
/// A storage yard holds YARD_HOLDS items in all, one to an item, shared by
/// whatever it keeps: anything a barn does not (`yard_takes`) - carts
/// aside, in CART_SLOTS of their own (the owner, 2026-11-21: until then each good
/// had room of its own in squares of space, a log 4, coal 2, a cart 20 - and
/// the yard's capacity read 15,320).
pub const YARD_HOLDS: u32 = 600;
/// The carts a yard or a barn keeps besides, outside its total (hand carts,
/// horse carts): the loose hand carts any hauler fetching there takes, and
/// newcomers' wagons. A large yard, a barn, a yard.
pub const CART_SLOTS: [(u32, u32); 3] = [(2, 1), (4, 2), (1, 0)];
/// Its squares, for the eye: wood, stone, coal and ore in whole squares of
/// their own, everything else in crates in the squares left
/// (`render::world`), YARD_HOLDS / YARD_SQUARES to a square. (A yard, half a
/// large yard, has half of them: the owner, 2026-12-03.)
pub const YARD_SQUARES: usize = 6;
/// A workplace this far beyond the town, with no home within REMOTE_HOME_NEAR,
/// gets a house built beside it for its people.
pub const REMOTE_HOME: f32 = 200.0;
pub const REMOTE_HOME_NEAR: f32 = 120.0;
/// A hand cart or a horse cart.
pub const fn is_cart(cargo: usize) -> bool {
    cargo == crate::sim::npc::Cargo::Carts as usize || cargo == crate::sim::npc::Cargo::HorseCarts as usize
}

/// What a barn keeps in its total: what is eaten and drunk, what that is
/// made of, the barrels it is kept in, and hay.
pub const fn barn_takes(cargo: usize) -> bool {
    use crate::sim::npc::Cargo::*;
    matches!(crate::sim::npc::Cargo::ALL[cargo], Food | Meat | Fish | Bread | Potatoes | Grain | Flour | Honey | Ale | Hay | Barrels)
}

/// What a yard keeps in its total: whatever a barn does not - carts aside
/// (which have CART_SLOTS of their own).
pub const fn yard_takes(cargo: usize) -> bool {
    !barn_takes(cargo) && !is_cart(cargo)
}

/// Goods drawn in whole squares of a yard to themselves: wood, stone,
/// coal, iron ore. (By name: as `[1, 2, 3, 33]` it had leather in iron
/// ore's place, found 2026-11-21.)
pub const YARD_BULKY: [usize; 4] = {
    use crate::sim::npc::Cargo::*;
    [Wood as usize, Stone as usize, Coal as usize, IronOre as usize]
};

/// The armory keeps only arms and armour, and plenty of them, a figure to
/// each of `Cargo::ARMS` in its order (until 2026-12-03 one too many, left
/// from the spears: wooden arrows had 200, bolts 600). An arrow supply
/// keeps only arrows, a few sheaves where the bowmen will want them - its
/// ARROW_SUPPLY_STORE sheaves (600 arrows) shared by the iron-headed and
/// the wooden (`Building::room`).
pub const ARMORY_STORE: [u32; crate::sim::npc::Cargo::ARMS.len()] = [200, 600, 200, 200, 200, 200, 600, 100, 200, 200, 60];
pub const ARROW_SUPPLY_STORE: u32 = 30;
/// The debug tools (F8, `sim::debug`): an arrow supply placed with instant
/// build on is filled with arrows, and INSTANT_BOLTS bolts are set down in
/// it too - twenty ballistas' stores. And the most a wave spawned by hand
/// may bring, all kinds together.
pub const INSTANT_BOLTS: u32 = 20 * BALLISTA_BOLTS;
pub const WAVE_BY_HAND_MOST: u32 = 20_000;
/// Loose stones (the stone map, `world::Stone`, since 2026-11-26): one to a
/// STONE_STEP square at most, where a field of them lies; STONES_UNDER_TREES
/// as many under the trees as on the same ground in the open. Each gives 1
/// to STONE_MOST stone by its size, mined whole in one trip - STONE_UNIT_TICKS
/// a unit (four pixels picked up at 38 ticks each before) - and carried in.
/// While the stores hold under STONE_KEEP, idle hands mine stones before any
/// other odd job (the owner, 2026-11-26: "always try to keep 20").
pub const STONE_STEP: usize = 14;
pub const STONES_UNDER_TREES: f32 = 1.0 / 3.0;
pub const STONE_MOST: u8 = 5;
pub const STONE_CARRY: u8 = STONE_MOST;
pub const STONE_UNIT_TICKS: u32 = 150;
pub const STONE_KEEP: u32 = 20;
/// A fire pit's cost: stone, no wood (the owner, 2026-11-27).
pub const FIRE_PIT_STONE: u32 = 5;
/// No more than this many out for loose stones at once as an odd job, under
/// STONE_KEEP or not (the owner, 2026-11-27: not everyone at the start).
pub const STONE_HANDS: u32 = 3;
/// Villagers found another warehouse while there is room for less than this
/// many days of food per head.
pub const STORE_FOOD_DAYS: u32 = 22;
/// ... or when a farm, a lodge, a mine or a workshop stands further than this
/// from any store: stores belong where the goods come from.
pub const STORE_REACH: f32 = 240.0;
/// Where villagers put a town building (`Game::found_in_town`): so many
/// points for every pixel nearer the town hall (PULL_TOWN) and the nearest
/// of its own kind (PULL_KIN), weighed with how busy the ground is (a
/// well-used path counts a few thousand); no further than PULL_FAR counts.
pub const PULL_TOWN: f32 = 10.0;
pub const PULL_KIN: f32 = 20.0;
pub const PULL_FAR: f32 = 400.0;
/// A workshop keeps what it makes (an apiary its honey, a mine what it digs:
/// MINE_YARD_SLOTS of them) in MINE_SLOTS storage slots of SLOT_UNITS each,
/// until someone carries it to a store, one slot's worth at a time.
pub const MINE_SLOTS: u8 = 3;
pub const SLOT_UNITS: u8 = 5;
/// A mine's own yard (the owner, 2026-11-24): MINE_YARD_SLOTS slots, one more
/// than other buildings', with its fourth miner (`Kind::jobs`) - it digs a
/// third more, and its yard fills no sooner than with three. (Drawn two by
/// two, `Pose::material`: a change here wants a new picture of the yard.)
pub const MINE_YARD_SLOTS: u8 = 4;

// --- Building --------------------------------------------------------------
/// After a search for somewhere to found a building finds nowhere, its
/// kind is left alone for SEEK_REST ticks - twice as long for every search
/// in a row that found nowhere, doubled at most SEEK_DOUBLINGS times: 200,
/// 400, 800, then 1,600 ticks (a little over five hours of the game's day)
/// between tries. (The villagers look for sites every 100 ticks.)
pub const SEEK_REST: u64 = 200;
pub const SEEK_DOUBLINGS: u8 = 3;
/// The player marks sites; villagers do the building. Left to themselves they
/// also found what they lack, but never more than MAX_OPEN_SITES sites at
/// once and one more for every SITES_PEOPLE people, so what has been started
/// (the player's sites included) is finished first. Houses: HOUSE_SITES_LEAST
/// sites at a time, or one for every HOMELESS_PER_HOUSE_SITE homeless if
/// more; and they are built ahead, for HOUSE_BEDS_AHEAD grown-ups besides the
/// homeless and those on the road - about a day's newcomers (the owner,
/// 2026-11-26: faster houses; 2 sites, one per 4 homeless, and none ahead
/// before).
pub const MAX_OPEN_SITES: usize = 8;
pub const SITES_PEOPLE: usize = 20;
pub const HOMELESS_PER_HOUSE_SITE: usize = 2;
pub const HOUSE_SITES_LEAST: usize = 4;
pub const HOUSE_BEDS_AHEAD: usize = 10;
/// A site nobody has begun this many days after it was marked counts as
/// eight times as near to those looking for one (`Game::claim_errand`).
pub const SITE_WAIT_DAYS: u32 = 1;
/// For this many days after the town hall is marked the villagers build only
/// what the player marks, so there is time to lay the village out.
pub const GRACE_DAYS: u32 = 2;
/// Villagers found another farm when there are more than this many of them per farm.
pub const PEOPLE_PER_FARM: usize = 40;
/// Farm sites open at once while the food will not last to the harvest (one otherwise).
pub const FARM_SITES_SHORT: usize = 2;
/// A farm that is sowing or reaping takes this many hands more than its jobs.
pub const FARM_HELPERS: u8 = 4;
/// A farm with forest to fell for its field - clearing, or sowing with
/// trees where the field is to go - takes this many hands more than its
/// jobs instead (the owner, 2026-11-28).
pub const FARM_CLEARERS: u8 = 8;
/// A forester fells first on the land of a farm short of room for a full
/// field, if its barn is within this of the hut (the owner, 2026-11-28).
pub const FARM_FELL_REACH: f32 = 400.0;
/// A farm hand this near the barn's door goes to a tree by a planned way,
/// round the barn, not straight at it (`Game::work`).
pub const BARN_DOOR_NEAR: f32 = 24.0;
/// The most cells a farmer's search for a way round a building in the way
/// out in the field looks at (`Game::way_round`): a way round anything
/// near, not across the town.
pub const FARM_ROUND_CELLS: usize = 2_000;
/// Villagers founding a farm take open land first (the owner, 2026-11-28):
/// of the places they look at, a field's soil under trees counts for only
/// 1 - FARM_FOREST_SHY of what it is worth. (By soil alone before: most
/// farms stood in thick forest, a third of the field sown after two springs.)
pub const FARM_FOREST_SHY: f32 = 0.75;
/// And land that is green in the farm aura (the owner, 2026-11-29: "at
/// least half their area directly around the farm building ... the more the
/// green directly around the farm building the better"): a farm of the
/// villagers' own stands where FARM_GREEN of the ground directly round the
/// barn is lush (`Potential::green`), the greenest of the FARM_LOOKS places
/// they look at; only when the wild feeds no one either do they take
/// poorer land (`Game::found`). Six tenths, as the land lies before the
/// farm is marked: the barn, its yard and the farmhouse then take up to a
/// sixth of that ground, and half and more of it is still green. (By the
/// field's worth alone before: a field all dry grass passed, and of 21
/// farms in four towns 5 had less than half green.)
pub const FARM_GREEN: f32 = 0.6;
/// Soil of this fertility or more is green in the farm aura (lush grass);
/// under it yellow, and under 60 red.
pub const SOIL_GREEN: u32 = 90;
pub const FARM_LOOKS: u32 = 16;
/// Houses are founded in blocks of two rows back to back (the owner,
/// 2026-11-23): the next plot along a row is this far on from the last
/// house (wall to wall, one pixel apart; two until 2026-11-23), the next
/// block across the street this far over, door facing door. Wider homes add
/// their extra width.
pub const ROW_PLOT: f32 = 22.0;
/// Nothing the villagers mark out stands on the lane this many pixels deep
/// before another building's door (`blocks_a_door`, the owner, 2026-11-23).
pub const DOOR_LANE: u32 = 6;
/// A forester's hut, forager's, hunter's lodge, charcoal burner's, hay
/// cutter's or sheep or pig farm the villagers found stands at least this
/// far from every home (`found_lodge`, the owner, 2026-11-23: one went up
/// beside a house in the town).
pub const LODGE_FROM_HOMES: f32 = 48.0;
/// Out of the town, a lodge the villagers found (`found_lodge`) goes in
/// with the other trades out there - another lodge, a mine, a store - while
/// one stands within HAMLET_REACH of a spot with forest enough: worth as
/// much as HAMLET_WORTH more of its ring wooded, and set in tight beside it
/// (the owner's town, 2026-12-01: its foragers, hunters and stores out on
/// the roads stood in little hamlets, 11 px from the next building in the
/// mean; the villagers' lodges stood alone, 29 px).
pub const HAMLET_REACH: f32 = 90.0;
/// A store the villagers found stands against a neighbour (`snug`) where
/// any spot they look at lets it: one with nothing near enough to stand
/// against counts STORE_ALONE less (more than any path's traffic), so it is
/// put out on its own only when no spot looked at has a neighbour.
pub const STORE_ALONE: f32 = 50_000.0;
pub const HAMLET_WORTH: f32 = 0.25;
pub const ROW_STREET: f32 = 34.0;
/// A block's row holds at most ROW_LENGTH cottages (TOWN_ROW_LENGTH town
/// houses); then a gap of ROW_GAP is left for a cross street before the next
/// block begins.
pub const ROW_LENGTH: usize = 6;
pub const TOWN_ROW_LENGTH: usize = 3;
/// The player's house snaps into a plot in a row when the cursor is this close to it.
pub const SNAP_REACH: f32 = 20.0;
pub const ROW_GAP: f32 = 24.0;
/// How much a plot that continues or faces a row counts for, and each house
/// within NEIGHBOURHOOD pixels of it, against foot traffic close by (the
/// summed wear of 81 points around it, at most about 20000): a plot in a row
/// among other houses beats any plot on its own.
pub const ROW_WORTH: f32 = 30000.0;
/// And this much more for a plot back to back with a row, the block's
/// other row (2026-11-24: plots across a street, by its trodden ground,
/// won, and of some thirty houses as few as two stood back to back).
pub const BACK_WORTH: f32 = 8000.0;
pub const NEIGHBOURHOOD: f32 = 40.0;
pub const NEIGHBOUR_WORTH: f32 = 2000.0;
/// A fire pit is founded for homes with none within this many pixels: one
/// for every eight houses or so. Each is a neighbourhood's own meeting place,
/// and the paths between them are the town's cross streets.
pub const FIRE_REACH: f32 = 110.0;
/// But no more than one fire pit for every PEOPLE_PER_FIRE villagers (at least one).
pub const PEOPLE_PER_FIRE: usize = 50;
/// Newcomers stop arriving while this many people have no roof.
pub const MAX_HOMELESS: usize = 8;

// --- Life ------------------------------------------------------------------
/// In summer and autumn the kitchen garden behind every lived-in house gives
/// a unit of food every this many days.
pub const GARDEN_DAYS: u32 = 2;
/// Children play in gangs: those whose homes lie in the same GANG_PATCH-pixel
/// square split into GANGS gangs (about six each in a full patch), and a
/// gang's meeting point moves on every GANG_TICKS.
pub const GANG_PATCH: f32 = 64.0;
pub const GANGS: u32 = 2;
pub const GANG_TICKS: u64 = 240;
/// A gang keeps to one game for PLAY_SPELL of its moves. At most SNOWMEN
/// snowmen stand at once.
pub const PLAY_SPELL: u64 = 3;
/// Kites go up only over a meadow - open grass or stubble KITE_MEADOW
/// pixels across, with no trees, buildings, fences, crops, roads, water or
/// ruins - within KITE_REACH of the gang's meeting point; on a windy autumn day
/// KITE_GANGS gangs in a hundred take them up, and half of each holds one.
pub const KITE_REACH: f32 = 160.0;
pub const KITE_MEADOW: f32 = 40.0;
pub const KITE_GANGS: u32 = 10;
/// How far from the meadow's middle each child stands with its kite (either
/// way); a child flies it while the ground round it is open out to
/// KITE_CLEAR, which keeps that disc inside the meadow wherever it stands.
pub const KITE_SPREAD: f32 = 4.0;
pub const KITE_CLEAR: f32 = KITE_MEADOW / 2.0 - 1.5 * KITE_SPREAD;
pub const SNOWMEN: usize = 40;
/// What the village remembers: bones and blood lie REMAINS_DAYS where
/// someone fell, and a burned building's shell stands RUIN_DAYS.
pub const REMAINS_DAYS: u32 = 4;
/// The fallen dead (the enemy) lie BONES_TICKS - a day - and are gone by
/// themselves, and the town's own dead too since 2026-12-02 (the owner:
/// the graveyard "does not rely carry a purpose any more"): nobody carts them off (a play tester, 2026-11-29: "Stop
/// cleaning up enemy skeletons, make them disapear after 24h, make the
/// ground black, darker"; the owner: the mass grave goes - siege-plan.md,
/// C). Where one fell the ground is stained dark, a square of STAIN_SQUARE
/// px at a time, fading over STAIN_DAYS.
pub const BONES_TICKS: u64 = DAY_TICKS as u64;
pub const STAIN_DAYS: u32 = 8;
pub const STAIN_SQUARE: f32 = 16.0;
pub const RUIN_DAYS: u32 = 16;
/// Lightning: in LIGHTNING_ODDS of thunderstorms - about one a year - it strikes
/// once, somewhere within LIGHTNING_REACH of the town hall, hitting whatever
/// building or tree stands within LIGHTNING_PULL of there.
pub const LIGHTNING_ODDS: f32 = 0.45;
pub const LIGHTNING_REACH: f32 = 800.0;
pub const LIGHTNING_PULL: f32 = 30.0;
/// A forest fire burns out to a radius of WILDFIRE_REACH (pixels, the least
/// and the most), WILDFIRE_PACE pixels a tick, taking a step every
/// WILDFIRE_STEP ticks; its scorch fades after SCORCH_DAYS.
pub const WILDFIRE_REACH: (f32, f32) = (12.0, 28.0);
pub const WILDFIRE_PACE: f32 = 0.04;
pub const WILDFIRE_STEP: u64 = 20;
pub const SCORCH_DAYS: u32 = 16;
/// A bucket line runs from water within FIRE_WATER_REACH of the burning
/// building, a villager every BUCKET_SPACING pixels, FIRE_CREW at most,
/// called from within FIRE_CALL. The fire is out once QUENCH_WORK ticks of
/// work per pixel of the building's radius have gone into it - more the
/// further the water.
pub const FIRE_WATER_REACH: f32 = 250.0;
pub const BUCKET_SPACING: f32 = 6.0;
pub const FIRE_CREW: usize = 12;
pub const FIRE_CALL: f32 = 200.0;
pub const QUENCH_WORK: u32 = 400;
/// A fire brigade keeps one fire wagon, for a building that burns anywhere
/// - the nearest brigade with its wagon home goes, however far (the owner,
/// 2026-11-30; only within BRIGADE_REACH till then; see BRIGADE_CREW for
/// who answers): no bucket line, no water near needed. Drawn up
/// BRIGADE_STAND px from the building, its pump throws as much water as
/// BRIGADE_PUMP hands in a line with the water beside them. The villagers
/// found one in a town of BRIGADE_PEOPLE, where BRIGADE_HOUSES houses or
/// more stand further than BRIGADE_REACH from every brigade.
pub const BRIGADE_REACH: f32 = 400.0;

/// The build area of the town hall or a town planner with its slider at
/// 100% (1,600 px until 2026-11-24, as far as the villagers go for an iron
/// mine, IRON_SEARCH; then 1,000, the owner's). The villagers mark out
/// nothing of their own outside every such area (`Game::planner_at`).
pub const PLAN_REACH: f32 = 1000.0;
/// The furthest walk from a town planner to a spot the villagers mark out
/// of their own accord, in its build area's radii: 1.5, three quarters of
/// the area across (the owner, 2026-11-30: a site round a lake's far
/// side had its workers walk a whole day; round a bend of water still
/// goes). Along the way the villagers walk, the planner's flow field
/// (`Game::walk_within`).
pub const PLAN_WALK: f32 = 1.5;
pub const BRIGADE_STAND: f32 = 8.0;
pub const BRIGADE_PUMP: u32 = 12;
/// Its fire wagon (the owner, 2026-11-24): the brigade keeps it with
/// BRIGADE_HORSES horse to draw it, led in from a horse farm and fed hay
/// as a mine's cart horse (none yet: the wagon is pulled by hand). When a
/// building burns, the BRIGADE_CREW grown villagers nearest the brigade,
/// wherever they are - at work, at home asleep, on an
/// errand - run there, at FIRE_RUN times their pace; the first there drives
/// the wagon to the fire, the rest go on to it. Each of them at the wagon
/// throws water from it besides its pump: the more come, the sooner the
/// fire is out. Its water never runs out.
pub const BRIGADE_HORSES: u32 = 1;
pub const BRIGADE_CREW: usize = 15;
/// Anyone answering a fire runs: their pace times FIRE_RUN.
pub const FIRE_RUN: f32 = 1.5;
pub const BRIGADE_PEOPLE: usize = 100;
pub const BRIGADE_HOUSES: usize = 6;
/// Days of childhood (24, three seasons, since 2026-11-30, the owner's;
/// a year, 32, till then): children do not work.
pub const CHILD_DAYS: i32 = 24;
/// Villagers die of old age somewhere between these ages, in days (6-8
/// years since 2026-11-30, the owner's; 5-7 till then).
pub const LIFE_DAYS: (u32, u32) = (6 * YEAR_DAYS, 8 * YEAR_DAYS);
/// Chance per day that a house with two adults, a free bed and a fed village
/// has a child, by season: spring, summer, autumn, winter.
/// (Half as much again since 2026-12-03: what the happy houses had, and
/// nearly all were.)
pub const BIRTH_CHANCE: [f32; 4] = [0.075, 0.039, 0.0165, 0.006];
/// Cold builds up each winter night: fast without a home, slowly in a home
/// with no fuel. A warm night clears it. At COLD_LIMIT a grown villager
/// freezes to death; children and the very old at COLD_LIMIT_FRAIL, so a
/// winter without fuel takes the weakest rather than everyone.
pub const COLD_HOMELESS: u8 = 3;
pub const COLD_UNHEATED: u8 = 1;
pub const COLD_LIMIT: u8 = 10;
pub const COLD_LIMIT_FRAIL: u8 = 5;
/// The last days of a life count as old age.
pub const FRAIL_DAYS: i32 = 24;
/// Heat a lived-in house needs each day, by season: nothing in spring and
/// summer, a log's worth in autumn, two in winter. A log gives one unit of
/// heat, a lump of coal COAL_HEAT - so a house burns coal before wood. Fire
/// pits burn FIRE_LOGS a day. A house - a cottage or a town house - burns
/// HOUSE_HEAT_PERCENT of it (since 2026-11-25, the owner: 25% more), the
/// part of a log made up over the days (`sim::house_heat`); the town hall
/// the plain figure. Under shingles it burns 15% less than under thatch,
/// under tiles 30% (ROOF_FUEL, percent by tier; the owner, 2026-12-03).
pub const HEAT_BY_SEASON: [u32; 4] = [0, 0, 1, 2];
pub const HOUSE_HEAT_PERCENT: u32 = 125;
pub const ROOF_FUEL: [u32; 3] = [100, 85, 70];
/// A house keeps its own fuel, up to HOUSE_FUEL units of heat - autumn and
/// winter's worth (24 before the 25% more) - and burns only that. From summer on, while there is room
/// for a load, its grown-ups (and children past half their childhood) carry
/// a load home from a store of an evening: coal if there is any, else wood.
pub const HOUSE_FUEL: u8 = 30;
/// A home keeps a pantry of PANTRY_DAYS meals for each of its beds. Its
/// people eat supper from it at home while it has food; and when it has room
/// for half its fill, and the stores hold more than PANTRY_DAYS meals for
/// every villager, one of them carries a load home from a store of an
/// evening, after supper.
pub const PANTRY_DAYS: u32 = 2;
/// A lump of coal heats as long as two logs (the owner, 2026-12-03; three before).
pub const COAL_HEAT: u32 = 2;
pub const FIRE_LOGS: [u32; 4] = [1, 1, 2, 2];
/// Walking speed in deep snow (off the trodden paths), relative to normal.
pub const SNOW_PACE: f32 = 0.7;
/// How eagerly newcomers arrive, by season.
/// (Winter the same since 2026-11-26, the owner: "even winter the same
/// stream every day"; a third before.)
pub const IMMIGRATION_BY_SEASON: [f32; 4] = [1.0, 1.0, 1.0, 1.0];

// --- Farms -----------------------------------------------------------------
/// Every chunk with crops gets a growth turn once per this many ticks.
pub const GROW_TICKS: u32 = 600;
/// Fields grow onto open grass before forest: a forested pixel counts as
/// FIELD_FOREST_DETOUR pixels further from the farm - except within
/// FIELD_CLEAR_NEAR of it, where the trees are cleared first so the farmers
/// are not walking around them.
pub const FIELD_FOREST_DETOUR: f32 = 40.0;
pub const FIELD_CLEAR_NEAR: f32 = 24.0;
/// In its down time a farm's own hands fell the trees and gather the loose
/// stones within its field (`Task::Tidy`, the owner, 2026-11-30): those
/// with its crops or stubble within TIDY_REACH px in six of the eight ways
/// round.
pub const TIDY_REACH: i32 = 6;
/// Most pixels one farm sows per year, and how far from the barn it reaches.
/// A farm's land is what lies nearer its barn than any other; with
/// neighbours within FIELD_RADIUS it reaches further, up to FIELD_RADIUS_MAX,
/// so that farms side by side each still sow a full field.
/// (A fifth more land since 2026-11-27, the owner: "increase farm size of
/// farm land with 20%" - 6000, 72 and 144 before; the reach a tenth more,
/// a fifth more ground.)
pub const FIELD_CAP: u32 = 7200;
pub const FIELD_RADIUS: i32 = 79;
pub const FIELD_RADIUS_MAX: i32 = 158;
/// The line between two farms' land, and between a farm's two crops, is not
/// a ruler's (the owner, 2026-12-06: "none straight lines close to straight
/// but it it is manual work not industry"): it wanders up to BORDER_BEND
/// world pixels to either side over a stretch of BORDER_WAVE or so
/// (`land::bent`). Four and a quarter bends must stay under a wave, or the
/// land could fold and a farm get an island in its neighbour's: the noise
/// climbs at most 1.5 a wave, so along any way a point is moved back less
/// than 3 x 1.42 bends a wave walked - less than it has walked.
pub const BORDER_BEND: f32 = 9.0;
pub const BORDER_WAVE: f32 = 40.0;
const _: () = assert!(4.25 * BORDER_BEND < BORDER_WAVE);
/// Hay for the horses: a farm mows the grass on its land in summer while the
/// stores hold less than HAY_DAYS of it per horse, at most MOW_DAY_PX pixels
/// a day, MOW_PX_PER_HAY of them making a unit; and every second unit of
/// wheat reaped gives one of straw. A hay cutter's mowers take
/// CUTTER_MOW_TICKS over a pixel, twice a farmer's SOW_TICKS: half the hay
/// (the owner, 2026-12-01: "half the production of hay by the hay cutter").
pub const HAY_DAYS: u32 = 8;
pub const MOW_DAY_PX: u32 = 600;
pub const MOW_PX_PER_HAY: u32 = 5;
pub const CUTTER_MOW_TICKS: u32 = 2 * SOW_TICKS;
/// Ticks of work per pixel sown / harvested, per farmer.
pub const SOW_TICKS: u32 = 6;
/// A sower not seen sowing for this many ticks gives the place up to another farmer.
pub const SOWER_STALE: u64 = 300;
/// Two farmers sow a farm's field, side by side along the rows.
pub const SOWERS: usize = 2;
/// The sower casts seed over a swath this many pixels wide: a pixel of each
/// furrow at every step.
pub const SWATH: i32 = 4;
pub const HARVEST_TICKS: u32 = 4;
/// A unit of crop for every HARVEST_PER_FOOD hundredths of a pixel of full
/// soil reaped. (4 px until 2026-11-25: cut by a fifth, the owner found too
/// much of everything late on; 5 px until 2026-11-28, then a fifth more crop,
/// the owner: "make farm produce 20% more".)
pub const HARVEST_PER_FOOD: u32 = 417;
/// Food a farmer carries before walking it to the town hall.
pub const CARRY_MAX: u8 = 10;

// --- Forest, game and stone ------------------------------------------------
/// Ticks to fell one tree, the wood it gives for each TREE_PIXELS of crown
/// brought down, and how much is carried before walking it to the hall.
/// (300 until 2026-11-25: cut by a fifth, the owner found too much of everything late on.)
pub const CHOP_TICKS: u32 = 375;
/// A forester's hut's foresters fell and chop up at FORESTER_PACE
/// (`Game::pace_of`; since 2026-11-25, the owner's: 30% slower).
pub const FORESTER_PACE: f32 = 0.7;
pub const WOOD_PER_TREE: u8 = 2;
pub const TREE_PIXELS: u32 = 41;
pub const WOOD_CARRY: u8 = 6;
/// Anyone with nothing else to do fells trees while the town holds less wood
/// than its target, and forages while there is less than FOOD_SHORT_DAYS of
/// food per head.
pub const FOOD_SHORT_DAYS: u32 = 10;
/// The town plan (dokumentation/town-plan-plan.md): for each group of goods
/// (food, wood, stone, metal, war) what the town aims to hold per villager -
/// for food the lean days' worth and six more; for war what the garrisons
/// want, not per head - times the group's focus, and never less than its
/// floor. A group's focus is its share of the plan against an even share,
/// within PLAN_FOCUS. The share of an industry's places wanted falls
/// from all at TARGET_SPREAD below the target, through half at it, to none
/// at TARGET_SPREAD above it; one worker stays on until the town holds
/// TARGET_KEEP times the target. Any other workplace lets its people go once
/// it has had nothing to do for a whole day.
pub const PLAN_PER_HEAD: [f32; 5] = [0.0, 4.0, 1.0, 0.5, 0.0];
pub const PLAN_FLOOR: [u32; 5] = [100, 200, 80, 30, 0];
pub const PLAN_FOCUS: (f32, f32) = (0.25, 3.0);
pub const TARGET_SPREAD: f32 = 0.5;
pub const TARGET_KEEP: f32 = 2.0;
/// Once a day the nearer worker takes over: two of a trade swap workplaces
/// when each walk gets at least SWAP_GAIN px shorter, and a free villager
/// living COMMUTE_GAIN px nearer a workplace than its furthest worker takes
/// that worker's place.
pub const SWAP_GAIN: f32 = 8.0;
pub const COMMUTE_GAIN: f32 = 60.0;
/// People move house too, when the walks to work get HOME_GAIN px shorter in
/// all (about a cottage's width): by day, every HOME_TICKS ticks one villager
/// in HOME_ROUND looks for a nearer home, so all of them in under seven hours.
pub const HOME_GAIN: f32 = 20.0;
pub const HOME_TICKS: u64 = 20;
pub const HOME_ROUND: u64 = 100;
/// A woodcutter's time is split between felling and planting: after each tree
/// felled, this long is spent setting a sapling on bare ground near by.
pub const PLANT_TICKS: u32 = 200;
/// A forester's hut fells for FELL_DAYS days, then plants for one: on that
/// day its foresters set PLANT_CLUSTER saplings round each spot felled
/// lately (since 2026-11-18; before, a sapling at every stump as it fell).
pub const FELL_DAYS: u32 = 2;
pub const PLANT_CLUSTER: u32 = 3;
/// From one spot a forester walks straight on to the next within this; a
/// spot further off it goes to by way of the hut.
pub const PLANT_HOP: f32 = 60.0;
/// Foresters, hunters, foragers and hay cutters who find nothing within
/// reach to work on are free hands for this long before they look again
/// (two hours): they stood at the door till 2026-11-28.
pub const BARE_TICKS: u64 = DAY_TICKS as u64 / 12;
/// Canopy pixels that make one unit of wood when land is cleared for a
/// building site or a field.
pub const CANOPY_PER_WOOD: u32 = 30;
/// A sapling takes this long to become a full-grown tree (the owner,
/// 2026-12-04; two years, 64 days, till then), and is felled for its wood
/// only then.
pub const TREE_GROW_DAYS: i32 = 40;
/// Trees return to land left alone: saplings tried per day, per million pixels.
pub const SAPLINGS_PER_MILLION: usize = 200;
/// Game lives in the forest, counted per GAME_REGION-pixel square: at most
/// GAME_MAX animals where it is all trees, growing back by GAME_REGROWTH a day.
pub const GAME_REGION: usize = 128;
pub const GAME_MAX: f32 = 4.0;
/// (1.25 until 2026-11-25: cut by a fifth, the owner found too much of
/// everything late on; 1.0 until 2026-11-28, then 35% more, the owner: the
/// lodges gave 3.6 meals a worker-day where the others gave 5.4 to 6.9.)
pub const GAME_REGROWTH: f32 = 1.35;
/// A hunter's lodge and a forager's hut work the woods within WOODS_REACH of
/// the building, no farther, as a dock its water (the owner, 2026-11-20):
/// huts whose areas overlap share the game and the forage there, so one
/// built beside another adds little. Game and forage grow only under trees
/// (`forest_share`), so a hut among fields, grass or houses finds little.
/// Villagers found one no nearer another of its kind than WOODS_APART.
pub const WOODS_REACH: f32 = 250.0;
pub const WOODS_APART: f32 = 375.0;
/// A hunter's kill is small game - hares, birds, foxes: GAME_MEAT meat each
/// (1 and 2 by turns since 2026-11-27, the owner: "half the production of
/// the hunter's lodge" - 3 before; `npc::forage`), and one kill in HIDE_ODDS
/// gives a hide worth keeping.
pub const GAME_MEAT: u8 = 2;
pub const HIDE_ODDS: u32 = 2;
/// A lodge's hunters stop while this much meat waits there to be fetched.
pub const LODGE_YARD: u8 = 36;
/// Hunters hunt only under trees, and never pick a spot within HUNT_SPACING
/// pixels of one on their lodge's list (the last TRAIL_LENGTH picked).
pub const HUNT_SPACING: f32 = 32.0;
/// The woods also give mushrooms, berries and roots: at most FORAGE_MAX
/// gatherings per region where it is all trees, growing back by
/// FORAGE_REGROWTH a day outside winter, each worth FORAGE_FOOD.
pub const FORAGE_MAX: f32 = 6.0;
/// (2.5 until 2026-11-25: cut by a fifth, the owner found too much of everything late on.)
pub const FORAGE_REGROWTH: f32 = 2.0;
/// (3 until 2026-11-28, the owner: a forager's hut gave twice a hunter's
/// lodge or a dock a hand, from its first summer.)
pub const FORAGE_FOOD: u8 = 2;
/// Ticks a forager spends at each spot, and how much the pack holds before
/// it is brought in.
/// (300 until 2026-11-25: cut by a fifth, the owner found too much of everything late on.)
pub const FORAGE_TICKS: u32 = 375;
pub const PACK: u8 = 12;
/// Bees work best close to their hives and not at all beyond this many
/// pixels. A farm's own fields give up to 30% more for them, the more the
/// nearer they lie on average. Honey a day at most, in the warm seasons.
pub const BEE_REACH: f32 = 90.0;
/// (4 until 2026-11-25: cut by a fifth, the owner found too much of everything late on.)
pub const HONEY_PER_DAY: f32 = 3.2;
/// Livestock: how far a pasture's fence stands from the barn (a pig pen is
/// small), the fence pixels one unit of wood makes, and the largest herds.
pub const PASTURE_RADIUS: f32 = 40.0;
pub const PEN_RADIUS: f32 = 17.0;
/// Half the width of the gap left in a pasture's fence toward the barn door.
pub const GATE_HALF_WIDTH: f32 = 6.0;
pub const FENCE_PX_PER_WOOD: u32 = 10;
pub const HERD_MAX: [u8; 3] = [8, 12, 6];
/// Every farm, whatever it grows, keeps a few animals in a pen at its side,
/// clear of the barn and of the fields: this wide at least, and up to
/// SIDE_PEN_SPREAD pixels wider from one farm to the next.
pub const SIDE_PEN_RADIUS: f32 = 15.0;
pub const SIDE_PEN_SPREAD: u32 = 5;
pub const SIDE_PEN_HERD: u8 = 3;
/// Once a herd is full, an animal is slaughtered every few days for its meat
/// and its hide: meat from one head of cattle, one sheep, one pig.
pub const MEAT_PER_HEAD: [u8; 3] = [6, 3, 4];
/// Pigs are for a large village with food to spare: they eat from the stores.
pub const PIGS_MIN_PEOPLE: usize = 150;
/// A farm sets out its hives once it has sown this many pixels in a year.
pub const HIVES_AT_FIELD: u32 = 400;
/// Villagers only found a hunter's hut where there is at least this much game about.
pub const GAME_WORTH_HUNTING: f32 = 24.0;
/// Ticks of work per pixel of pasture fence.
pub const FENCE_TICKS: u32 = 24;
/// Mines stand on nodes: the richest spots of stone, coal and iron, found
/// where at least NODE_SHARE of a NODE_CELL-pixel square is that ore, no two
/// of a kind closer than NODE_SPACING. A mine goes within NODE_REACH of one,
/// one mine to a node. It never runs out: a miner brings up a unit every
/// MINE_TICKS, as fast when old as when new (it dug half as much after 20
/// years till 2026-11-29: the owner took that out).
pub const NODE_CELL: usize = 128;
pub const NODE_SHARE: f32 = 0.2;
pub const NODE_SPACING: f32 = 600.0;
pub const NODE_REACH: f32 = 24.0;
/// No node within NODE_EDGE px of the map's edge (the owner, 2026-12-02:
/// "we dont want any resources to spawn 100px from the world edges").
pub const NODE_EDGE: f32 = 100.0;
/// The home hills (`World::home_hills`; the owner, 2026-12-02: one of each
/// mine "closer to the player spawn area, but not directly in his spawn
/// area"; 2026-12-03: not in a ring): stone, and coal with iron, HOME_HILLS px
/// from the start, sulphur and crystal HOME_FAR, a tenth more or less. Each
/// lot goes its own way from the start, HOME_APART from the others, two ores
/// of one HOME_PAIR apart (room for both mines, upgraded). All within
/// HOME_CLEAR of a node is dry, open land; its rock reaches HOME_ROCK at the
/// most, where no tree grows on it and no other node lies.
pub const HOME_HILLS: f32 = 600.0;
pub const HOME_FAR: f32 = 800.0;
pub const HOME_APART: f32 = 450.0;
pub const HOME_PAIR: f32 = 90.0;
pub const HOME_CLEAR: f32 = 72.0;
pub const HOME_ROCK: f32 = 130.0;
/// Sulphur pits (`World::find_nodes`): this share of the coal nodes' number,
/// rounded, and at least one; none this near a node of another ore.
pub const SULPHUR_SHARE: f32 = 0.4;
pub const SULPHUR_CLEAR: f32 = 96.0;
/// A sulphur pit or crystal vein lies where its quarry fits turned any way
/// (`World::pit_fits`): its middle in the rock and everything within PIT_FIT
/// of it ground a building may stand on, clear (the owner, 2026-12-01: two
/// of a map's crystal veins on mountain and a stream, never to be built on).
/// A pit quarry's footprint reaches 31.2 px from its middle.
pub const PIT_FIT: f32 = 32.0;
/// A sulphur mine's cost (the owner, 2026-11-30, as they are): wood, stone,
/// bricks, iron ingots (twice the iron since 2026-12-04, as a crystal mine's,
/// and the powder and cannon makers' iron new: the owner's, to slow a rush
/// through the tech tree). Its miners dig while the town holds fewer than
/// SULPHUR_KEEP of sulphur.
pub const SULPHUR_MINE_COST: [u32; 4] = [60, 60, 80, 40];
pub const SULPHUR_KEEP: u32 = 60;
/// Crystal veins (`config::MAGIC`, `World::find_nodes`): this share of the
/// iron nodes' number, rounded, and at least one; placed as the sulphur pits
/// are, none within SULPHUR_CLEAR of another node.
pub const CRYSTAL_SHARE: f32 = 0.25;
/// A crystal mine (magic-plan.md): wood, stone, bricks, iron ingots. A quarry
/// on a vein with CRYSTAL_MINERS (half a sulphur quarry's); a workshop since
/// 2026-12-02 (the owner's: "like a producer, like smithy"): a barrel of
/// black powder blasts out a batch of MINE_BATCH crystals in CRYSTAL_TICKS
/// of work - the mine's pace without horses, MINE_TICKS a crystal, some 11
/// a day with both miners. It works while the town holds fewer than
/// CRYSTAL_KEEP (and a stone circle's crystals for every one still to be
/// built); its miners fetch the powder and keep CRYSTAL_POWDER barrels (the
/// owner's, 2026-12-02: 2 haulers' barrels before).
pub const CRYSTAL_MINE_COST: [u32; 4] = [60, 80, 80, 60];
pub const CRYSTAL_MINERS: u32 = 2;
pub const CRYSTAL_KEEP: u32 = 40;
pub const CRYSTAL_POWDER: u32 = 4;
pub const CRYSTAL_TICKS: u32 = MINE_TICKS * MINE_BATCH as u32;
/// The stone circle (magic-plan.md): wood, stone, bricks, iron ingots. Its
/// CIRCLE_KEEPERS infuse a crystal and a stone into a rune stone in
/// INFUSE_TICKS of work - some 6 a day with all of them - while the town
/// holds fewer than RUNE_KEEP rune stones. Built with STONE_CIRCLE_CRYSTALS
/// crystals besides (the owner, 2026-12-02: "make Stone circkle require 10
/// crystals to build").
pub const STONE_CIRCLE_COST: [u32; 4] = [20, 120, 0, 0];
pub const STONE_CIRCLE_CRYSTALS: u32 = 10;
pub const CIRCLE_KEEPERS: u8 = 4;
pub const INFUSE_TICKS: u32 = 2160;
pub const RUNE_KEEP: u32 = 20;
/// The mage tower (magic-plan.md): wood, stone, bricks, iron ingots, and
/// MAGE_TOWER_RUNES rune stones - one set in each of the five standing round
/// it (the owner, 2026-12-01). A crew of MAGE_CREW, the mage; it reaches
/// MAGE_RANGE and casts again in MAGE_RELOAD ticks. It keeps MAGE_STONES
/// rune stones, each good for MAGE_BOLTS bolts of lightning. A bolt does
/// MAGE_HIT to the first it strikes - a necromancer in reach, else crows,
/// else the nearest of the dead, never a giant - then jumps to the nearest
/// not yet struck within MAGE_JUMP of the last, up to MAGE_JUMPS times,
/// MAGE_JUMP_HIT to each, a giant or a crow too. Seen for ZAP_TICKS.
pub const MAGE_TOWER_COST: [u32; 4] = [30, 50, 30, 10];
pub const MAGE_TOWER_RUNES: u32 = 5;
pub const MAGE_CREW: usize = 1;
pub const MAGE_RANGE: f32 = 300.0;
pub const MAGE_RELOAD: u16 = 240;
pub const MAGE_STONES: u32 = 6;
pub const MAGE_BOLTS: u8 = 5;
pub const MAGE_HIT: u8 = 4;
pub const MAGE_JUMP: f32 = 20.0;
pub const MAGE_JUMPS: usize = 5;
pub const MAGE_JUMP_HIT: u8 = 3;
pub const ZAP_TICKS: u64 = 12;
/// The thunder mortar, the top weapon (magic-plan.md): wood, stone, bricks,
/// iron ingots, and MORTAR_CANNONS cannons and MORTAR_RUNES rune stones. It
/// stands behind the wall, never on it, and lobs over it: a crew of
/// MORTAR_CREW, MORTAR_RANGE - the cannon's (a quarter beyond, as planned,
/// moved every raid's gathering 80 px out, and with it how raids charge:
/// magic-plan.md) - loaded again in MORTAR_RELOAD ticks with all
/// of them; it keeps MORTAR_SHELLS thunder shells, which fly at
/// MORTAR_SPEED. It aims as the cannon at the middle of the fullest blast,
/// MORTAR_WORTH of the dead at the least, a giant worth MORTAR_GIANT_WORTH.
/// Where a thunder shell lands the MORTAR_MOST nearest within MORTAR_BLAST
/// take MORTAR_HIT, the giants among them first and MORTAR_GIANT_HIT (it is
/// the giant-breaker, with the ballista); its wave of fire grows to
/// MORTAR_FIRE, CANNON_BURN to
/// the first MORTAR_BURN_MOST; and MORTAR_FORKS forks of lightning go out
/// from it, each to the nearest of the dead beyond the blast its way and on
/// MORTAR_FORK_JUMPS jumps, MAGE_JUMP_HIT to each.
pub const THUNDER_MORTAR_COST: [u32; 4] = [40, 60, 80, 20];
pub const MORTAR_CANNONS: u32 = 2;
pub const MORTAR_RUNES: u32 = 5;
pub const MORTAR_CREW: usize = 6;
pub const MORTAR_RANGE: f32 = CANNON_RANGE;
pub const MORTAR_RELOAD: u16 = 600;
pub const MORTAR_SHELLS: u32 = 8;
pub const MORTAR_SPEED: f32 = 0.6 * SHELL_SPEED;
pub const MORTAR_WORTH: u32 = 6;
pub const MORTAR_GIANT_WORTH: u32 = 3;
pub const MORTAR_BLAST: f32 = 16.0;
pub const MORTAR_HIT: u8 = 8;
pub const MORTAR_GIANT_HIT: u8 = 40;
pub const MORTAR_MOST: usize = 20;
pub const MORTAR_FIRE: f32 = 26.0;
pub const MORTAR_BURN_MOST: u8 = 20;
pub const MORTAR_FORKS: usize = 4;
pub const MORTAR_FORK_JUMPS: usize = 3;
/// Thunder shells, the bomb forge's second recipe: THUNDER_IRON iron
/// ingots, a barrel of powder and a rune stone into THUNDER_BATCH, in
/// SHELL_TICKS; made while the town holds fewer than THUNDER_KEEP and a
/// mortar's store for each built, and only once a thunder mortar is marked.
/// The explosive storage keeps EXPLOSIVE_THUNDER of them.
pub const THUNDER_IRON: u8 = 4;
pub const THUNDER_BATCH: u8 = 2;
pub const THUNDER_KEEP: u32 = 16;
pub const EXPLOSIVE_THUNDER: u32 = 40;
/// The black powder workshops (the owner, 2026-11-30;
/// `dokumentation/black-powder-plan.md`). Each one's cost as wood, stone,
/// bricks, iron ingots - the powder maker's the owner's, the others' the
/// builder's.
pub const POWDER_MAKER_COST: [u32; 4] = [50, 40, 60, 20];
pub const CANNON_MAKER_COST: [u32; 4] = [60, 40, 40, 30];
pub const BOMB_FORGE_COST: [u32; 4] = [40, 40, 40, 0];
pub const EXPLOSIVE_STORAGE_COST: [u32; 4] = [20, 20, 0, 0];
/// A barrel of black powder: POWDER_SULPHUR sulphur brought, POWDER_COAL
/// coal and a barrel from the stores, POWDER_TICKS of work (two hands: six
/// barrels a day) - while the town holds fewer than POWDER_KEEP (50 since
/// 2026-12-01, the owner: "Black powder minimum target can be 50"; 10 till
/// then). An explosive storage holds EXPLOSIVE_POWDER of them; the rest lie
/// in the storage yards, as any good does.
pub const POWDER_SULPHUR: u8 = 2;
pub const POWDER_COAL: u32 = 3;
pub const POWDER_TICKS: u32 = 1080;
pub const POWDER_KEEP: u32 = 50;
/// A batch of SHELL_BATCH fire shells at the bomb forge: an iron ingot each
/// brought, a barrel of black powder from the stores for the batch,
/// SHELL_TICKS of work (two hands: 24 shells a day) - while the town holds
/// fewer than SHELL_KEEP.
pub const SHELL_BATCH: u8 = 4;
pub const SHELL_TICKS: u32 = 1080;
pub const SHELL_KEEP: u32 = 60;
/// A cannon (the owner: "35 iron ignots + 20 wood + 50 coal to make a single
/// cannon ... cannons can be extremly slow to produce maybe even 2 days is
/// better"): CANNON_DAYS of its three founders' work, CANNON_TICKS in all.
/// The maker keeps material for CANNON_HELD cannons, and casts while the
/// town holds fewer than CANNON_KEEP.
pub const CANNON_IRON: u8 = 35;
pub const CANNON_WOOD: u32 = 20;
pub const CANNON_COAL: u32 = 50;
pub const CANNON_DAYS: u32 = 2;
pub const CANNON_TICKS: u32 = CANNON_DAYS * 3 * 3240;
pub const CANNON_HELD: u32 = 2;
pub const CANNON_KEEP: u32 = 2;
/// The cannon tower (the owner, 2026-11-30: "the new end game weapon ...
/// nice area damage, auto aim for center of the enemy denisty that it can
/// reach. explostion with a fire wave growing out of it ... half as fast as a
/// balista tower"). Its cost as wood, stone, bricks, iron ingots - a
/// ballista's wood as it is, the stone the builder's, the ingots his - and a
/// cannon besides. A crew of CANNON_CREW; it reaches CANNON_RANGE, a fifth
/// beyond a ballista, and is loaded again in CANNON_RELOAD ticks with all
/// its crew at it (12 s since 2026-12-04, the owner's, 16 before; longer with
/// fewer, in proportion). It keeps CANNON_SHELLS fire shells.
pub const CANNON_TOWER_COST: [u32; 4] = [40, 40, 0, 10];
pub const CANNON_CREW: usize = 4;
pub const CANNON_RANGE: f32 = 1.2 * BALLISTA_RANGE;
pub const CANNON_RELOAD: u16 = 12 * TICKS_PER_SEC as u16;
pub const CANNON_SHELLS: u32 = 12;
/// A fire shell flies SHELL_SPEED px a tick and lands within SHELL_SPREAD of
/// its aim. Where it lands every one of the dead within CANNON_BLAST takes
/// CANNON_HIT; then a wave of fire grows from there to CANNON_FIRE px in
/// CANNON_FIRE_TICKS, and each of the dead it passes takes CANNON_BURN.
/// (16 and 28 px till 2026-11-30, the owner: 12 and 20; later that day 10
/// and 18, then the fire 14: "make the fire ring 4px smaller". The fire in 40
/// ticks and the smoke 60 till 2026-12-04, the owner: "faster, specially the
/// fire ring".)
/// Nothing of the town's is harmed (the owner). The cannon is aimed at the
/// middle of the fullest blast in its reach, and shoots only at one holding
/// CANNON_WORTH of the dead (a giant alone is the ballistas'), looked for
/// once in CANNON_LOOK ticks while it stands loaded.
pub const SHELL_SPEED: f32 = 5.0;
pub const SHELL_SPREAD: f32 = 3.0;
pub const CANNON_BLAST: f32 = 10.0;
pub const CANNON_HIT: u8 = 6;
pub const CANNON_FIRE: f32 = 14.0;
pub const CANNON_FIRE_TICKS: u64 = 8;
pub const CANNON_BURN: u8 = 2;
/// A blast spends itself on the CANNON_MOST of the dead nearest where the
/// shell lands, and its fire on the first CANNON_BURN_MOST it reaches:
/// where the dead stand packed at a wall or a gate - two and three times as
/// close as they come - a shell fells no more than in the open (measured
/// 2026-11-30 with the `assault` scenario: without, 21 to 43 to a shell
/// there, and three towers alone ended a raid of a thousand).
pub const CANNON_MOST: usize = 10;
pub const CANNON_BURN_MOST: u8 = 10;
pub const CANNON_WORTH: u32 = 3;
pub const CANNON_LOOK: u64 = 10;
/// A blast is kept this long after its fire is out, for its smoke.
pub const BLAST_SMOKE_TICKS: u64 = 30;
/// An explosive storage keeps this many fire shells and barrels of powder.
pub const EXPLOSIVE_SHELLS: u32 = 100;
pub const EXPLOSIVE_POWDER: u32 = 20;
/// A sulphur pit's lip, in px from its node's middle (`render::cracks_pass`);
/// a sulphur quarry's pit as wide, its middle (`building::SULPHUR_QUARRY`).
pub const SULPHUR_PIT: f32 = 12.0;
/// A sulphur quarry in hand goes onto a sulphur pit within PIT_SNAP of the
/// mouse, its middle on the pit's (the owner's, 2026-11-30: `Game::fit_pit`).
pub const PIT_SNAP: f32 = 48.0;
/// (480 until 2026-11-25: cut by a fifth, the owner found too much of everything late on.)
pub const MINE_TICKS: u32 = 600;
/// A mine's batch (owner, 2026-11-21): its miners dig unit by unit at
/// MINE_TICKS a unit as before, but what they dig comes up into its yard
/// MINE_BATCH at a time - its card's ring filling over the batch, not
/// every unit. The units of a batch dug so far count against the yard's
/// room, so a batch always fits.
pub const MINE_BATCH: u8 = 5;
/// A coal mine digs this many times as fast as a stone or iron mine: coal is
/// the village's fuel.
pub const COAL_MINE_PACE: f32 = 3.0;
/// For the expected yearly output shown on a building: the share of a day a
/// worker spends at the work itself, once walking, eating and rest are taken off.
pub const WORK_SHARE: f32 = 0.45;
/// Villagers found a forester while wood is short, one for every
/// HEARTHS_PER_FORESTER hearths (sites counted) and every PEOPLE_PER_FORESTER
/// people at most (10 and 12 till 2026-11-30; then 35 people for 20% fewer,
/// and the same day 60 for half, the owner's: "i just want to decrease the
/// count of foresters" - those the villagers build). Their count is set while
/// wood is short, till the town has some 200 people: at one per 60, three
/// towns grown 40 days had 3 each, about 7 before, as many people. (The wood
/// in store hardly changes: most of it comes from clearing building sites.)
pub const HEARTHS_PER_FORESTER: f32 = 12.5;
pub const PEOPLE_PER_FORESTER: usize = 60;
/// A forester's hut clears the loose stones round it (the owner,
/// 2026-11-29): after every FORESTER_STONE_EVERY trees its foresters fell,
/// the next one out mines the nearest stone within FORESTER_STONE_REACH px
/// of the hut instead, till none is left there. The stone goes to a store,
/// or with no room in any, onto a pile at the hut for the haulers.
pub const FORESTER_STONE_EVERY: u8 = 8;
pub const FORESTER_STONE_REACH: f32 = 150.0;
/// The most a forester's hut piles of stone (`Building::stone_pile`).
pub const STONE_PILE_MAX: u8 = 40;
pub const PEOPLE_PER_HUNTER: usize = 8;
/// A woodcutter or forager remembers this many of the places worked lately.
pub const TRAIL_LENGTH: usize = 40;

/// Painted, in the window: the standing world is kept from frame to frame in
/// tiles this many frame pixels a side (`render::kept`), and each tile in
/// view is made again every so many frames, in turn - what changes on the
/// ground without a building changing (wear, crops, a felled tree, snow,
/// the hour's shadows) shows that late at the most: half a second at 60
/// frames a second.
pub const KEPT_TILE: usize = 128;
/// How many tiles of the ring round the view are made ahead a frame
/// (`render::kept`).
pub const KEPT_AHEAD: usize = 12;
pub const KEPT_ROUND: usize = 30;

// --- Rendering -------------------------------------------------------------
/// In a browser, if drawing the world at the finest pixels the window
/// allows takes more than DRAW_SLOW_MS a frame (on average), it doubles its
/// pixels; once it takes less than a fifth of that, it halves them again.
/// (On a PC never since 2026-12-06: a world pixel at 1x is one screen
/// pixel, however long it takes - `NEAREST`.)
pub const DRAW_SLOW_MS: f32 = 20.0;
/// The fewest frame pixels a drawing pass hands one thread at a time
/// (`render::rows_at_once`). A small frame - the nearest views, 4x and 8x -
/// is drawn on a few threads, not spread over every core: there each
/// thread woken and waited for cost more than its share of the work (on
/// the owner's busy PC, 2026-12-06, some 2.5 ms a pass at 8x, the frame
/// 240 x 135).
pub const PASS_SHARE: usize = 16_384;
/// Screen pixels to a world pixel at the view's nearest step (`view_ladder`),
/// before the one magnified past it, twice that: the zoom's steps are 8, 4,
/// 2, 1, 1/2, 1/4 and 1/8 screen pixels to a world pixel, and a game opens
/// at 1 - real pixels (the owner, 2026-12-06: "lets make the game pixel
/// perfect drop the pixel from the resolution setting ... from 1x that
/// should be the golden standard"; the pixel size setting, 2 to 6, is gone).
pub const NEAREST: u32 = 4;
/// In a browser the nearest step is the first of these at which the frame
/// has no more pixels than BROWSER_FRAME_PX.
pub const BROWSER_PIXELS: [u32; 3] = [4, 5, 6];
/// The widest and highest the frame (the world as drawn, a pixel to each of
/// its pixels at 1x) may be: on a PC more than a screen has, so that 1x is
/// real pixels on a 4K one too (2048 till 2026-12-06: on a screen wider
/// than that, a world pixel was never less than two screen pixels across).
pub const FRAME_MAX: usize = if IN_BROWSER { 2048 } else { 8192 };
/// The most of the title's town a window shows, in its pixels (the owner,
/// 2026-11-27: "support 4k screens"): the town is laid out to fill this,
/// and a finer pixel size than fits it is made coarser on the title - a
/// 3840 x 2160 screen at size 2 shows it at 4, as at 4 already.
pub const TITLE_FRAME: (f32, f32) = (960.0, 540.0);
/// Screen pixels per UI pixel, whatever F2 is set to; each UI pixel holds
/// UI_DETAIL x UI_DETAIL finer ones - one to a screen pixel - so the goods
/// icons show at the 64x64 they were painted at.
pub const UI_SCALE: u32 = 4;
/// In a browser a wheel turned or a trackpad flicked comes as a stream of
/// small events, with momentum, for up to a second: one step for each
/// burst of them (`ui::WheelBurst`; the owner, 2026-11-30: "The scroll in
/// the web version of the game is to sensetive"). A pause of WHEEL_QUIET
/// seconds ends a burst; wheeling on steps again every WHEEL_REPEAT.
pub const WHEEL_QUIET: f64 = 0.2;
pub const WHEEL_REPEAT: f64 = 0.3;
pub const UI_DETAIL: usize = 4;
/// World pixels per framebuffer pixel (mouse wheel).
pub const ZOOMS: [i32; 6] = [1, 2, 4, 8, 16, 32];
/// The painted world (a test, F3), from this many world pixels to a frame
/// pixel out: the woods a texture (`assets/painted/forest_*.png`) laid where
/// the frame has crowns, not each tree its own picture - each step out has
/// four times as many trees in view, and a tree is a few screen pixels.
pub const FOREST_ZOOM: i32 = 4;
/// The painted world, from this many world pixels to a frame pixel out: a
/// field is its crop's tiled picture (`FIELD_TILE`); nearer, every plant is
/// drawn by itself, in rows along its farm (`painted::field_rows`; the
/// owner, 2026-12-06: "can we go back to handle more like individual
/// plants") - a plant is 4 to 6 world pixels.
pub const FIELD_ZOOM: i32 = 4;
/// The painted trees are kept on the graphics card in pieces of the map
/// (`painted/woods.rs`, 2026-12-06; `dokumentation/painted-far-plan.md`,
/// phase B), each a texture this many texels across at most (fewer where
/// the screen's pixels to a world pixel do not divide it: a piece is a
/// whole number of world pixels). Smaller: more pieces to lay a frame, but
/// less to paint when one comes into view.
pub const WOODS_PIECE: u32 = 256;
/// The pieces kept at most (a quarter of a megabyte each on the card, and
/// as much again for a near piece's shadows: 512 MB at the very most, a
/// browser's 128); the longest unseen are dropped first. A 3840 x 2070
/// screen shows about 135 of a level and wants some 190 with those round it.
pub const WOODS_KEPT: usize = if IN_BROWSER { 256 } else { 1024 };
/// The tree pictures drawn into pieces in a frame, about (0.2 to 0.3
/// microseconds each on the processor, one core; up to 1 with the machine
/// busy) - for pieces in view; a quarter of it for those painted ahead,
/// round the view and a step of the zoom out.
pub const WOODS_PICTURES: usize = 24_000;
/// And in a frame with a piece in view that has nothing to show - not its
/// own picture nor another level's of its ground: a game just loaded, a
/// leap across the map. Those pieces only, from the view's middle out: the
/// woods fill in over a few frames (a 4K screen of forest at 1:2 is 1.9
/// million pictures: eight frames) rather than the game standing still for
/// all of them (measured: 1.9 s there, 3.4 s for a 16,384 map straight to
/// 1:8, the machine busy).
pub const WOODS_BARE: usize = 240_000;
/// The squares of the tree map looked over in a frame for trees felled,
/// grown or built over since their piece was painted.
pub const WOODS_LOOKED: usize = 120_000;
/// The painted woods from afar repeat every this many world pixels (512
/// painted pixels, two to a world pixel).
pub const FOREST_TILE: f32 = 256.0;
/// The painted ground's textures repeat every this many world pixels: the
/// grass and the earth are each 512 painted pixels across, four to a world
/// pixel.
pub const PAINTED_TILE: f32 = 128.0;
/// The painted fields' and gardens' textures repeat every this many world
/// pixels: a row every 8 or so (the pixel art's every 2 or 3).
pub const FIELD_TILE: f32 = 64.0;
/// The painted coal and iron (the owner, 2026-12-05: "make it half rock
/// and make coal part of it, more like veins") are the rock's picture with
/// seams drawn through it, repeating every this many world pixels: twice
/// the rock's, more than a seam is across, so no seam shows the same veins
/// twice.
pub const ORE_TILE: f32 = 256.0;
/// A painted seam's veins thin out over about this many world pixels on
/// either side of its edge, the finest first, the broadest running on a
/// little into the rock round it: not cut off where the seam ends.
pub const ORE_FADE: f32 = 12.0;
/// A painted tree's picture is this many times its crown's radius across:
/// a little over the crown in the tree map, as leaves stray past it.
pub const PAINTED_CROWN: f32 = 2.35;
pub const MAX_SMOKE: usize = 4000;
/// How much paler smoke grows from where it leaves the fire (grey 56) to its
/// end: 56 + this. Thin smoke over sunlit ground then lightens it a little, as
/// a haze, rather than darkening it as a shadow (84 before 2026-12-06).
pub const SMOKE_PALE: f32 = 150.0;

/// Q and E turn a building in hand smoothly, TURN_SPEED radians a second
/// (about a quarter turn).
pub const TURN_SPEED: f32 = 1.6;
/// Q or E held this long (seconds) before the building in hand turns on by itself, a step every
/// step (360 / TURNS degrees) / (2 x TURN_SPEED); a press turns it a step at once (since 2026-11-20).
pub const TURN_DELAY: f32 = 0.25;

/// Of each frame, at most this many milliseconds are spent ticking the game; when more are owed
/// the game runs slower instead of the frame rate dropping.
pub const TICK_BUDGET_MS: f32 = 8.0;

/// A farm looks at its calendar every FARM_CALENDAR_SPREAD rounds of 20 ticks, at its own turn,
/// so a new day's sweeps are spread out rather than all begun in one tick. (16 since
/// 2026-11-26, 4 before: a town of 300 farms spent 50-80 ms a round for four rounds each
/// morning - a stutter - now about a quarter of that over some 320 ticks.)
pub const FARM_CALENDAR_SPREAD: u64 = 16;

/// Off screen a villager only walking or idling is stepped every LOD_OFF_SCREEN ticks, that many
/// ticks' worth at once; LOD_MARGIN world pixels round the screen count as on it.
pub const LOD_OFF_SCREEN: u64 = 8;
pub const LOD_MARGIN: f32 = 48.0;
