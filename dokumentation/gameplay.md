# Gameplay rules

Every number here lives in `src/config.rs`.

You are a god, not a ruler. You mark where buildings should stand; the villagers build them, and
found what they lack themselves. They choose their own crops, jobs and errands.

## Nothing teleports

The game is a simulation: everything that moves travels the way there, visibly. Villagers walk to
the pier, to their porch door, out of the way of a building being marked out; children run home
to the door when they are called in; soldiers walk out of the back of their garrison to drill and
back in, out of its door to meet their company, and home again; guards climb to their tower's corners; boats row out and back;
horses walk from the horse farm to a mine, a hauler's, a mason's or a fire brigade, and are led in by
settlers. Goods are carried too: nothing is used from a store far off. A building that
uses something up keeps a little of it on hand, brought by haulers from the nearest store that has
it, and uses only that - a fire pit's logs, an alehouse's ale, a brewery's barrels, a smith's
iron and coal, a pig farm's feed, a farm's fence wood, hay for horses wherever they
stand, and a building site's wood and stone for its next stretch of work. Trees felled clearing a
site, a mine's yard or a farm's land lie there in a pile to be fetched (a site's builders use them
first). A house's people carry its fuel and food home of an evening; a kitchen garden's food goes into
its own house's pantry. The garrisons use what is in their own store. Tools too are carried to the
farms, foresters, mines and workshops that use them and wear out there (since 2026-11-23; until then
they wore out in the store; the workshops since 2026-11-30).

## The count: what is made is counted until its user has it

A corner stone of the game (the owner, 2026-11-24): **the figure the player is shown for a good
is all of it the town has that nobody has yet taken to use.** A thing made is in that figure
from the moment it is made, wherever it is, and stays in it until its user has it.

**What is in the count**

| Where | Example |
|---|---|
| In the stores | barns, yards, the armory, garrisons, towers, camps' kitchen tents |
| Waiting where it was made | swords on the weaponsmith's shelf, bows at the fletcher's, stone in a mine's yard, meat and hides at a lodge, a farm's honey and yarn, logs felled on a site |
| On its way | in a villager's hands or cart: a hauler's load, a forager's basket, a miner's cart |

**What takes it out of the count: its user, and nothing else**

- a soldier draws a sword, a bow, a shield, armour, a quiver of arrows; a villager a bow of
  their own;
- a building site has its wood and stone, a workshop what it works on, a fire its logs;
- a household carries supper and fuel home; a market's stalls are stocked; someone eats;
- a hauler takes a cart out;
- meat and fish spoil where a store has no barrels to keep them (a third of the load):
  counted as used (said in the food's table until 2026-11-30; no longer shown);
- fire and the dead: what a store held when it burnt down or was smashed is lost with it, and
  counted as used.

**Nothing leaves the count any other way.** Till 2026-11-24 a good could simply be gone, and
the player saw it made and then nowhere:

- A load brought to a store with no room for it was lost on arrival (in 25 days of one game:
  116 carts, 36 sheaves of wooden arrows, flour, barrels, iron ore). Now it is carried on to
  the nearest store with room, and what no store has room for is **set down over the room** in the
  nearest store that keeps it, never the hall. The figure turns amber; makers stop, as they do when
  stores are full.
- A workshop made by the stores' stock alone: a carpenter made ten carts for four places while
  the first were still on its shelf. Makers go by the count now.
- A villager put to other work with a load in hand had the load turned into the new thing (six
  of meat became six of forage) or dropped. The load goes into the stores.
- A carrier who died, or was made a soldier, took load and cart out of the world. Both go into
  the stores.
- A store pulled down took what it held with it. It lies in a stack where the store stood, still in
  the count (*Pulled down, a stack*, below). What a war camp left behind still holds when it has
  rotted away goes to the other stores.
- A kiln took only the wood it had room for; the rest stays in the burner's hands.

**What the player sees.** Every figure of the top bar is the count; its green or red is how the
count changed yesterday, whoever made or used it. The table under a figure gives AVAILABLE (the
count) and YESTERDAY (its change), PRODUCTION and CONSUMPTION a day, and no other text but
`CLICK: WHERE IT IS MADE` - and over the food, the arms and the other goods how full the barns, the
armories or the yards are (since 2026-11-30, the owner's; till then, under the rows, where a good
not all in the stores was: `HONEY: IN STORES 0, WHERE MADE 7, ON THE WAY 3`, `+N AT MARKETS`,
`+N IN USE`). The food's table ends in a TOTAL row, no icon, each column summed. The statistics
panel and the cards' orders show the count too. The statistics panel's heading reads STORE - 7
DAYS - PAST YEAR - MIN TARGET (since 2026-12-01, the owner's; AVAILABLE - THE LAST 7 DAYS - PAST
YEAR before), the last a field for the player's minimum target of the good (see *The town
plan*).

**Search fields** (the owner, 2026-12-06: "anything with a large set of items need search
fields"): the statistics and a pinned barn's or yard's list of goods each have a SEARCH field
above the list. Click it, or press Ctrl+F (an open barn's or yard's first, else the open
statistics'), and type: only the goods whose name holds the letters are listed, and Tab between
the figures goes through those. Enter leaves the field with the list still searched, Escape
clears it and leaves; a click elsewhere leaves it too. While it has the keys the letters are
its own - no view moves, no shortcut answers.

Before a town has an armory or a garrison, arms go to the storage yards, which keep them (the
hall keeps none). They were never uncounted there; what the player missed were those on the
smith's shelf, those in a hauler's hands, and those the villagers had taken as their own bows.

The villagers' own reckoning (is there food for the winter, may newcomers come) still goes by
what is in the stores and on the stalls: what is on a shelf across the map feeds nobody tonight.

## The land

A new game picks its map (since 2026-11-23): how the mountains stand (*Map layouts* below), its
size - small 3072, normal 4096 or large 8192 pixels a side (4096, 8192 and 16384 till 2026-12-01, the owner: "normal is actually a large map to play on"; the small one not 2048, which may have no iron or coal on open land) - and
when the first wave comes (since 2026-11-28; how hard the dead press from 2026-11-23 to
2026-11-25): DEFAULT, +6 DAYS or +12 DAYS, all the dead do that many days later
([military.md](military.md), *The dead*). It opens on a valley of the normal size, DEFAULT. Only a large map of open land has room for a sea (a half of at least `COAST_MIN`, 2600 px: since 2026-12-01 the normal map, 4096, has none).

Forest is the land's default state: dense, closed forest covers more than half of the
map (a fifth thinner since 2026-12-05, `FOREST_SHARE`: the owner, "now there is to many trees" -
each tree gives the logs it did; saved games are thinned too when loaded, what was felled,
planted or built kept, and a few more loose stones lie where trees no longer stand), with open land where it happens to fall - nothing special about the middle, where the
old roads cross (since 2026-11-18 there is no glade there, nor a band of thicker forest round
it): you pick where to settle, and the first houses are built of the trees standing where the
town will be. But where the camera starts there is always a steppe (since 2026-11-26, the
owner's): no forest within 200 px of the start, the trees coming in over 80 px beyond, the edge
ragged - room for a small town - and no seedling takes root there either. With no trees on the
first sites to fell for their wood, the town starts with 600 wood with the 60 for placing the
hall - what its one yard holds (since 2026-11-29; 960 before, 360 before 2026-11-26; 360 on a
blank test map, which has no steppe), and villagers
felling for the stores leave off whenever a site with its materials has nobody building it
(builders first: on the steppe the trees are far, and such sites waited days) - and a site
nobody is building counts as four times as near to a free hand, so each has a builder before a
near one has its third. Each kind of
ground behaves differently.

| Ground | Farming | Walking | Notes |
|---|---|---|---|
| Lush grass | Best soil (100%) | Normal | |
| Dry grass | Poor soil (50%) | Normal | Large dry regions |
| Bare earth | Middling soil (75%) | Normal | |
| Rock | Nothing grows | Slower | Solid masses of stone; stone quarries work it. A road or path over it shows darker, the more trodden the darker (since 2026-12-05) |
| Coal seam | Nothing grows | Slower | Black veins in rocky ground - only at a coal node, where a mine can stand |
| Iron vein | Nothing grows | Slower | Rust-red veins in rocky ground - only at an iron node |
| Sand | Nothing grows | Slow | Beaches and lake shores |
| Gravel | Nothing grows | A little slower | What a quarry leaves behind |
| Ditch | Nothing grows | Slow, half pace | A thin stream that can be waded: the shallow top of a stream (since 2026-11-18). Never built on; no tree's crown hangs over it. (Marsh, dike and polder, and the drain mill that made polder of marsh, were taken out on 2026-11-23: too confusing for new players) |
| Water | — | Impassable to the living | Lakes and rivers: crossed only by bridge - but **soldiers wade a river as the dead do** (since 2026-12-05, the owner: "lets make rivers fordable for soldiers like the enmy can" - "but lakes is not fordable, or passable"), at the same 30% of their pace, except a company on guard, which keeps its own bank and lets the dead come over to it. A stream - water no more than 6 px across, none of it deep - soldiers and the dead wade, at 30% of their pace (since 2026-11-26); villagers keep to its bridges and fords. **The dead wade a river too** (since 2026-11-29, the owner: "we make the enemy be able to walk rivers, but not lakes, they will just be slow like in the moats"): water no more than 48 px across, shallow or deep, at the same 30% (a giant at 78% of its pace, through a stream too) - so a river no longer shuts a town off, and its wall has to go over it (a wall crosses water up to 60 px). A lake stops them as before, its rim and its ends too (a river is a channel: water on along its course for 12 px either way from the middle of the way across it); the sea always |
| Mountain | - | Impassable | The crests and peaks of the ranges: nobody crosses them, nothing is built on them |
| Sea | - | Impassable | Along the south or west edge and up its fjords; never freezes |

**Lairs** (since 2026-12-03): the dead lie asleep on much of the ore out by the map's edge, on the
home hills' iron, sulphur and crystal, in camps of their own and, since 2026-12-04, in small groups
all over the map, none near the start; nothing is built by them till
soldiers clear them, and hunters and foragers keep away from them ([military.md](military.md),
*Lairs*). **Noise** wakes them (since 2026-12-07): felling, mining and quarrying within 300 px
of one, or gunfire, for a few hours, and the whole lair comes for the works that made it - the
villagers there and the building, which it sets alight - then goes home. A cleared lair's
stack of goods is fetched only once none of the dead are near it or the way to it (since
2026-12-08: the player clears them first). Noise in the safe circle
round the start is never heard. **Summoner camps** (since 2026-12-07): 1 to 6 camps of three
necromancers, marked on the map from the first day, summon from the main army's first wave a mass
of half its size, which every 3 days or so marches on the town's building nearest the camp; kill
the three necromancers to clear one.

**The home hills** (since 2026-12-02, the owner: one of each mine "closer to the player spawn
area, but not directly in his spawn area"): bare grey rock near the start with a node of each ore,
on every map and layout. Since 2026-12-03 (the owner: in a circle they looked fake) they lie
scattered, each its own way from the start and at least 450 px from the next: **stone** by itself
and **coal with iron** on one hill, both about 600 px out; a **sulphur pit** and a **crystal vein**,
each by itself, about 800 px out (a tenth more or less). The rock is ragged, no two alike, with
smaller rocks round it; no tree grows on it, the forest comes up to its edge, and no other node
lies on it. The seed picks the spots, clear of water, mountains, streams, old roads and the map's
edge. Pictures in [home-hills/](home-hills/README.md).

### Map layouts

Since 2026-11-23 a map is made in one of three layouts: how the mountains stand round it, and so
where the old roads and the dead come in (`--layout valley|passes|open`; the new game's MAP).

| Layout | Mountains | Old roads | The dead |
|---|---|---|---|
| Valley (the easiest) | Mountains fill 50-57% of the map (55-60% before 2026-11-25) (since 2026-11-23, after the owner's picture): the valley is a floor winding between them. From the start westward it is broad, half the map's side across; eastward it wanders, 36-60% of the side across, and at one place closes to a neck 33% across (since 2026-11-25, the owner: the pass twice as wide; before 16-48% and 14%; the north and south rims leave no room to double the widest) - a place to wall. Its sides are ragged with spurs and bays, some bays shut in on every side, lakes in them. A range along the east side leaves a gap of at most 35% of the side, and beside it one or two side gorges (since 2026-11-30, [valley-ways-plan.md](valley-ways-plan.md)): narrow cuts of their own through the east range, 7% of the side across, that run behind the valley's north or south range and come down into the floor 6 to 16% of the side east of the start, often with a stream down them. One more (since 2026-12-03) winds in through the north or the south edge, the seed's pick, at the map's east end, as narrow, down to the floor or into the side gorge it meets. Mountains fill about 36-50% of a valley with them. The start lies 35% of the side in from the west, not in the middle, so the dead have further to come | One, from the west. It runs on east down the middle of the floor to the gap, its old bridges standing over the rivers: nobody comes by it but the dead | From the east, every raid: by the gap the first two times, by a side gorge the next two, then by any of them, each as likely (since 2026-12-01, the owner: "mouth and gorges equal"; a gorge took a fifth of a wave at the most till then), and from 200 strong by several at once; a gorge used rests 2 to 4 waves, as a small pass does. Never from the west: the land behind the town is safe, and the town is what keeps it so (the owner, 2026-11-23) |
| Passes | Ranges along all four sides with three or four ways in: one side open for most of its length, and two or three passes through the others, each 16-26% of the side wide (half again as broad where there are only two). The ranges close 50-70% of the map's edge. Inside them ranges stand far thicker than on any other map (since 2026-11-23, the owner: twice the mountains): 29-50% of the map is mountain, about 43% on a normal map, against 22-27% from the ranges along the sides alone | One by every way in | By the ways in: the eastmost for the first two raids, the next one for two more, then any of them - a pass a raid came by resting the next two to four raids; from 200 strong by several of them at once (since 2026-11-29, [military.md](military.md), *The dead*) |
| Open land (the hardest) | Ranges anywhere (*Mountains* below): the map as it was before | One from every side (three by the sea) | From the east, then the south or the north, then any side; from 200 strong from several sides at once (since 2026-11-29) |

Inside its walls a valley or passes map is the kind its seed picks (below), but without a sea:
a fjord coast there has its ranges, rivers and lakes and no coast. Its water runs out by the
ways in. The walls' depth and the ways' widths are shares of the map's side, so a small map and
a large one are laid out alike. No range or lake lies on the line from a way in to the start,
so every way in can be walked. On a small walled map the land kept clear of ranges round the
start is smaller (30% of half the side: 614 px on a 4,096 map), so there is room for ranges
inside it too. On a passes map that clear land is a tenth wider (since 2026-11-25, the owner:
the ranges round the town stand fair, "maybe add 10% space in the central area"): 990 px on
an 8,192 map, 676 on a 4,096.

### Kinds of map

Since 2026-11-18 there are four kinds of map, made the same way with other settings. The seed
picks the kind (seeds 1 to 3 are lake land, 4 and 5 river plains, 6 and 7 fjord coast, 11
highlands); `--map` asks for one. Their full maps:

| Kind | Sea | Mountains | Water |
|---|---|---|---|
| Fjord coast | South or west, two to four fjords | Ranges inland and along the fjords, 7-10% of the map | Lakes and rivers as usual |
| Highlands | None | Broken ranges everywhere, about 15% | Many streams and fords, small lakes between the ranges |
| Lake land | None | The fewest, 3-6% | The land lies flatter, so water stands in many more hollows: lakes large and small |
| River plains | South or west, one or two fjords | Ranges mostly on the side away from the sea, about 5% | Fewer, broader rivers, meandering widely; fewer lakes |

### Mountains

Since 2026-11-18 the start no longer lies in a walled-in valley: mountain ranges can rise anywhere
on the map.

- **Where:** the ranges stand where the land is lifted, in patches across the map. Each winds
  along a crest line with peaks and spurs on it, and here and there dips to a saddle, a pass
  across it, so no range closes into a ring: walled off by mountains alone is under 0.1% of the
  land. How much of the map they take depends on its kind (*Kinds of map*): about 5% on lake
  land and the river plains, about 15% in the highlands - twice what it was before 2026-11-23
  (the owner: more mountain ranges on every map), with more ranges, closer together, each a
  little broader.
- **Nobody crosses them**, and no way leads over one. But a way along a mountain's foot crosses
  a pixel of it now and then (the ways are worked out on squares 4 px across, shut only when
  half mountain), and there a villager walks as through water, at 0.3 of the pace on grass
  (since 2026-11-23; before, at no pace at all: whoever came to stand on such a pixel stood there
  till they starved, and the haulers sent with a cart for the body were caught beside it). The
  same along the sea.
- **Never near the start** (none within 900 px, rising over the next 450), and **never on an
  old road's line:** the mountains leave a pass about 240 px wide for each road, so the old roads
  always lead from the start out to the map's edges.
- **Only the crests are mountain** (impassable). Below them the sides are bare rock, scree and dry
  grass above a treeline, then forest; they can be built on, and stone quarries find rock there.
  Lakes lie in the troughs between ranges, but none high up in the mountains.
- **The look:** cold grey rock lit strongly on the faces turned toward the light and dark on the
  others; crevices and strata; a dark line of cliff where they meet the land; snow on the highest
  sunlit peaks all year and further down in winter; no trees above the treeline; shadows thrown
  across the land when the sun is low. Placing a building on them is refused: "CANNOT BUILD ON
  MOUNTAINS".
- **A walled map's ranges** (valley, passes; since 2026-11-25, the owner: "the high tops everywhere
  looks quite bad") stand mostly as bare grey rock a little over mountain height, rolling gently;
  high snowy peaks rise only in scattered massifs, about a sixth of the range (before, the whole
  range stood just under the snow line: 80-90% under snow in winter, now about 30%). Since
  2026-11-27 (the owner: "we don't want the flatness") the rock is not flat: ridges about 1,100 px
  apart, with smaller ones a third of that between them, and the valleys between, all mountain still
  (never down to where the range would open). Since 2026-11-27 (the owner: the vast grey ranges more appealing, by a height map, the area
  still unusable) a range is **drawn** from a height map of its own, which the game never reads
  - where a mountain is, and that nobody walks or builds there, is as before: valleys run out to
  the foot with ridges between them, lit from the north-west; scree and heath low down, bare
  rock, pale rock on the heights, snow on the highest crests all year (about 5% of a valley's
  mountains) and lower in winter; ice down the high valleys, a tarn here and there (frozen in
  winter); ledges in the rock from close by. (A narrow range on open land stays bare rock: it
  does not rise high enough for summer snow.) The `map` scenario prints
  how high the mountains stand and shoots a range by the north edge (`map_range_*`); before and
  after in [mountains/](mountains/README.md).

### The fjord coast

On a fjord coast or river plains map large enough (8192 and 16384 across: the large map, since 2026-12-01) the sea lies along
the south or the west edge (the map's own), since 2026-11-18:

- **The coast:** the shore some 380 px in from the edge, swinging in long and short bays, with a
  beach before it. No old road comes from the sea's side: three come in from the other edges.
- **Fjords:** two to four cut in from it (one or two on river plains), 1,500 to 4,000 px long, about 300 px wide at the mouth
  and **narrowing to a point at the head**, wandering from side to side; a long one may branch.
  Deep sea down the middle, a shallow band at the edges, the narrow last stretch shallow all
  across. None comes within 1,200 px of the start, and none crosses an old road's line.
- **Mountains along their sides:** the land rises to mountains on both sides, highest some 260 px
  from the water with a strip of shore below, broken by saddles. Rivers run down into the fjords'
  heads.
- The sea takes about 2.5% of the full map (6% of an 8192 map).

The dead come from the edge of the map on the side of this raid (since 2026-11-21, the owner;
before, at most 1,500 px from the town hall - so close that walls further out never met them) -
always on the edge (since 2026-11-25, the owner's: "any enemy spawn must be on the world border"):
the spot round the edge nearest the raid's side from which the town can be walked to, else the
open one nearest it; never nearer the town, as when there was no way in at the edge on that side.
They rise spread along the edge, hardly in from it. Far out - beyond those 1,500 px - and out of sight
they hurry along their way, three times as fast as they walk (since 2026-11-30, the owner: "a gentler
speed-up"); on the screen they walk at their pace. With a wall, gate or tower in hand, their whole way
to the town hall, from the map's edge, shows as a dotted red line; it moves when walls change it.

### The land

The land has a height everywhere, and everything else follows it (since 2026-11-17):

- **Lie of the land:** rolling hills on broad swells, rising gently toward the map's edges, a
  little higher at the start; the mountain ranges on that. Slopes are shaded, faintly on the
  lowland and strongly high up.
- **Rivers** are where the rain runs. It falls everywhere (more on the heights, none at the
  middle of the map) and runs downhill to the sea or off the map's edge. Wherever enough of it
  gathers there is a river: streams rise in the mountains and hills, join, and grow wider
  toward their mouths, wandering in meanders. Water runs round the middle, so no river comes
  through where the old roads cross. Fisheries stand on rivers' banks, or on a lake's; the
  villagers found one only on water of at least 2,000 pixels in one body. No pond is smaller
  than a house: water in a patch under 400 pixels is grass, and so is its sand shore.
- **Streams** (since 2026-11-18): above each river runs its stream, from a trickle one or two
  pixels wide to a brook four or five wide, widening into the river. A stream rising below a
  mountain starts up its side: up to 80 px of white water running down between the rock
  (impassable, as the mountain is). Below the mountain, or from its source, the first 150 px of
  a stream no more than four pixels wide is shallow enough to wade - everyone crosses it, the
  dead too, at half pace, as a ditch; after that it is water, crossed only by bridge. On two
  8192 maps there are some 240 such fords. Big rivers can never be waded by villagers; the
  dead wade them since 2026-11-29, soldiers since 2026-12-05 (the terrain table, *Water*). Soldiers and the dead
  wade the whole of a stream, at 30% of their pace (since 2026-11-26, the owner: "giants, and
  soldiers should not have issues with these small streams" - a giant stood for good on a
  stream's far bank, its raid beyond it): water no more than 6 px across (`WADE_WIDEST`; the
  streams run 1 to 5.6 px, rivers 7 and up), none of it deep. Villagers still cross only by
  the fords and bridges.
- **Lakes** lie in the hollows where water pools, filled to the brim with a sandy shore; a river
  runs out of each at its lowest point, and may run in. None lies near the start, high up in the
  mountains, or on the line an old road takes.
- **Ground:** low ground near water is wetter and greener, the heights drier; steep land is bare
  rock. There is no marsh (since 2026-11-23): where it lay there is grass, dirt or rock as the
  land gives.

On a small map (the tests use 512 px) there are no mountains: the start's clear ground covers it.

## Water

Water is no good and there are no wells (since 2026-12-02, the owner: "drop anything with
water ... Well can be dropped we have the fire brigade"): the good, the well the town hall was
marked with and the children's buckets are gone, and bucket lines draw from a river's or lake's
edge (see *Fire*). A save from before loads with its wells pulled down and its water passed over.
Nobody had needed water since 2026-11-20 (the owner: the well was a strange building, little
used): no villager or soldier drinks, nobody dies of thirst. (Before that: a unit a day each
household, from open water within 120 px or from the stores, filled by the wells' keepers; with
none, death by thirst.)

Water helps the fields: a farm near water gives up to 25% more, falling to nothing 200 pixels
out, and one with no water within 400 pixels gives 10% less.

A windmill's sails turn with the wind, facing into it, and it grinds from less than half as fast in
a calm to over half as fast again in a gale: about 50 flour a day. (Since 2026-12-03, the owner:
"make windmill 50% slower in producing flour", "remove the water part from the mill. name it
windmill". Before, it ground twice that, and a mill by a river was a watermill, twice as fast again.)

Workshops (bakery, smithy, smelter, weaponsmith, brewery) smoke only while someone works at them (since 2026-11-20); the hall and the alehouse always.

The wind changes through the day: its strength and its direction drift, and smoke drifts with
it.

A bridge is drafted as a wall is (since 2026-12-06, the owner's: "lets make a drag feature
instead where i drag from on side to the other"; clicked down and fitted to the water under
it before): pressed on one bank and dragged - or clicked - to the other, it lies straight
between, from the first water on the line to the last, and 6 px onto each bank past where its
whole width is out of the water (`BRIDGE_ONTO_LAND`; 3 until 2026-11-27, the owner's), so both
corners of each end rest on the bank. Wherever an end is let go - in the water, or far up the
land - it lands so. Its ends are square markers, dragged to move them; its window says how long
it is and its wood, BUILD (Enter) lays it, DROP (Esc) drops it. Laid, the tool is put away (since
2026-12-16, the owner: "you most likely just wanted to build a single bridge"): another bridge is
taken in hand again. It may cross a river, a lake or
a stream (since 2026-12-06; a stream was only waded before), over at most 160 px of water
(`BRIDGE_WATER_MOST`; 60 px of bridge before). 17 px wide (25 for the afternoon of 2026-12-06, then the owner's "30% thinner"; a save's wider bridges are laid anew at 17) - its deck between rails
on a post every fourth pixel, a tall post either side at each end with a lantern on it, lit at
night, and piers' heads in the water beside it every 20 px (the owner's "grand", 2026-12-06) -
it takes a wood and 160
work a pixel of its length (`BRIDGE_WOOD_A_PX`, `BRIDGE_WORK_A_PX`; 50 wood and 9,600 work
whatever its length before). Each end must rest on land, its corners too - or on another
bridge, so wider water is crossed by a chain of them. Paths and newcomers use bridges as soon
as they are finished, and as gladly as a road (since 2026-12-06, the owner's; at ten times
grass before, a bridge was crossed only where the water had to be, and a stream was waded
beside one).

A finished bridge has a card (none before 2026-12-06), and on it its upgrade to stone (the
owner, 2026-12-06: "upgradeable for stone for a faster walk speed"): a stone a pixel of its
length and 40 bricks, as every upgrade (`BRIDGE_STONE_A_PX`, `UPGRADE_BRICKS`), carried to it
and worked in as a mine's upgrade (*Upgrades*), 80 work a pixel of its length
(`BRIDGE_STONE_WORK_A_PX`); it stays open meanwhile. Of stone, its deck is flagstones between
parapets, its end posts stone pillars with the lanterns on them, its piers pointed cutwaters;
it is walked as a stone road (2.0 times grass, a wooden one 1.7), and the dead walk it as they
do a wooden one. Only the player's: the villagers build wooden bridges and never upgrade
them.

Villagers build a bridge only where it opens up land they cannot reach yet: straight across,
where the water is narrowest, and a short crossing counts for far more than a near one - and
never over a pond under 2,000 pixels, too small to fish, where the way round is short.

Fish live in the water: each 128-pixel square holds up to 75 in open water (60 until 2026-11-25, when the owner found docks a little weak) (fewer as there is
less water), growing back by 15% of that a day except in winter. A dock fishes the water within
200 pixels of the tip of its pier, always where there are most - its boats go out to that water -
and lands nothing once those waters are fished out; docks close together share and empty the same water, so crowding
them gains nothing. From late summer into early autumn the salmon run: every dock lands three
times as much, and the water is not emptied. Fishers go out in boats on open water: each walks
out along the dock's deck and pier to their own boat, rows from its mooring out to the water the
dock last fished, a pixel a tick, catches nothing on the way, rows back when the boat is full or
the day is done, and walks back ashore - so water far out is fished more slowly. A boat keeps to
the water it set out for until it is back; under a bridge it passes beneath the deck, hidden by it (since 2026-12-01, the owner's: drawn over it before). A boat with nobody out lies moored by the pier. A
fisher out in the boat is not called to other work until back ashore. Pointing at a dock rings
its waters.

Old roads run from gates at the map's edges, winding in wide sweeps and tighter bends, in to the
middle of the map, where they all cross: one from each side but the sea's, each through the pass
the mountains leave along its line.
They are worn paths, six pixels across, as worn as a path gets when the map is made (since
2026-11-18; before, they were packed for good and nothing could be built on them): as quick to
walk as any well-trodden road, built on and walked over like any ground, no tree on them while
they are worn - and they fade back to grass, and in time to forest, where nobody walks them. Roads never run
through water, and they bridge it as little as they can:
- Of 24 ways each road could wind, it takes the one with least water to cross, and never one over
  a mountain. Each bridge counts
  as much as 225 px of extra road, and a long one more than in proportion to its length, so a
  road would rather wind round, and would rather bridge a stream twice than a lake once.
- Where it meets water it first looks for a way round on dry land within 640 px. It goes round
  if that way is no more than four times as long as the way across.
- Where it must cross, it looks up to 180 px along both banks for the narrowest place, and an
  old wooden bridge, thirteen pixels wide, carries it straight across there.

On the fjord coast maps of seeds 1 and 2 that is 24 bridges over 340 px of water, the longest 28 px, many of
them over thin streams (14 over 265 px in the valley with its bay, 2026-11-17); before these rules six roads made 63 bridges over
5,177 px. Newcomers arrive by them, so the town's paths join them early.

Forest is slower to walk through and hides whoever is under the trees. Ground that has been
walked before is faster, and the more it has been walked the faster: up to 70% on a road worn
as far as it goes. Routes are drawn to it, so paths that are used get used more.

Cart wheels wear ruts into the ground: two thin lines either side of the way a cart goes, a little
darker and wetter than the road. One cart leaves nothing to see; ruts show where carts keep
coming, broken and deeper in some places than others, and fill in again within days once the
carts stop. Carts keep closer to the line of their way than walkers do, so their wheels run in
the same ruts. In snow the ruts are slush; after rain
they hold puddles. Ruts are only to look at: they change nobody's way or pace.

Trees grow back on land that is left alone, and foresters plant the ground they felled on their
planting days. A planting day ends when the last felled spot is planted: with wood still wanted
they fell again for the rest of it (since 2026-11-28; before, they stood at the hut's door till
the next morning). A sapling takes 40 days to become a full-grown tree (two years before
2026-12-04), and nobody fells it for its wood till then - only to clear the ground for a building, a
field or a camp. A sapling is set on ground walked over now and then, but not on a path, and dies
only once a path is worn over it.
Felling tidies the crowns round the hole: scraps of crown under 6 pixels left standing come down
too (saplings stay), and the new edge is shaded as a crown's edge is.

The land rises and falls: slopes are shaded faintly, lit from the north-west, and snow settles
on the heights first and lies there longest. Every roof face is shaded by the way it faces a light in the north-west. Buildings and trees
throw shadows that follow the clock like an hour hand: north at noon, south at six in the
morning, west at nine, east at three in the afternoon; long when the sun is low, short at
midday, none at night.

## Buildings

You mark a site at any position and any of 24 angles: `Q`/`E` turn the building in hand 15 degrees a
press, and on while held (the mouse wheel only zooms), `F` flips it front to back (its door
to the other side, mirrored), and pressing and dragging aims the door (a drag of 40 screen px or
more from where the mouse went down; a click that slips, or the view moving, turns nothing).
Nothing is turned for you but a house beside others, which settles into their row (`J` turns that off,
Shift while it is held), and a tower set on a wall. Villagers build it in stages, using up wood as they
go; with no wood the work stops. **A site is staked out** from the moment it is marked till it stands (the owner, 2026-12-06: a building going up had no edge to see, least of all painted): a pale dashed cord round its footprint and a stake at every corner, in both looks; from far off the cord alone. In the painted world (since 2026-12-08) the cord, the stakes and the marks of a building in hand are drawn smooth, straight along a turned building, not in steps of the world's pixels. Trees felled to clear a site count toward its timber. Building takes
time: a house is under half a day's work for three people, and the trades' buildings, stores and bridges
take two to four times as long.

The bottom of the screen is the build menu, on a panel of its own: a row of categories (homes,
harvest - the farm, the forager, the hunter's lodge and the fishery - kitchens, resources - the
forester, the clay pit, the quarries and mines, the hay cutter and the sheep farm - industry, storage -
the barn, the large yard, the yard, the hauler (just above the armory since 2026-11-25, the owner; first before;
the trading post next to it till 2026-11-26), the armory, the arrow supply and the explosive storage
(the small barn and small yard were taken out on 2026-11-22, the owner: not worth
having; a yard of half the size is back since 2026-12-03, his too) - town (the town planner first since 2026-11-25, the owner; last in it CLEAR, the tool that pulls buildings down: with it, a building under
the cursor is marked red, the line under it says CLICK TO PULL DOWN and the building's name in
place of its card - since 2026-11-24, the owner's: it was missed; over the town hall, THE TOWN
HALL STAYS. While the tool is in hand a bold red cross is drawn on the cursor itself, wherever
it is over the world, larger over a building a click pulls down; and its button is red, with
that cross for its picture, deeper red once it is in hand - the owner, 2026-11-24: the pick's
picture beside the cursor was too discreet, "a strong X at least"; what a building pulled down
leaves: *Pulled down, a stack*, below) - arms - the
weapon makers, the leatherworker, the makers of powder, cannons and shells, the stone circle and the
training ground - and military; the war stable, first there from
2026-11-21, dropped 2026-11-26 with its riders), each
with a picture; when the screen is too narrow for them all at full width, each tab is only as
wide as its picture and name; every building is shown by a picture of what it is
for - a mug for the alehouse, a fish for the dock, an anvil for the smithy; clicking one opens its
buildings above it. One the stores cannot pay for has its name in the warning colour. Pointing at one opens its
card: its cost by the goods' icons (wood, and stone and bricks where it takes them - a figure the
stores lack in warning colour), a clock and the hours it takes to build, and the most who build it
at once; how many it houses or employs; what it makes as its own card's band shows it - every
batch it can make side by side, what goes in > what comes out by the goods' icons and how many
(since 2026-11-25, the owner's: words before) - a garrison's the troops it
hires the same way, a villager and each recruit's kit from the stores > the troop by its picture:
a sword and a shield > a swordsman, a bow and 60 arrows > a bowman, a wooden spear and a wooden shield >
a militiaman (since 2026-12-01, the owner's: words before); and its description. No building has a key
of its own but the town hall, `1`: a tab's key opens its list, and a digit picks from it.

**Locked buildings** (since 2026-11-20, the owner's). Some buildings can be marked only once a
building they need stands somewhere in the town - finished, or only marked as a site. Until then
the button is dimmed, its card says what to build first in red, and clicking it or pressing its
key leaves the tool down and says so ("BUILD A HAY CUTTER BEFORE A HORSE FARM"). The villagers are
held to the same: they found none of a locked kind, and found what it needs first when they want
one (a hay cutter for a horse farm, a clay pit for a brick kiln, a tannery for a
leatherworker). Pulling down the last of what a building needs locks it again.

Where the needed building must be built, not only marked (a horse farm's hay cutter, a smelter's
iron mine, a smithy's smelter), the player with its site standing is told to finish it ("FINISH
THE IRON MINE BEFORE A SMELTER", since 2026-11-27).

**No building waits for a day** (since 2026-12-01, the owner: "Iron mine should not be locked to
a timestamp, no building should be locked to a timestamp"). Every building opens as soon as what it
needs stands (the table below), for the player and the villagers alike, raids on or off. From
2026-11-27 *iron arms came with the waves*: while the raids were on, an iron mine waited for 4
days before the first wave (day 16 on DEFAULT, the first day of its autumn: "OPENS BEFORE THE FIRST
WAVE") and a weaponsmith for the wave's day (20), the button dimmed and saying in how many days;
the ballista and mail waited for the third wave's day (32) till earlier on 2026-12-01 ("i dont
like artificial locks").

**Iron step by step** (since 2026-11-29, the owner's: "unlock iron mine once the coal mine is
built, when iron mine is built unlock smelter, then unlock the smith and weapon smith"): each
opens the moment the one before it is built, a site not enough, for the player and the villagers
alike - an iron mine once a coal mine stands, a smelter once an iron mine does, a smithy and a
weaponsmith once a smelter does (the weaponsmith a woodwright and a brick kiln too).

The ballista is open from the start, the fletcher and the woodwright once a forester is marked; the
garrison once a weaponsmith or a fletcher is built (since 2026-12-01; the militia hall, gone
2026-11-30, was open from the start). Headless scenes and tests may turn the locks off (`locks_off`).

| Building | Needs one of |
|---|---|
| Stone quarries, coal and iron mines, charcoal burner, clay pit | forester (the industry starts with one, 2026-11-21); coal and iron mines a stone quarry too (2026-11-26) |
| Iron mine | and a coal mine built (since 2026-11-29, the owner's; its site was enough from 2026-11-27: "coal mine must be placed before the iron mine"); the villagers mark one first even with a charcoal burner for coal |
| Horse farm | forester, and a hay cutter built (since 2026-11-26; before, its site was enough) |
| Windmill | farm |
| Bakery | windmill |
| Brewery | farm |
| Alehouse | brewery |
| Pig farm | farm |
| Smelter | forester, an iron mine built (since 2026-11-27; its site was enough before), a coal mine or charcoal burner, and a brick kiln (since 2026-11-25); 30 bricks (20 before the 30% rise, since 2026-11-26; 10 till then) |
| Smithy | forester, a smelter built (since 2026-11-27; its site was enough before), and a brick kiln (since 2026-11-25) |
| Weaponsmith | forester, woodwright, brick kiln and a smelter built (the smelter since 2026-11-29, *Iron step by step*; the first wave's day from 2026-11-27 till then), the first three since 2026-11-26 (the owner's: the woodwright makes the militia's wooden arms; a forester alone earlier that day, a smelter and a brick kiln 2026-11-25 to 26) |
| Woodwright, fletcher (the arrowsmith), carpenter, mason | forester |
| Armory | weaponsmith or woodwright |
| Garrison | a weaponsmith or a fletcher built |
| Arrow supply | arrowsmith |
| Tannery | forester, and a hunter's lodge, sheep farm or pig farm |
| Mushroom farm | forester (since 2026-12-02) |
| Leatherworker | tannery |
| Spinner | forester, and a sheep farm (since 2026-11-29) |
| Weaver | forester, and a spinner (since 2026-11-29; a sheep farm from 2026-11-27, a farm or a sheep farm before) |
| Brick kiln | forester, and a clay pit |
| Sulphur quarry | a brick kiln and a smelter built |
| Black powder maker | a sulphur quarry built |
| Cannon maker | a smelter and a black powder maker built |
| Bomb forge, crystal mine | a black powder maker built |
| Explosive storage | black powder maker |
| Powder mine | a black powder maker built |
| Cannon tower | cannon maker |
| Stone circle | a crystal mine built |
| Mage tower | a stone circle built |
| Thunder mortar | a mage tower and a cannon maker built |

Everything else is open from the start.

Each kind has its own outline so it can be recognised at a glance.

| Building | Keys (tab, entry) | Shape | Workers | Cost | What it does |
|---|---|---|---|---|---|
| Town hall | `1` (first) | Cross of tiled roofs within coursed stone walls, windows lit at night, benches by the door | - (guards till 2026-12-09) | 0 | The centre. It stores nothing since 2026-11-29 (the owner: its capacity is the stores' around it, each clicked for its own; until then it kept about 4,700 food, barley, water and barrels). Only one. Marking it marks no well with it (it did, beside its door, till 2026-12-02); a barn and a storage yard stand with it in the back corners of the cross (two yards until 2026-11-29): the barn, facing away from the hall, holds the settlers' 1,000 food, their hay and barrels, the yard their wood. Clicked, it opens only the town plan (since 2026-11-29). It raises the militia (since 2026-12-04) and bowmen (since 2026-12-07) from the town's stores; the hall's bowmen fill their quivers at the yard once out, the hall keeping no arrows. Its own fire burns coal or wood from the stores nearest |
| House | `< 1` | 19 px square, roofed by its tier (since 2026-11-19: thatch, wood shingles, clay tiles; before, thatch or shingles at random), in one of three shapes: an L - a gabled house across the back and a gabled wing down to the door, a garden bed in the corner between; a T - the same house across the back and the wing down the middle, beds in both front corners; or narrow and gabled, a bed all down one side (mirrored for some). The plot is the same square for all. Windows in its walls lit at night; a porch with a bench and a firewood box; a kitchen garden behind it - beside it only where the ground behind mostly does not grow and no home stands within 46 px (since 2026-11-23; before, on whichever side had the most free ground that grows) - fenced where it meets a road or path; some have crates stacked behind, a rain barrel and a washing line | — | 20 wood | One household: two adults, up to three children. Its garden gives a unit of food every second day in summer and autumn; a third more with the L's corner bed, half again with the T's two, twice as much with the narrow house's side bed. The garden follows the year (since 2026-12-08, the owner: "slowly die during the fall and completely be gone during winter as nothing grows"): bare beds at the start of spring, its plants coming up one by one and growing through spring, full all summer, browning, shrivelling and gone one by one through autumn, bare earth all winter. Only its look: the food is as above. Pointing at it shows its grown-ups and what is wrong; its card, clicked open, its roof's tier too, the alehouse it drinks at, each kind of food it holds and its fuel |
| Farm | `Z 1` | Planked barn, hay bales before its door, a round silo and a shingled shed: every farm alike since 2026-11-25 (the owner), the silo at the barn's side and the shed behind it, as the ghost shows it (before, the silo at one side or behind and the shed at the other side or behind, whichever fitted the ground best; farms standing in older saves keep theirs). By the shed a water barrel, always, and two to four crates and barrels | 4 | 35 wood | Sows and reaps the ground around it |
| Fire pit | `< 3` | Embers in a bed of ash within a ring of coursed stone, four benches round it to sit on | — | 5 stone | A neighbourhood's meeting place; burns a log a day, two in autumn and winter |
| Barn (once warehouse) | `B 1` | Long shed under one shingled gable along its length (since 2026-12-06, the owner's: planked in bays between beams till then, which read as a floor seen from inside), crates and barrels by the door | — | 40 wood | Stores food and its makings, and nothing else (the owner, 2026-11-22, "to make it distinct from the yard": until then every good): forage, meat, fish, bread, potatoes, wheat, flour, honey, ale, hay, and the barrels food is kept in. 1,000 items in all, one to an item - all forage, or half and half of two, and so on - and besides that 4 hand carts and 2 horse carts (since 2026-11-21; before, a limit for each good all at once, 5,066 in all). What an older game's barn holds of other goods stays until it is used. Barrels add room for forage, meat, fish and ale as in any store. People eat at the nearest store Crates before the door, as many as it is full, in the colours of what it holds. |
| Large yard (the storage yard till 2026-12-03, and still called that elsewhere here) | `B 2` | A yard of trodden earth, flat as a path, edged all round by planks laid on it (since 2026-12-06, the owner's; a low wooden rail with a gate gap in front till then), in six squares of crates, each crate showing what is in it - but coal and iron ore tipped out in a round heap in the middle of its square, small, middling or filling it as the square fills (since 2026-11-21: in crates they read as progress bars), the ore grey (rust-brown before, which read as dirt) (a post at each corner and no rail before 2026-11-18) | — | 15 wood | Stores whatever a barn does not - materials, tools, cloth, arms; no food, drink, hay or barrels (since 2026-11-22: until then anything but forage, bread, meat, fish and water, so wheat, flour, potatoes, ale and hay fitted in both): 600 items in all, one to an item, shared by whatever it holds - 600 wood if nothing else, 300 each of two goods - and besides that 2 hand carts and a horse cart (since 2026-11-21, the owner: until then each good had room of its own in squares of space - a log 4, coal 2, a cart 20 - so a yard held 300 wood or 600 coal, and its capacity read 15,320). Its card's CAPACITY is what it holds of the 600. Drawn in six squares, a hundred to a square: wood, stone, coal and ore each in squares of their own, the rest in crates. People step in from any side to fetch and stack, but nobody takes a way across one (it costs eight times grass to walk), and a yard boxed in by others is reached across them. Quick to build. Placing one, its outline shows no door stub: it is walked into from any side (since 2026-12-06, the owner's; the yard too) |
| Yard | `B 3` | A large yard one row deep: three squares of crates within the same planks | — | 10 wood | Half a large yard (since 2026-12-03, the owner's): 300 items in all, of the same goods, and a hand cart besides. The player's to place: the villagers mark out large yards |
| Alehouse | `< 4` | An inn on a town house's plot (since 2026-11-21, the owner's), in one of three shapes: a hall with a round stone tower under a red tiled cap at a back corner; a hall with a gabled wing running back at one side; or a hall with a plank lean-to at one side and a shingled kitchen behind. Before it one row of four tables with benches and a lantern at each front corner; down its free side - the one its tower, wing or lean-to is not on - two more tables and two more lanterns (since 2026-12-02, the owner's: "2 sides of the buildign can be tables"); windows lit at night. The player's alehouses take the shapes in turn, the blueprint showing which; the villagers' the one that fits best | — | 30 wood | Seats 24 drinkers of an evening (16 till 2026-12-02), a third of the grown villagers of the houses within a 20 s walk, another third each evening (since 2026-12-03) - an hour longer than the rest stay up (`INN_LATE`, since 2026-11-24: the inns are the last places astir, past midnight for some). Ale is carried to it, up to 40 (10 till 2026-12-03). Who has drunk there works 5% faster for 3 days (*Bonuses*); the soldiers of a garrison within that walk go there too, and fight harder for it (since 2026-12-03; by having an alehouse near till then). (It lodged 4 travellers a night till 2026-12-02, when the tavern - 32 seats, 20 beds and a hitching rail - and the travellers went: the owner's.) |
| Market | `< 5` | A single striped stall with a row of stock behind it - two crates between two barrels - no wider than the stall. The villagers set them up one by one (since 2026-11-25, the owner; before in pairs, 15 px apart), close among the houses (on a kitchen garden or its fence if need be) | 1 | 30 wood | Hands out food to the houses within 250 px; haulers stock it from the stores while a stall is minded. While its keeper is there, its counter shows the foods the town holds most of. |
| Windmill | `X 3` | Round tower under a red tiled cap, with a shed; its white sails turn at its side; sacks of grain by the door | 2 | 40 wood | Grinds grain to flour, five at a time (since 2026-12-01, the owner's: "make the mill batch produce flour in 5 instead of 1"; one at a time before): a batch takes five times as long, so the flour a day is the same, and comes out five together. Before its shed a sack bay: the millers carry grain from it in at the door, are out of sight a while at the stones, and come out with the flour. Its bay shows the grain sacks waiting and the flour sacks ground, side by side. **It works with every store full** (since 2026-12-01, the owner: "If i dont priorityze the building they dont work in it", 2,830 food in storage): the room for its flour counts what taking the barns' grain frees, as a barn's room is shared by all it holds. Till then a town whose barns were full of food had no room for flour, the mill had no work, and after a day its places went - 300 grain beside it. The same holds for every workshop whose input and output share a barn's or a yard's room (bakery, smelter, spinner, tannery, leatherworker, tile kiln) |
| Bakery | `X 4` | Shingled house with a glowing oven of coursed stone behind, firewood stacked beside it | 2 | 35 wood | Bakes two of flour and a unit of coal into three loaves (the coal since 2026-12-01, the owner's: "make bakery take flour + coal to make bread"): no coal, no bread - the flour waits. A batch takes 336 ticks (120 till 2026-12-02, the owner: "half the production of a bakery per day"; 240 till 2026-12-03, the owner: "40% longer to produce a single batch"): a full bakery bakes 58 loaves a day of 39 flour and 19 coal, about four fifths of a windmill's flour. Haulers keep it a day's coal, as the smelter's; the villagers count each bakery as a hearth when they ask whether coal is short (a charcoal burner). Its oven stands beside the bakehouse with a work floor before its mouth: firewood stacked by the oven, a kneading table and a cooling rack. The bakers set loaves on the rack, feed the oven, work the peel at its mouth and knead at the table. Loaves made stand on the rack, flour sacks by the oven. |
| Fishery (a fishing dock before 2026-11-18) | `Z 4` | Hut on the bank, a short pier out from it into the water (8 px past the landing since 2026-11-20, half what it was), and a deck of planks along the water's edge both ways from the pier, about 25 px each way, following the bends of the bank (two planks wide, railed on the water side, laid when it is finished and walked like a bridge); its two boats moored either side of the pier; barrels for the catch along the hut's side, crates of gear by the door | 2 | 30 wood | Food from the water whenever the stores have room, a catch a fisher every 214 ticks of work (300 till 2026-12-02, the owner: "fishery increase its catch by 40%"); in winter a quarter as much, the fishers standing at the pier's end over holes cut in the ice beside it, the boats upturned on the shore (since 2026-11-28, the owner; nothing in winter before); much more while the salmon run. The pier must reach open water. The player turns it by hand (Q/E) like any other building (since 2026-11-26, the owner; it turned itself until then); the villagers' own turns itself to the water: the pier out the way with the most water, the door to the land Before the hut, nets hang drying on poles and the year's catch fills the drying racks; in winter the racks are bare and the boats lie upturned on the shore beside the hut. Where there is dry ground beside the hut, it may have a smokehouse there (chosen when placed), smoking while there is a catch, outside winter. Never a way over: its deck stops 5 px short of the far bank where the river narrows, and none is built on water so narrow its pier would come within 5 px of the far bank (THE WATER IS TOO NARROW FOR A PIER; since 2026-11-24, when villagers crossed a river on one's planks) |
| Town house | `< 2` | Two-storey row house as wide as two cottages, roofed by its tier as a cottage is (it was always tiled before 2026-11-19), two chimneys, windows in its walls lit at night, a bench by the door | - | 20 wood, 20 stone | 25 people, up to 6 of them adults (since 2026-11-25, the owner's; 10 from 2026-11-21, 4 before) - the rest children; no garden. As wide as two cottages' plots side by side and as deep (39 x 19 px since 2026-11-23, two cottages and the pixel between them; 42 x 19 from 2026-11-21; 45 x 24 before). Villagers build them instead of cottages from 100 people, when there is stone. From 100 people too, two cottages side by side in a row are joined into one, two pairs at a time while the stores hold 30 wood (`JOIN_WOOD`): the wood is carried to the first and a roofer works on it as on a new roof (its card: TOWN HOUSE - JOINING); done, the second's household moves in with the first's, the second is gone and a town house stands where the two did (the household was left with the gone cottage as its home till 2026-11-24, and so with whatever was built in its place) - if it still fits there, else the work is let be. **The pair at the end of a block is joined turned** (since 2026-11-29, the owner's: "3x2 with a corner building rotated 90 deg ish (close enough, slightly off)"): where the row goes on one way from the pair and no home stands beyond it the other way, the town house goes up across the row's end - a quarter turn and 2 to 5 degrees more or less, its door to the cross street - on the outer cottage's plot and garden and a strip of the garden behind, the inner cottage's plot left as an alley into the yard; once to a block, and only where it fits with nobody's door shut, else the pair is joined as it stands (see *Blocks* under what the villagers found; [pictures](town-houses/README.md)). No stone: the town seldom keeps any |
| Hay cutter | `C 8` | A small shed under shingles, and beside it a round stack of hay (since 2026-11-20) | 2 | 15 wood | Its mowers cut the open grass 25 to 140 px round it with scythes, 5 px of grass to a unit of hay, a pixel every 12 ticks - twice a farmer's, half the hay (since 2026-12-01, the owner's: "half the production of hay by the hay cutter") - and carry it to the stores in loads of five - spring to autumn, while the stores hold less hay than the horses want (`hay_target`). Villagers found one on open ground outside the town while the horses want more hay than there is, and another for every 96 horses (24 till 2026-12-02, the owner: one in a town of 350 "produced far more than i needed"; 12 till 2026-11-30, the owner's: "decrease them by 50%, first one can stay"; three towns grown 40 days had 6 of them after their first, 14 before). One made some 50-75 hay a day before the halving; half that now, by its pace (not measured again). |
| Mushroom farm (since 2026-12-02, the owner's) | `X 1` | A low log shed under thatch, dark inside, 19 x 15 px, where the mushrooms are grown; beside it a yard of trodden earth, 15 x 15 px: two racks across its back - a pole and logs leaned on it a pixel apart, white and brown caps growing out of them - and along its front the logs it grows on stacked (as many as it holds, up to 10) and baskets of the forage picked (one for every 2). Its growers go in at the shed's door to the beds (out of sight), take a log from the stack and pick at the racks | 4 | 35 wood | Grows forage (food) on wood, all year, winter too: 2 wood into 8 forage a batch, about 3 batches a day with its four growers (`MUSHROOM_*`): 24 forage from 6 wood a day, about 6 meals a worker-day, a forager's or a dock's. It grows while the town is short of food and the barns have room, as a forager gathers (or under the player's least kept of forage); its growers fetch the wood themselves, a day's worth, and the haulers bring it too. Needs a forester. The villagers found one by the food trades (48-140 px from the hall) while the food will not last to the harvest, from 60 people, another for every 90 more (60 till 2026-12-02, the owner's), while 30 wood is to spare |
| Pig farm | `X 2` | A sty under planks and a feed shed with grain sacks at its door, as the sheep farm's; behind them a fenced pen of trodden ground, square to the farm (see the sheep farm), with a trough inside the gate, pink pigs rooting about it (since 2026-11-20), each wandering from spot to spot (since 2026-12-06) | 1 (2 till 2026-12-04) | 35 wood | Starts with 2 pigs. Each day its swineherd tends them, the pigs eat a unit of feed for every two head, carried to it - any food but meat (grain, potatoes, forage, flour, fish, bread; since 2026-11-20, before grain only), the haulers bringing whichever kind the stores hold most of, the plainest eaten first; fed, a piglet for every three head up to 12; at 12, two are slaughtered for 16 meat and a hide each (20 till 2026-12-04, 4 till 2026-11-27, the owner: "5x the pig farm" - a full pen ate more than it gave), left in its yard (which holds 60 meat) for the haulers. Unfed, the herd does not grow. Its card shows the pen: pigs 7/12. Villagers found one from 80 people, one more for every 80, while there is food but meat and the stores are short of meat. |
| Horse farm | `V 9` | Stable with a barn for hay beside it; a large fenced pen behind, square to the farm (see the sheep farm; 42 px across, 44 deep), where its horses graze in pairs and go to the hay bales; a trough and hay in front | 2 | 35 wood | Starts with a breeding pair and never lets it go. Clears the trees from its pen first, then raises a horse every 4800 ticks of work while mines lack their pair, horse carts lack horses or a garrison has raiders to mount (since 2026-12-16), and while its herd is fed. Each horse it can spare goes where it is wanted - a mine short of its pair, then a garrison's raiders - and stays there. Villagers raise one once there are 70 people and a mine. The breeders go round: hay from the stack before the stable, down the lane along the stable's side and in by the gate to fork it onto a bale, a horse groomed, and back out for water at the trough. |
| Sheep farm | `C 9` | A shearing shed under thatch and a plank fold beside it, hay at its loft door; a fenced pen behind, where the flock grazes, walking the pen together now and then and spreading to graze when it stops (since 2026-12-06; each sheep round a spot of its own before); a trough before the shed (since 2026-11-19). The pen (since 2026-11-22, round before) is as wide as the shed and fold together (35 px) and 40 deep, its near side against their backs and its far corners rounded; its gate is in its side at the shed's end, a hay rack inside it, and the lane along the shed's side, 6 px wide, is the way in | 1 (2 till 2026-12-04) | 35 wood | Starts with 4 ewes. Its shepherd clears the pen of trees first, then goes round it all year (down the lane along the shed's side and in at the gate; before 2026-11-21 stood at the front all day): hay to the rack, a sheep tended, water. While it has a shepherd, each spring day brings a lamb for every three head, up to 16; every sheep is shorn of 1 wool (since 2026-12-04, the owner's; 2 from 2026-11-27, "2x the sheep farm") every 4.5 days - twice in 9, 4 and 5 days apart (since 2026-12-02, the owner's; 6 till then, 7 till 2026-11-27), all year, each on a day of its own so a little comes every day (since 2026-11-25, the owner's: about 25 a week from a full flock; before, once a year from the first day of summer, 16 a year), as the shed has room, the wool left for the haulers; on the first day of autumn it is thinned to 12, each sheep culled giving 6 meat (3 till 2026-11-27) and a hide. Villagers found one on open ground outside the town from 60 people (one more for every 60 more) while the stores hold under 30 wool. The only sheep: farms keep none since 2026-11-19 |
| Brewery | `X 5` | Planked brewhouse with a chimney and two copper vats, barrels in front | 2 | 35 wood | Brews 2 ale from 2 honey, wheat or potatoes, filling a barrel from the stores with every batch (no barrels, no ale); ale is drunk at the alehouse first. It keeps a stack of each (a day's work) and brews from whichever it has most of at hand, so from each in turn; its card has a recipe for each (since 2026-12-03, the owner's: "brewer can have stack of both and produce both as different recipies"; honey or potatoes only before, one at a time). Its vats stand on a work floor that reaches out before the brewhouse: the brewers fetch barrels from the store by it and stir the vats from their far side. Two vats, or three in a row on a longer floor where there is room. Its barrel store shows the empty barrels waiting and the full ones brewed. |
| Carpenter | `V 2` | Planked workshop with an open lean-to of planks, barrels before the door, boards stacked at the end; before the lean-to a work floor railed on posts along its outer sides, with a log on the sawhorse (its two trestles across under it), a box in the corner by the lean-to, a bench and a cart's frame being built (the sawhorse, box and posts since 2026-12-06, the owner's). The carpenters go round it: sawing at the sawhorse, planing at the bench, hammering at the cart | 2 | 35 wood | From wood: 2 barrels from 1, a cart from 3, a horse cart from 5 - whichever the village is furthest short of, barrels first on a tie. Each grows with the people but stops at what is used (since 2026-11-18): a barrel for every 3 people, no more than 20 for each main store - the town hall and the barns, where barrels add room for food - and 4 for each brewery; a cart for every 25 people, no more than 4 and one for each logistics hauler (6 a center), and one for each workshop that fetches its own; a horse cart for every 30, no more than a logistics center's rail holds (8 a center). Before, every barn, garrison and kitchen tent wanted 20 barrels (about 300 at 130 people), and carts grew without end. It finishes what is on its benches first. Its first cart, while it has none of its own, stays there as its own hand cart, not carried to a store and brought back (since 2026-11-27, the owner) |
| Woodwright | `M 1` | The carpenter's planked workshop and lean-to, and its work floor with the sawhorse, the box and the rail on posts (a picture of its own still to be made) | 2 | 35 wood | Since 2026-11-26 (the owner's): the militia's wooden spears (1 wood) and wooden shields (2 wood), a spear and a shield for each of the militia hired and waiting for them, and kept over for one company more (10) while the town hall has places free (a garrison till 2026-12-04; since 2026-11-30, the owner: a smaller reserve - for every free place in the garrisons that day, which drained a young town's wood; the militia halls' places till then); wants no iron, so the militia can be armed by midsummer. The weaponsmith waits for one |
| Weaponsmith | `M 2` | Shingled workshop with a forge of coursed stone at its side, and a railed work yard before the forge as the smithy's, with a grindstone and a stand for mail; the smiths go round it as the smithy's do, with a turn at the grindstone | 2 | 40 wood, 30 bricks | A shield from 2 wood and an iron ingot (the iron since 2026-11-25), a sword from 2 iron and 1 coal, horse armour for raiders from 6 iron, 3 coal and 6 leather in 12 hours (since 2026-12-16), iron armour from 2 iron, 1 coal and 2 leather (the leather since 2026-12-02, the owner's; a shield took 1 leather for a few hours that day, taken off by the owner as with no hides no swordsman could be raised) - each 4 hours of a smith's work (1,200 ticks since 2026-12-02, the owner: "all take now 4h instead of 3h"; a shield 1.6 hours till then, a sword and mail 3): a full crew makes 5.4 a day, 6.2 with tools. Haulers keep it a day's leather beside its iron and coal, and a town with a weaponsmith founds a tannery as one with a leatherworker does - whichever the garrisons are furthest short of (a reserve of kit for the free places in the garrisons - of each weapon one for every tenth villager, soldiers counted, 10 at least and never more than those places (since 2026-11-23, the owner's: by the people, and no more than can be handed out; before, 20 a garrison however small the town): swords and shields for swordsmen). No spears since 2026-11-23 (the owner's: swordsmen do for the front line). Weapons come before armour (since 2026-11-18): when two are as short, the garrison's weapon before a shield and a shield before mail; and no armour - mail here, leather armour at the leatherworker's - is made at all till the stores hold 10 weapons (swords and bows), unless there are soldiers already and more than one workshop making weapons. With no garrison wanting anything, it still makes shields and swords (an arrowsmith bows) while the town holds fewer than 10 of each (`ARMS_FLOOR`, since 2026-11-20; before, a smith with iron, coal and wood stood idle). Its card names only arms, never barrels. Swords come before mail (since 2026-11-23, the owner's): no mail is made while a sword can be. It counts the iron and coal on its own shelf and in the stores, not what lies at another smith's (since 2026-11-23; before, an ingot at any smith's kept every smith's crew standing by), and of the stores' iron only what the tools do not want; with none it can have it lets its people go after a day, as any workshop with nothing to do, and takes them on again when there is. Iron and coal are brought to it only for what it makes next - none for shields, none with nothing wanted of it - and coal only once it has iron to forge. Villagers raise one from the first day of summer, as soon as what it needs is built, or once a garrison wants swordsmen's kit; another only while the stores hold iron to spare for what is short and every weaponsmith that stands has work, and no more than one for every 100 people (since 2026-11-23; before, ten stood on one smelter's iron). The player may build as many as he likes |
| Fletcher (the arrowsmith; by name since 2026-11-26) | `M 3` | Thatched workshop with a lean-to of drying racks | 2 | 40 wood | A bow from 2 wood in 4 hours of work (1,200 ticks since 2026-12-02, the owner's; 2 hours till then), a sheaf of 20 arrows from 1 wood and 1 iron - or, with no iron in store, 20 wooden arrows, fire-hardened, from 1 wood (half their hits glance off) - or a ballista bolt from 1 wood and 1 iron - whichever is furthest short (bows for the free places in the garrisons, a reserve by the people as the weaponsmith's: one for every tenth villager - and for one company more (10) while the town hall has places free, since 2026-12-07, as the woodwright's for the militia, so the villagers leave the hall's bows be; three quivers of 60 arrows in store for each bowman and each of those places; and twice the bolts the ballistas hold). Never wooden while there is iron the tools do not want, and wooden arrows in the stores are brought here, up to 4 sheaves at a time, and given iron heads: 1 iron a sheaf, no wood (since 2026-12-03, the owner's; before, they were wooden while swords or mail wanted the iron). Garrisons, towers and arrow supplies give up theirs only while they hold as many iron-headed. Since 2026-11-23 it also makes bows and arrows for the villagers once the garrisons' bows are all there (see *Villagers with bows* in [military](military.md)). Villagers raise one from the fourth day of summer, or once a garrison wants bowmen's kit; another only while arrows or bows are short and every arrowsmith has work, and no more than one for every 150 people (since 2026-11-23; before, four to six stood by one archery range) The lean-to is a floor: drying racks of shafts along its back, the fletching bench along its far side, where the arrowsmiths sit whittling. It never has a test lane (removed 2026-11-20: it looked like a dock's pier or a bridge). |
| Armory | `B 5` | Tiled stone house with thick walls | - | 40 wood, 30 stone | Stores arms and armour only, plenty of them (200 of each, 600 sheaves of arrows), and gathers them from the other stores. Villagers raise one from 100 people, once there is a garrison |
| Arrow supply | `B 6` | A covered box of arrows, as big as a market stall | - | 15 wood | Stores 600 arrows (30 sheaves) where the bowmen will want them - iron-headed and wooden sharing the one box since 2026-11-26 (the owner; 600 of each before), its card counting by the arrow (it said 60, the sheaves of both kinds), and gathers them from the stores. Yours to place only, like walls |
| Explosive storage | `B 7` | A shed of stone under tiles and beside it a railed yard, 24 x 18 px together - twice an arrow supply each way; the barrels of powder and the shells it holds lie in the yard | - | 20 wood, 20 stone | Stores 100 fire shells and 20 barrels of black powder where the cannon towers will want them - and 40 thunder shells (magic, since 2026-12-01) - and gathers them from the stores, as an arrow supply does arrows. Without one they lie in the yards as any good does. Only once a black powder maker is marked. Yours to place only |

Arrows are kept by the sheaf of 20 but shown by the arrow (since 2026-11-24, the owner's): on cards,
the statistics, the goods tables, the build menu ("MAKES 20 ARROWS FROM 1 WOOD"), the haulers' lines and
a carrier's note, and an order typed at an arrowsmith is arrows, rounded up to whole sheaves
(`Cargo::shown`, `Cargo::unshown`).
| Leatherworker | `M 4` | Shingled workshop with a rack of poles, cut leather hung on it; before the rack a railed work floor with a cutting table, leather laid out on it, and a sewing bench. The workers go round it: leather from the rack, cutting at the table, sewing at the bench | 2 | 35 wood | Leather armour from 2 leather (from the tannery), for every bowman without armour and the free places in the garrisons (the reserve by the people, as the weaponsmith's), and on order (its card's ORDER row, since 2026-12-16) - nothing else (since 2026-11-30, the owner's: coats are the weaver's; from 2026-11-19 it made coats of leather and wool, and from 2026-11-25 plain leather clothes, while no garrison wanted armour). Villagers raise one once a garrison wants it and there is leather or hides |
| Black powder maker | `M 5` | A stone house under tiles; at its side the round stone trough of its edge-runner mill, black with powder, the runner's beam across it | 2 | 50 wood, 40 stone, 60 bricks, 20 iron ingots | **Black powder** (since 2026-11-30, the owner's; [black-powder-plan.md](black-powder-plan.md)). Makes a barrel of black powder of 2 sulphur carried to it, and 3 coal and a barrel from the stores: 1,080 ticks of work, six barrels a day with both at it - while the town holds fewer than 50 (`POWDER_KEEP`; 10 till 2026-12-01, the owner: "Black powder minimum target can be 50"). An explosive storage holds 20 of them; the rest lie in the storage yards. Only once a sulphur mine is built. Its hands fetch for it with a hand cart as a smith's do. Yours to place only |
| Cannon maker | `M 6` | A foundry under tiles within stone walls; at one side its round furnace, embers in ash; at the other a small railed yard, a cannon on trestles at its back, where the cannons cast wait | 3 | 60 wood, 40 stone, 40 bricks, 30 iron ingots | Casts a cannon of 35 iron ingots carried to it, and 20 wood and 50 coal from the stores, in **2 days** of its three founders' work (the owner: "1 cannon a day ... maybe even 2 days is better") - while the town holds fewer than 2 (`CANNON_KEEP`). It keeps the material of two (70 ingots, 40 wood, 100 coal; the owner: "can hold material for 2 cannons at a time"). Between casts its founders fetch it all themselves, with its hand cart - while the cart is out with one, the others wait at the foundry rather than go by hand - and begin the next cannon only once it is full, or nothing more is to be had (since 2026-11-30, the owner's: till then they began with what was there, topping up only below half). With cannons enough in the town they fetch nothing. A cannon is what a cannon tower is built with. Only once a smelter and a black powder maker are built. Yours to place only |
| Bomb forge | `M 7` | A forge under shingles, its stone hearth at the side | 2 | 40 wood, 40 stone, 40 bricks | Makes 4 fire shells of 4 iron ingots carried to it and a barrel of black powder from the stores: 1,080 ticks of work, 24 shells a day with both at it - while the town holds fewer than 60 (`SHELL_KEEP`). Fire shells are what a cannon tower shoots. **Thunder shells** (magic, since 2026-12-01): once a thunder mortar is marked, it makes 2 of 4 iron ingots, a barrel of powder and a rune stone in the same time - first, while the town holds fewer than 16 and a mortar's store for each built and a rune stone is to be had - and keeps 2 rune stones in hand while it does. Only once a black powder maker is built. Yours to place only |
| Stone circle | `M 8` | A ring of trodden earth 48 px across (30 till 2026-12-01; the owner: "make the stones larger, even the site can be alot larger"), eight standing stones round it with the way in at its front: hewn slabs about 7 px by 6, each a little turned and of its own size, pale on the side toward the light and dark on the far one, each with its own rune cut in it and painted red (the owner's: "like painted rune carvings are painted nowdays") - algiz, raido, gebo, berkano, othala, thurisaz, fehu, eihwaz; an altar slab in the middle, 10 px by 6, a red crystal stood on it; by night the runes and the crystal glow red | 4 (rune keepers) | 20 wood, 120 stone, 10 crystals | **Magic** (since 2026-12-01; [magic-plan.md](magic-plan.md)): infuses a blue crystal and a stone into a red rune stone (a unit of ale, not the stone, till 2026-12-03), for the mage tower and the thunder mortar - about 6 a day with its four keepers (measured on its own: 20 in 3 days, 19 before it was made larger). Its keepers fetch the crystals; haulers keep it a day's stone. They work while the town holds fewer than 20 rune stones (`RUNE_KEEP`), going round the ring: carving at a stone and at the altar. By day, as any workshop (the plan's night shift was left out: `magic-plan.md`). Needs a crystal mine built first; only the player places one |
| Tannery | `V 5` | A long plank shed; beside it a work floor with six barrels in three pairs - lime water (white), then red and brown tan liquor - a scraping beam, the hides waiting, the leather made and the wood for the bark; across the shed a frame of hides stretched to dry. The tanners go along the open side of the vats: a hide from the pile, into the lime, the hair scraped off on the beam, into one tan vat and the other, stirring, and the leather stacked | 2 | 35 wood | 3 leather from 3 hides and 1 wood (its bark makes the tan liquor; the wood is carried to it), every hide there is while the stores have room for the leather (until 2026-11-20 it stopped at 20 leather in store, its workers let go with hides waiting). Villagers raise one once there is a leatherworker, or a weaver and someone with nothing warm by spring (for the coats' leather; since 2026-11-30), and hides to tan |
| Spinner | `V 6` | A small cottage under thatch; in a lean-to at its side the spinning wheel, rim and spokes, the raw wool heaped before it (since 2026-11-29) | 2 | 35 wood | Spins a unit of wool into a unit of yarn, wool first, then hemp, about 15 a day (34 till 2026-12-04), all year, while the weaver will want the yarn: 2 for each coat or set of clothes still to be made and 10 more (until 2026-11-30 it left 10 wool in store for the leatherworker's coats). Villagers found one once a sheep farm stands, there is wool or hemp to spin, and someone will have nothing warm by spring |
| Weaver | `V 7` | A small cottage under thatch; in a lean-to at its side the loom, its frame round the warp and the undyed cloth woven so far (since 2026-11-19) | 2 | 35 wood | Weaves warm coats and plain ones (since 2026-11-30, the owner's: "warm coat should always be produced first over cloath"): a warm coat from 2 yarn and a unit of leather (brought to it), while there is leather and fewer warm coats in store than people without one (since 2026-12-03; only of leather the armour did not want till then), else a plain coat from 2 yarn. It works while there are warm coats to weave, or while the stores hold fewer coats of both kinds together than the people who will have none by spring, and 10 more, or than the least kept (see *The least kept in store*). Villagers found one once the stores hold 10 yarn and someone will have no warm coat |
| Clay pit | `C 2` | Two work sheds under thatch side by side - tools, and the clay cut to blocks - and behind them the square pit (22 px), dug earth round its rim and the wet clay cut in streaks, its corners rounded; its diggers work from the pit's sides and stack at the sheds' doors (square with two sheds since 2026-11-20; round with one shed before) | 2 | 15 wood | Digs clay 5 at a time, every 1,200 ticks of work (since 2026-11-26; a unit every 240 before - the same pace) while the stores hold under 40. Must stand by water - river, lake or sea water within 40 px of it ("A CLAY PIT MUST STAND BY WATER"; since 2026-11-30, the owner's: within 8 px till 2026-11-26, then anywhere, and the villagers dug one among the farms). Villagers found one at the shore nearest the town hall inside any planner's build area, its dug end toward the water, and none while no shore there has room (since 2026-11-30; their search had set the square pit's dug end out over the water nearly everywhere since it was made square on 2026-11-20, so the pit had mostly gone by the town; before, within 1,280 px of the hall - 640 till 2026-11-26, 320 before that - and with no shore so near, by the town). While one is being placed the whole screen is dotted, every third pixel each way: green where the ground could take a building and water lies within about 42 px - a pit with its middle there stands by water - and faint red on other land, nothing over water and mountains (since 2026-11-30, the owner's; turned to the water a pit may stand a little past the last green dot, so the ghost has the last word) - the first as soon as the first days that are the player's are over - standing by the sixth day of spring (since 2026-11-26, the owner's; before, only once bricks were wanted: from the first day of summer, or once there was an iron mine, a house of tier 2 or a kiln) |
| Brick kiln (tile kiln until 2026-11-25) | `V 8` | A workshop under red clay tiles; at one side a round brick kiln - a rim of stone, a ring of mortar, the smoke hole and the fire mouth glowing in front - at the other racks of tiles drying (since 2026-11-19) | 2 | 35 wood, 20 stone | Fires 2 clay into 2 bricks (roof tiles until 2026-11-25, the owner's) every 720 ticks of work (360 till 2026-12-02, the owner: "brick kiln, half the production speed"), with a unit of coal a batch (of wood till 2026-12-02, the owner: "use coal instead of weed to burn"; it stands idle without), while the stores hold fewer bricks than the houses earning tiled roofs and the sites built of bricks (a smithy 15, a smelter or a weaponsmith 30) still want, and 30 more (10 until 2026-11-26: now enough for the smelter, smithy and weaponsmith at once) - and **80 at least** (since 2026-12-01, the owner: "We want more bricks produced by default, like atleast 80"; 40, or 0.3 a head, till then). Villagers found one - ahead of the town's other sites, with no stone in store needed, its site waiting for it - once there is an iron mine or a house of tier 2, and two from the first day of summer, the player's counted (since 2026-11-26, the owner's; before, one, only with 15 stone in store, late in the order) |
| Garrison | `, 1` | Long hall with stone gable ends, a yard with a row of pells behind | - | 65 wood | Raises companies of swordsmen (sword and shield), who are the front line, of bowmen, and of raiders (since 2026-12-16: heavy cavalry with sword, shield, a bow and 20 arrows and a horse from the horse farm that eats a hay a day; they charge through the dead and wheel about to charge again, [military](military.md)) (the militia at the town hall since 2026-12-04, the owner's; here from 2026-11-30 till then); up to 60 in a company, as many companies as you like. One garrison for both since 2026-11-26 (the owner's; a bowmen's and a swordsmen's before), and for the militia since 2026-11-30 (the owner's: "add militia - takes wood spear and wood shield, + leather armor if available (but not needed)"; a militia hall of their own from 2026-11-26 till then, its shield only if there were any - the hall is gone, and one in an older save is left out on loading, with its soldiers). The militia: a wooden spear and a wooden shield each, and leather armour (never iron) if the stores have it, taken as any soldier betters their kit; a weaker front line than swordsmen, one blow every 2.7 s (a swordsman one every 1.8 s), the spear reaching 6.5 px (a sword 5); the shield takes a blow more, leather one more. (Since 2026-12-01, the owner: "Make swordsmen weaker right now they tear thru the enemy like paper" - both swung every 1.4 s till then, a swordsman for two blows; measured with the `swords` scenario: 10 militia in leather with wooden shields, drilled, against 20 skeletons, 6 or 7 stand after 13 s, 9 or 10 after 7 s before.) Only once a weaponsmith or a fletcher is built (since 2026-12-01, the owner's: BUILD A WEAPONSMITH OR A FLETCHER BEFORE A GARRISON, FINISH THE ... while only a site stands; a war stable first 2026-11-24 to 26, open from the start between). Click it for its panel: the size of a new company (`-` `+`, five at a click; one at the town hall, Ctrl five, Shift ten, since 2026-12-07), then a row for each troop as a smith's recipe - what a recruit takes, with what its store holds (red short of the company being hired), `>` the troop, and its `HIRE` (since 2026-11-26) - its companies (an eye at the end of each row takes the view to it, close up), and its rally point (see [military](military.md)); keeps the three troops' kit and its soldiers' food |
| Stone wall | `. 2` | A stone wall 16 px across along a smooth curve, casting a shadow: battlements along the face toward the dead (a merlon every other three pixels), a flagstone walkway, masonry on the inside | - | 20 stone a section | The only wall since 2026-11-23 (the owner took the wooden wall out, to keep it simple: an earthwork with a palisade, 10 wood a section, which the dead climbed at a crawl). Drawn out with markers: with the tool in hand a square round the cursor shows where it would start; press there and drag (or click) to where its first length ends; from then on the next length is drawn on to the cursor, fainter, and each click ends one there, so a wall is drawn out length after length, end to end. **One wall through all its points** (since 2026-12-07, the owner's; till then a wall to each length, each choosing its own face and laid with stairs of its own at both ends): straight between the points, each point between its ends rounded - the bend starts up to 40 px before the point and ends as far after - and where it turns by more than 60 degrees (or its lengths there are too short to round), it keeps its corner at the point and a round stone turret 22 px across stands on it: of the wall, built and mended with it, the walkway through it, no crew - so soldiers on the wall walk its whole length, round every bend and corner. A gatehouse a road asks for stands clear of a turret. A tower in hand over a turret is set exactly on it, its door in the corner's inside (since 2026-12-07), and is crewed and manned as any tower on a wall. **A wall added onto another gets a small tower on the join** (the owner, 2026-12-07: a long wall, then a U added to it): the same turret, whole, where a wall's end sits on another wall along its length - at any angle - and where it runs on from another wall's end at a turn sharper than 60 degrees; none where it carries straight on. The wall already standing is never opened for it: its stones there are laid anew as the turret's, at once, and the rest of the turret goes up with the new wall. Pulled down again, the added wall leaves the other as it was. A tower in hand goes exactly onto such a turret too, its door on the standing wall's inside (into the corner beside the added wall, where that stands on the inside). Walls joined in a save from before get their turrets when it is loaded. The painted window shows the turrets as the pixel art does. Every point it runs through has a square to drag - a joint dragged takes both its lengths along - and each length a diamond halfway along: dragged, the diamond becomes a point of the wall, a square. A right click on a length drawn out puts a square there, on the wall; a right click on a square takes it away. The squares breathe, 5 px across and 7 by turns, and the marker under the cursor or in hand stands at 7, twice as thick and brighter. An end's square dragged onto the other end closes the wall into a ring. With the cursor on a length already drawn out, as on one of its markers, no next length is offered and a click ends none there (since 2026-11-23, the owner's): move off the wall to carry it on. Nothing is laid until it is built from its window (since 2026-11-23, the owner's): from the first length on a window above the build bar shows its length and the stone it takes, and in red why it cannot be built, if it cannot, and how the markers work - DRAG A SQUARE OR A DIAMOND - RIGHT CLICK ADDS OR TAKES A SQUARE (the markers told since 2026-11-26, the owner's); its BUILD (or Enter) builds all of it at once - greyed while it cannot be built - FLIP (or F) turns the whole wall to face the other way, and DROP (or Esc) drops it. A right click no longer builds it (2026-11-22 to 23 it did; before, one length at a time). The square round the cursor is red where no wall can start - the mountains, water, a building, the map's edge. Taking the wall in hand closes the build list, as every building does - by a key of its own too (since 2026-11-23). While the wall, a gatehouse, a tower, a ballista or wall stairs are in hand, every wall, standing or drawn out, shows which way it faces: a white dot, 2 x 2 px, before each killing slit of its battlements on the side toward the dead (since 2026-11-24, the owner's; until then a white line along the safe side); and a white bar at each way in - the foot of each stair up to the walkway and each gatehouse's inner door. The ghost shows the very pixels it will lay (red where something is in the way) and its gatehouses; a note shows only when it cannot be built, and why. Any length (up to 640 px until 2026-11-25), cut into sections about 32 px long, each a building of its own (so one clubbed down leaves its neighbours whole). An end within 12 px of another wall joins it exactly; an end within 24 px of rock or water is carried into it and 6 px further, filling the pocket between, so no gap is left (rock and water wider than a river are never built on). Where a road crosses it a gatehouse goes in by itself. One side of it faces the dead from end to end (since 2026-12-07, the owner's: "all faces should be the same direction"): by itself, the face of the wall its end runs on from; a ring's, outward; else the side away from the middle of the village along most of its length. FLIP in its window, or F, turns all of it (till then F turned each length from the side it had chosen for itself). Going up, each section is a trench with the wall rising along it from one end. The way up to the walkway is wall stairs, on its inside, each set there by the player (the next row; since 2026-12-07 a wall is laid with none - till then with a stair by each gatehouse put in with it, near each end and none more than 96 px from the next). The wall's card says how many lead up it - STONE WALL - 2 WAYS UP BY STAIRS, or, with none, STONE WALL - NO WAY UP: SET WALL STAIRS ON IT - and its line in the build menu, 20 STONE A SECTION - WALL STAIRS LEAD UP. Nobody walks through it - the living and the soldiers go by the gatehouses. Soldiers go up by the stairs when their company is moved onto the wall, and hold there out of reach of the dead below (see [military](military.md)). Skeletons climb it where their way leads over it: 20 s at its foot, then over it at their walking pace (since 2026-11-29, the owner's). It stops giants, hounds and the bloated as a building does. A giant clubs a section down to its trench and walks through, and the builders raise the section again before anything else once the dead are gone from it ([military](military.md)). It crosses a river up to 60 px wide, standing in it (since 2026-11-23, the owner's; `WALL_WATER_SPAN`, as far as the longest bridge): wider water and the sea are left out of it, the wall laid on either bank (refused until 2026-11-25). An end near the river it crosses is no longer turned back along the wall into it. Since 2026-11-25 (the owner: "it should allow pretty much any layout") nothing about its shape is refused: any length, any bend, across mountains and wider water (left out, they shut the way themselves), over buildings, fences and bridges (left standing, the wall on either side of them; a gatehouse is not set in where it would stand on one) - so a pass of any width can be walled off from face to face. Only within 32 px of the map's edge is it refused. Until then it was refused over buildings, across a bridge, across wider water or mountains between its ends, bent tighter than 12 px or shorter than 24 px. Yours to place only |
| Moat | `. 3` | Water between muddy banks, 15 px across (10 until 2026-11-30, the owner: "50% thicker"; one dug before keeps its width), along a line before the wall | - | 0 | Click a wall to dig it along the whole of it, outside, 2 px out from its face, a gap left before each gatehouse; or draw it as a wall is drawn (its ends carried into rock or water the same way, a gap left where a road crosses). Everyone wades it, slowly (30% of their pace): the dead, and since 2026-11-30 villagers, their carts and soldiers too (the owner: "make it so normal soldiers, and npcs can walk across moats slowly") - the living only where the way round is some three times as long. Nothing burns it. Yours to place only. See [military](military.md) |
| Stakes | `. 5` | A band of sharpened stakes in churned earth, 15 px across, along a line before the wall | - | 5 wood a section | Since 2026-12-04 (the owner's). Click a wall to lay them along the whole of it, 24 px out from its face - outside a moat - with a gap before each gatehouse; or draw them as a wall is drawn. The dead do not see them: each that goes in is slowed to 30% and takes a wound (a skeleton has 3). A section lasts 20 wounds, a giant tramples five at a step; worn through it is raised again as a broken wall is, and the mason mends it. The town's own are only slowed |
| Powder mine | `. 6` | A barrel's lid in a patch of dug earth, 5 px across | - | 1 barrel of black powder | Since 2026-12-04 (the owner's). Goes off with three or more of the dead within 10 px, as a fire shell does where it lands; harms nothing of the town's. Its blast sets off every other mine whose middle is within those 10 px, a quarter of a second later, and so on from mine to mine. The 10 px show as a ring, placing one or pointing at one. It has no door: mines may lie side by side. Once the dead have gone it is marked out and dug in anew, for another barrel |
| Gatehouse | `. 4` | A passage of trodden earth through the wall between two stone piers, its leaves swung back against them at both faces, a stone tower either side standing proud of both faces, battlements round it (of stone as its wall since 2026-11-29, the owner: "the wall gate needs to be stone"; of timber till then); since 2026-11-30 (the owner: "make the gate house in stone and not wood, visually ... add corner stones or protruding corners like the tower has") its top laid in dressed stone, courses 3 px deep with their joints staggered (lines straight across had read as planks), outlined dark, and a pale corner stone 6 px square standing out at each of its four corners as a tower's bastions do (gatehouses raised before keep their look); the way worn in on both sides | - | 30 stone | Put in by itself wherever a road crosses a wall as it is laid (crossings within 48 px are one); or cut into a wall by hand where it is clicked (not within 16 px of its ends, nor on another). 24 px along the wall. The living pass through from either side; the dead stop at it and batter it till it falls; a giant clubs it down, and it is raised again as a broken wall section is. Yours to place only |
| Tower | `, 2` | A stone platform 22 px square, flagstones within battlements, the ladder's hatch in the middle, standing well proud of a wall on every side; a square bastion of coursed stone at each corner and a box at the middle of each edge but the door's, further out still (of stone since 2026-11-30, the owner's: of planks within a parapet of stakes, on log bastions, till then) | - | 80 wood, 40 stone, 10 iron ingots | **Of stone: it does not burn** - the dead tear at it and giants club it, as before, but nothing sets it alight (since 2026-11-30). **No skeleton harms it**, anywhere - only a giant's club, as it does the wall - and none is drawn to it: they go for the wall and climb it, and for the town (since 2026-11-30, the owner: "make sure that skeletons dont attack tower, make sure the only attack wals and climbns them"; earlier that day skeletons tore at it from on the wall or the town's side, and before then from anywhere). Manned by its own crew, 0 to 10 bowmen set by the `CREW` slider on its panel (since 2026-11-26; `STAFF TOWER`, all 10, and `DISBAND` before; 4 places until 2026-11-25); the places the crew leaves open go to the grown villagers hiding in it from the dead, who shoot from them (then to the town guards on duty, till they were dropped on 2026-12-09). With no crew, 10 bowmen of a company posted within 60 px take them all. 10 bows on top - at the platform's corners, then on the bastions and boxes round it, none by the door - shooting 1.95 times as far (175 px; half as far again until 2026-11-24), each once every 50 ticks on a beat of their own - and all of them at once the moment the dead come into reach of a tower that had none in it for 50 ticks (since 2026-11-30, the owner: "make tower bowmen shoot their first arrow immediately"; before, each waited for their beat, up to 49 ticks). **A tower trains with its own crew** (since 2026-11-30, the owner: "if a tower is staffed, make it train like the training yard, but over a year"): each of its crew holds a tenth of its training, and after a year (`TOWER_TRAIN_TICKS`, 32 days) a full crew of 10 has the arrows shot from it hit 50% harder (`TRAIN_MOST`, as a soldier after 16 days at a training ground), in step before - a crew of 5 no more than half of that, of 1 a tenth. **Crew let go take their share with them**, an empty tower has none, and new crew come untrained (since 2026-12-01, the owner: "if you remove staff from arrow tower then that tower will lose that training level, if completely emypty all training is lost, if 1 stay max training will be 10% if it was 100% when fully staffed"); guards, villagers and bowmen posted by it shoot with its training but add none (anyone up on it counted till then, and the tower kept it whoever left); kept by the tower, lost with it; a trained soldier on it shoots with the better of their own training and the tower's; damage only, no defence. Its panel: a gear and 40%, TRAINED 40% - +20% DAMAGE in its tip; under its crew and store, as pictures and figures, **its kills a day** charted as a workplace's goods, a skull by seven bars (since 2026-11-30, the owner's - every shot from it counts, its crew's, the guards', a posted company's; a ballista's and a cannon tower's panel the same). Villagers running from crows make for a shelter within its reach. Pointed at, or with its card open, every tower's reach is ringed. Keeps 3000 arrows (5 times what its archers carry; 1200 for 4) and 10 bows, and gathers them. Set down by a wall it goes onto it, its door inside, the walkway running through it - onto a wall still to be built too (since 2026-11-22: until then SOMETHING IS IN THE WAY). While it is placed its range shows as a ring (since 2026-11-23; a ballista's too). From the first winter the villagers raise them too, where the houses stand thickest: one for every 12 houses, none within 150 px of another (since 2026-11-26, the owner's) |
| Ballista | `, 3` | A bolt-thrower on an octagonal tower of stone, 25 px across its faces: battlements round a floor of flagstones, the ladder's hatch by the door - its bow turned to its aim (the owner, 2026-11-30: an octagon; on a tower's square platform and bastions till then, of planks till earlier that day; a low 13 px platform of its own before 2026-11-22). Set down by a wall it goes onto it as a tower does, built or not | - | 40 wood, 40 stone | **Of stone: it does not burn**, as a tower (since 2026-11-30). **No skeleton harms it**, anywhere - only a giant's club, as it does the wall - and none is drawn to it: they go for the wall and climb it, and for the town (since 2026-11-30, the owner: "make sure that skeletons dont attack tower, make sure the only attack wals and climbns them"; earlier that day skeletons tore at it from on the wall or the town's side, and before then from anywhere). Worked by soldiers, never the guards: its own crew of two (`STAFF BALLISTA`), or two of a company posted by it (one alone at half pace). It shoots bolts carried to it from the arrowsmith at the nearest giant within 270 px (180 until 2026-11-24), else the nearest of the dead: 10 a bolt. On the build menu under *Military*. See [military](military.md) |
| Training ground | `M 9` | A fenced square of trodden earth (45 px), a low rail on posts round it, open at the gate in front: a row of eight pells bound in straw across its back, a rack of spears behind them, a butt of straw in each back corner and a red banner by the gate (since 2026-11-27) | - | 40 wood, 20 stone | The owner, 2026-11-27: "a training site, an open area: when a garrison is close they train - 16 days of training for max efficiency, 50% more defence and damage, gradual: 10% training, 5% more". Only the player builds one; open from the start. By day (waking to evening, the dead not near the town) the soldiers at home in a garrison within a 20 s walk of it (`TRAIN_WALK_SECS`, along the way, as an inn's walk; the nearest if more) come out of the front door, walk there and drill in rows of eight facing the pells, up to 64 at once (`TRAIN_PLACES`); the rest drill in their own yard as before. At evening they walk home; called out, they go to their company from the ground. A day's drill there is a day of training (`Soldier::trained`), kept as long as they are soldiers; after 16 (`TRAIN_DAYS`) they strike 50% harder and take 50% more blows to fell (`TRAIN_MOST`), in step before: 10% trained, 5% more. Damage: a hit of n points gives n x the bonus more on average (whole points, and one more with the chance of what is left over), the alehouse's 10% added on. Defence: a blow is turned aside with a chance of bonus / (1 + bonus), so it takes 1 + bonus as many to fell them. Companies out at their post do not drill; tower and ballista crews never do (a tower trains itself instead, over a year staffed: see Tower). **Fighting trains too, slowly, into the same 16 days** (since 2026-12-06, the owner: "if any troop engages an enemy they get skill points automatically like the training yard, even staying close to combat gives training points ... a slow progress"): every tick a soldier strikes or shoots at the dead (within 3 s of their last blow or shot) counts as a tick of drill; out within 90 px of the dead without fighting, half of that; and each of the dead they fell, by blade or by their own arrow, an hour of drill. A swordsman in the front of a company that beats 40 skeletons gains about a third of a day, those in the rows behind a few hundredths. Any soldier out in the world learns so - a company's, a tower's crew (their own training; the better of theirs and the tower's counts, as for a bowman posted on it) - not those indoors or asleep in a tent; trained up, they learn no more. Its card: how many drill there of 64 and for how many garrisons; a garrison's panel says whether one is in reach and how far its soldiers are trained (a company's order menu said how far its own were until 2026-11-30) |
| Wall stairs | `. 1` | A flight of stone steps lying along the wall's inner face - 14 px along it, 5 px out from it, a kerb on its open side and a landing at its head, level with the walkway | - | 5 stone | The owner, 2026-12-07: "remove the ramparts, make it a wall access, a stone structure"; "let all stairs be placed by the player to give him max freedom. stairs up on the wall can be along the wall". **The way up onto a wall - the only one.** A wall is laid with no stairs (since 2026-12-07; till then with a timber stair each side of a gatehouse, near each end and every 96 px between, and *ramparts* - the same stair, 10 wood - set between them): every flight is set on it by the player, and a stretch of walkway with none cannot be manned (NO STAIRS UP TO THAT PART OF THE WALL - BUILD WALL STAIRS THERE). With wall stairs in hand, click the wall (or within their depth of it): they go on its inside at the place along it nearest the click, lying along it, and the ghost shows where, its foot marked white; `F` turns them to rise the other way along the wall. Only on a wall (WALL STAIRS GO ON A WALL) - sections built or still going up, from the flight's foot to its head - not within 11 px of its end (TOO NEAR THE END OF THE WALL) or of a corner's turret (TOO NEAR A CORNER OF THE WALL), clear of the stairs it has, feet and all (THE WALL HAS STAIRS THERE ALREADY), not where a gatehouse or tower has taken the wall's place, not inside a bend too tight for the flight (THE WALL BENDS TOO TIGHTLY THERE), and with their steps, their foot and the ground between on open ground (SOMETHING IS IN THE WAY) - which a road is: where they go is yours to say. A site of their own that the builders raise (1,280 ticks of work, as a fire pit), from their foot to their head; standing, they are of the wall. A company sent onto the wall marches to the foot of the nearest stairs on its stretch - on the ground 3 px before the lowest step, 8 px out from the wall - and each soldier steps in to the wall, goes up the flight along it at half pace, and at its head steps across onto the walkway; they come down the same way. Nothing burns them and the dead do not go for them (they climb them as they climbed the timber ones). **Stairs come down alone** (since 2026-11-30, the owner: "allow the destruction of ramparts up onto the wall during construction and after just if the player want to change the layout"): CLEAR over them marks them red and says CLICK TO PULL DOWN THE STAIRS; a click takes them alone, built or going up, and the wall stands as it was - built, their stone is left in a stack. Pulled down, their stair is the wall's no more; a wall's section pulled down takes the stairs whose middle or head is on it along, and a gatehouse or tower set over them takes them out (a section clubbed down by a giant is raised again, and the stairs on it stand meanwhile, leading nowhere). Only the player builds them; open from the start. Their card: WALL STAIRS - THE WAY UP ONTO THE WALL. **An older save** keeps the timber stairs its walls were laid with and its ramparts, and they are climbed as they were - straight out from the wall, 6 px by 6 - and come down alone as these do. In the code the kind is still `Kind::Rampart` |
| Cannon tower | `, 4` | A round tower of stone, 26 px across: battlements round a floor of flagstones, the ladder's hatch by the door; on it a black cannon on an oak carriage, turned to where it last shot, its crew of four round it | crew 4 | 40 wood, 40 stone, 10 iron ingots, 1 cannon | **Black powder** (since 2026-11-30, the owner's "new end game weapon"; [black-powder-plan.md](black-powder-plan.md)). Worked by its own crew of four (`STAFF CANNON TOWER`; no kit, as a ballista's), or four of a company posted by it; never the guards. It shoots **fire shells**, carried to it from the bomb forge (12 kept, and 8 meals), at **the middle of the densest of the dead on the ground** within 324 px - a fifth beyond a ballista - led by how they are moving: where a shell lands the dead within 10 px take 6 - the ten nearest of them, no more (a skeleton, an armoured one, a bloated one and a hound fall; a necromancer and a giant are hurt) - and a **wave of fire** grows out from there to 14 px in 0.4 seconds (2 till 2026-12-04), the first ten of the dead it reaches taking 2 (16 and 28 px till 2026-11-30, the owner: 12 and 20, then 10 and 18, then 14 late that day). Nothing of yours is harmed. Loaded again in 12 seconds with all four at it (16 till 2026-12-04; with two, 24). It never shoots at fewer than three - a giant alone is the ballistas' - nor at crows. Of stone: it does not burn. Set down by a wall it goes onto it as a tower does. Its reach is ringed as a ballista's. **No skeleton harms it**, anywhere - only a giant's club, as it does the wall - and none is drawn to it: they go for the wall and climb it, and for the town (since 2026-11-30, the owner: "make sure that skeletons dont attack tower, make sure the only attack wals and climbns them"; earlier that day skeletons tore at it from on the wall or the town's side, and before then from anywhere). Measured (2026-11-30, the rings at 10 and 18 px): a shell fells 7 or 8 of the dead coming in close order and about 9 at a wall; 3 cannon towers on the wall felled 298 of 300 (32 shells) and 6 felled 815 of 1,000 with their 72 shells, none brought down (843 with the rings at 12 and 20) - but with 13 giants among the thousand, the giants clubbed all six down 2,500 to 4,000 ticks after the first of the dead came to the wall, after 67 shells and 675 felled. Only once a cannon maker is marked; the cannon is carried to its site and built in last. Raids halt 354 px out while black powder is on, 30 px beyond its reach. Yours to place only |
| Mage tower | `, 5` | A round tower of stone, as the cannon tower, 23 px across: battlements with a red rune cut in every few stones, a floor of flagstones, the hatch by the door, a red crystal in its middle; round it five rune stones, grey with a red rune each, every fifth of a turn, none before the door. Its runes and crystal glow red by night. Its mage stands robed in red with a staff before the crystal, and raises it as it casts | 1 (the mage) | 30 wood, 50 stone, 30 bricks, 10 iron ingots, 5 rune stones | **Magic** (since 2026-12-01; [magic-plan.md](magic-plan.md)): chain lightning. Its own mage (STAFF MAGE TOWER) casts every 12 s, 300 px, at a necromancer in reach first, then crows, then the nearest of the dead - never a giant alone. The bolt does 4 to the first and jumps up to 5 times, each to the nearest of the dead not yet struck within 20 px of the last, 3 to each - a giant or a crow too. A rune stone from its store is good for 5 bolts; it keeps 6 and pulls them. Of stone: it does not burn, and no skeleton harms it, only a giant's club (as every tower: since 2026-11-30). Set by a wall, it goes onto it. Measured (the `mage` scenario): against 48 skeletons in close order, a necromancer behind and 6 crows, 18 bolts felled 63 (the necromancer's risen among them), the first four 6 each, the necromancer at the tenth, every crow; 4 rune stones. Needs a stone circle built first; only the player places one |
| Thunder mortar | `, 6` | A low round emplacement of stone, 26 px across, a red rune in every few of its stones, flagstones within and in the middle the squat iron mortar, its black bore up; its crew of six round it, three a side. As it shoots its bore flares and a red flash rings it; its shell goes up high on an arc over its shadow, a red spark at its heart | 6 | 40 wood, 60 stone, 80 bricks, 20 iron ingots, 2 cannons, 5 rune stones | **Magic, the top weapon** (since 2026-12-01; [magic-plan.md](magic-plan.md)): stands behind the wall - never on it - and lobs thunder shells over it, 324 px (the cannon's), every 30 s with its crew of six (STAFF THUNDER MORTAR; or six of a company posted by it), slower with fewer. It aims as the cannon at the middle of the fullest blast, six of the dead at the least, a giant worth three. Where a shell lands, the 20 nearest within 16 px take 8 - the giants among them first, and 40 each, a giant felled - a wave of fire grows to 26 px (2 to the first 20 it reaches), and four forks of lightning go out from the burst, each to the nearest of the dead its quarter of the way round beyond the blast and on three jumps, 3 to each. Keeps 8 thunder shells and pulls them. Of stone, it does not burn. Measured (the `mortar` scenario): 96 skeletons and 2 giants in close order, 5 shells felled 91 - 25, 23, 25, 11, 7. Needs a mage tower and a cannon maker built first; only the player places one |
| Kitchen tent | - | A long tent of canvas on its ridge pole, the pot over a fire in stones at its open end | - | 0 | A company's camp's store (food, ale, arrows, hay), pitched by its soldiers with the camp; emptied by haulers and taken down when the camp is left. Not yours to place. See [military](military.md) |
| Tent | - | Canvas over a ridge pole, its door toward the camp fire | - | 0 | Sleeps 2 soldiers of a company in camp. Pitched and struck by them in moments. Not yours to place |
| Camp fire | - | Embers on ash in a ring of loose stones | - | 0 | Lit at night with a log from the camp's wood pile; the tents of a camp stand round it, facing it. Not yours to place |
| Wood pile | - | One square of stacked firewood | - | 0 | Keeps 10 wood for a camp's fires, felled by its soldiers and brought by haulers. Not yours to place |
| Hauler (until 2026-11-20 the logistics center) | `B 4` | A long cart shed under planks with a stable behind, a hitching rail on posts before it with hay set out under it, spare horses tied there (up to eight); at its side the cart yard, open ground where its horse carts stand in rows, their shafts empty (its horses stand at the rail; until 2026-11-29 a horse was drawn in every cart's shafts, horses that were not there); its door is in the cart yard, so its haulers take up and set down their carts where they stand | 6 | 65 wood | Six haulers of its own (four until 2026-11-24, the owner's; since 2026-11-20): first in the work order, filled before any other trade, never let go for want of work, no temps (until then two staff and up to four temps from the jobless). Its card (since 2026-11-21) shows its haulers as any workplace's workers - pinned, the most allowed set with - and + - and an upgrade: for 80 wood, 40 stone and 40 bricks (`LOGISTICS_UPGRADE`; 40 and 20 till 2026-11-27, no bricks till the same day; 100 gold until 2026-11-26 - see *Upgrades* below), twice the haulers (12; 8 until 2026-11-24); then, under HAULING IN THE TOWN, the loads waiting across the whole town (how many urgent), its haulers at work of all the centers' haulers, and MORE HAULERS WANTED in red while loads wait and no hauler is free for one (else ENOUGH HAULERS) - the sign to build another or upgrade. Before, it showed no workers at all (its staff and temps lines were never reached: a center gets a store's card). The haulers do nothing but carry - never build: one hired while building leaves the site - each setting out with a cart or a horse cart from here; keeps carts, horse carts and hay - room for 12 carts, 12 horse carts (8 until 2026-11-24: one for each of an upgraded center's haulers) and 60 hay (`LOGISTICS_STORE`) - (and gathers them - horse carts fetched one at a time, since 2026-11-21: before, with room for fewer than a load of them, it never pulled the carpenter's from the yards, so it got no horses and its haulers walked). While any of them waits for a load, villagers without work leave the loads to them and build, fell or forage instead (since 2026-11-18). A hauler with no cart goes to the center for one only while it has one to take - a hand cart, or a horse cart with a fed horse to draw it (horse carts with no horses once kept the haulers walking back for them all day); with none there it takes a hand cart left at another store (one carried off by a hauler drawn to other work); away from the center, never a horse cart. One back at the center by day with an empty hand cart trades it for a horse cart as soon as a fed horse is free to draw one (since 2026-11-29, the owner's: hay carried in after they had set out left them with hand carts all day). Every empty cart comes back here: anyone else's horse cart as soon as its load is delivered, its own haulers' carts of both kinds at the end of the day while it has room Its hay for the horses is stacked in a corner of the cart yard. Its horses not fed at dawn (no hay there yet) are fed as soon as enough hay has been carried in, so its horse carts can go out the same day (since 2026-11-19; before, they waited for the next dawn); fed so, they count among the spare horses at once). No more horse carts are out at a time than there are fed spare horses (since 2026-11-24: a horse come to a center already fed that morning once drew one unfed; a hauler then takes a hand cart). Its haulers also take horse carts of arrows out to bowmen in the field, a cart to a company, when their quivers are half empty and no store is within their run (since 2026-12-16; *Supply carts* in [military](military.md)). No ring round it, pointed at or placed (since 2026-11-26, the owner's; a store's ring before). Placing one, its cart yard shows as a dotted area, as an alehouse's drinking yard does, the building itself filled (since 2026-12-06, the owner's) |
| Smithy | `V 1` | Soot-banded workshop with a glowing stone forge at its side, and before the forge a work yard of trodden earth with a low rail, open toward the door: the anvil in the middle, the quenching trough at the far side, coal by the forge, the rack for bars and tools along the front. The smiths go round it - a bar from the rack, the bellows, the anvil (sparks fly), the trough, the rack - the second half a round behind, striking at the anvil's other side. The walking is only to look at: tools are made as fast as ever | 2 | 35 wood, 20 stone, 15 bricks | Forges two tools from an iron ingot, while the stores hold fewer than the places of work want, or than the least kept (see *The least kept in store*) Its work yard stands before the forge, or beyond it where there is room (chosen by free ground when placed). Bars of iron to work and tools made lie on the rack. |
| Smelter | `V 3` | A soot-banded plank workshop and a round furnace of coursed stone at its side, the glow at its mouth; before the furnace a railed work floor with heaps of ore, coal and slag. The smelters go round it: ore from its heap, the bellows, coal from its heap, the bellows | 2 | 35 wood, 20 stone, 30 bricks | Smelts an iron ingot from a unit of iron ore and one of coal (the coal carried to it), five at a batch (since 2026-11-21: five ore and five coal in, five ingots out, at the same pace as before). Out of either, its smelters fetch it themselves from the nearest store - or straight from a mine's yard or a charcoal burner's kiln, as do all workshops for their input and supplies (iron for the smiths, wood for the tannery). Ingots are the iron every smith works Ingots made are stacked by the slag. |
| Charcoal burner | `V 4` | A canvas tent, and behind it the kiln: a wide circle of blackened earth, the wood stacked on it as high as it is filled; once lit a smouldering mound of turf with embers breathing through and smoke rising for days; burned out, a heap of coal | 1 | 15 wood | Its burner fells the trees about it and stacks the wood in the kiln, 50 wood. Full, the kiln is lit and burns on its own for 2 days (4 till 2026-12-02, the owner: "produce coal in 2 days, but same output"), then leaves 50 coal - a unit for every unit of wood (25 till 2026-12-02, the owner: "make wood to coal 1 to 1 ratio") - which waits at the kiln for carts to fetch, to the last of it: it is lit again only once empty (since 2026-12-05 the haulers fetch less than a load there too; one left with 1 to 4 coal - a smith had fetched one itself - stood cold for good). While it burns or holds coal it wants nobody: its burner is let go to other work |
| Fire brigade | `N 3` | A cart house under red clay tiles, a round stone cistern at its side, and before it its fire wagon - a red horse cart with a water tank, its horse in the shafts - while it is home (a hand cart with a barrel till it has a horse) | 0 | 30 wood | One fire wagon for any fire - the nearest brigade with its wagon home goes, however far (since 2026-11-30; within 400 px till then; see *Fire*): the 15 nearest the brigade run to it, one drives it there, all put the fire out from it, no bucket line and no water near needed. Keeps one horse, fed hay. Nobody works there. (Pointed at when placing, the reach of every brigade was ringed from 2026-11-22 till 2026-11-30.) |
| Town planner | `N 1` | A square office of stone under a hipped tile roof, and out of the middle of its back wall a round room under a cap tiled in rings, a banner at its top | 1 | 30 wood | The villagers mark out buildings of their own only inside its build area - the hall has none since 2026-11-27 (see *The build area and its zones*): how wide, and how much of homes, farmland, workshops and stores goes there, are set on its panel - its site's too, pinned, so everything can be set in one go before it is built, though nothing takes hold until it is (since 2026-11-25, the owner's; the panel says TAKES HOLD ONCE BUILT). One clerk sits in it, last in the work order - for the look of it: the area counts as soon as the office stands. Only the player builds one (since 2026-11-23, the owner's). |
| Bridge | `N 2` | Plank deck 25 pixels wide (17 before 2026-12-06) between rails on posts, a tall post with a lantern at each corner, lit at night, piers in the water beside it; dragged from bank to bank. Upgraded, of stone: flagstones between parapets, stone pillars, cutwaters | — | A wood a pixel of its length (from 16) | Over rivers, lakes and streams; walked as a road. Upgraded on its card to stone, walked as a stone road |
| Paving yard | `N 4` | A tool shed under shingles, and behind it a railed yard of trodden earth: three stacks of setts in coursed rows and a heap of sand; menu picture by PixelLab | — | 30 wood, 15 stone | Sets stone a day aside for the stone roads on its panel, 10 to begin with, 0 to 100 (since 2026-11-27, the owner's: the town plan's ROADS slider till then); no roads are paved without one. Its card charts the stone it used each of the last seven days, today's so far last (since 2026-12-01, the owner's). The player's alone (see *Stone roads*) |
| Mason | `N 5` | A lodge under shingles, and at its side an open yard with stacks of wood, stone, bricks and iron ingots and two horse carts; menu picture by PixelLab | 4 | 20 wood, 25 stone, 5 iron ingots | Mends what is damaged, then builds, and else helps where it can; 30% faster with tools (see *The mason*). Upgraded on its card (since 2026-12-16, the owner's), twice the masons (8) for twice its own cost and 20 bricks - 40 wood, 50 stone, 10 iron ingots, 20 bricks (`MASON_UPGRADE`; the one upgrade with fewer than 40 bricks) - brought and built in as any upgrade, nothing built on; its yard and its two horse carts stay as they are |
| Forester | `C 1` | Shingled cabin, and beside it the cutting line under a long shingled roof, its ridge along it (since 2026-12-06, the owner's; logs laid end to end between rows of poles till then); a woodpile behind the cabin and a round chopping block before it | 4 (2 before 2026-11-19) | 25 wood | Fells trees, as far away as it takes, and replants; its foresters fell and chop up 30% slower than other work goes (since 2026-11-25, the owner's: about 28% less wood from a hut, its walks unhurried as before); chops up only trees lying in its own felling - within 160 px of the hut, or no farther than its nearest standing tree (since 2026-11-19; before, every forester went for the nearest felled tree within 1,500 px, so all crowded into the first forester's area): two days felling, then a day planting (since 2026-11-18; the huts' days staggered). Felling leaves the ground bare; the hut remembers its last 40 spots felled, and on the planting day its foresters set three saplings round each and fell nothing - done once all are planted. It plants instead of felling while the wood would have nowhere to go (the stores full of wood, or those within 240 px of the hut), and fells instead of planting while the town has under half the wood it aims for. Once the town has the wood it aims for, a hut with felled ground left keeps its foresters planting it, day after day, though the plan wants no more wood; once all of it is planted they are let go to other work (since 2026-11-19; before, the plan let them go and the ground stayed bare). Its hand cart carries the logs in: once ten wait, a forester pushes up to three loads to a store. No horse. **Its foresters clear the loose stones round it** (since 2026-11-29, the owner's): after every 8 trees they fell (`FORESTER_STONE_EVERY`), the next one out mines the nearest stone within 150 px of the hut (`FORESTER_STONE_REACH`) instead - one at a time, the turn kept till the stone is mined - and carries it to a store; with no room for stone in any store, onto a pile at the hut (up to 40) for the haulers. Once none lies within reach, they only fell. **Two modes on its card** (since 2026-11-30, the owner's): CUT & PLANT, every hut's at first and all the above, or CLEAR CUT: it fells as the town wants wood and never plants - no planting day, and once the wood is in its foresters go to other work and the ground stays bare (trees still seed themselves on it, as anywhere). The hut keeps noting its last 40 spots felled either way, so set back to CUT & PLANT it plants those |
| Forager | `Z 2` | Thatched round hut and a tent of hides, two baskets by the door - berries and mushrooms | 2 | 15 wood | Roams the woods within 250 px of the hut for mushrooms, berries and roots (food); not in winter, when there is nothing to gather. They grow only under trees, so a hut among fields, grass or houses finds little or nothing. Huts whose 250 px areas overlap share what grows there, as docks share their water: a second hut beside the first adds little (the owner, 2026-11-20). Placing one, or pointing at one, shows its area as a gold ring, and the other foragers' areas paler; placing one also says how good the spot is (since 2026-11-21): EFFICIENCY 63% - the share of its area under trees, woods another hut also works counted at its share, so 100% is all woods and its own - and how many others it shares with. A hunter's lodge the same |
| Hunter's lodge | `Z 3` | A log cabin under shingles, a frame of hides stretched to dry beside it, and by the door a rack of meat smoking over a low fire | 2 | 15 wood | Its hunters hunt within 250 px of the lodge, all year, under trees only: game lives in the woods, so a lodge among fields, grass or houses brings in little or nothing, and lodges whose areas overlap share the game (the owner, 2026-11-20: hunters do not stack; three side by side make about 1.25 times one). Placing one, or pointing at one, shows its area as a gold ring, and the other lodges' areas paler (a fishery likewise, 200 px round its pier's tip). Small game: 1 and 2 meat a kill by turns, and a hide from about every other kill. They carry their kills home to the lodge, where the meat and hides wait for the haulers, and stop while 36 meat waits there |
| Stone quarry | `C 3` | An open pit (since 2026-12-06, the owner's: "a "quarry" open pit like design for stone", in place of the shaft house it shared with the coal and iron mines): squared and cut down in two steps, pale fresh-cut faces with the joints of the blocks taken out, cut blocks lying on the ledge and the floor; at its side a derrick, its mast, two legs and its boom out over the pit to a hanging block, the windlass beside it; the yard of dressed blocks, the tool shed, the banker stones by the yard, the spoil heap out past the derrick (clear of the way to the windlass); past the shed a fenced horse gin round a pole, and a pen with hay and a trough | 4 | 40 wood | Digs stone at a stone node. Its quarrymen work at fixed places (since 2026-12-06, the owner's: "have npc work on fixed sites"; `QUARRY_SPOTS`, `Kind::fixed_places`), each all day at the spot of their place among their workmates: one cutting with the pick at the face on the pit's floor, one winding the derrick's windlass, one dressing blocks at a banker stone, one cutting at the face on the ledge; upgraded, the next four: two more cutting, a second dresser and one at the lip by the derrick. The pit is walked (`world::floor`), its blocks and the boom overhead too. Before, the miners went round as a coal mine's still do: down the shaft (out of sight), the ore cart pushed along the track to the yard and tipped, down again, a turn with the pick at the spoil heap. Same footprint, cost, pace and yard. What they dig comes up into the yard five units at a time (`MINE_BATCH`, since 2026-11-21, the owner: the card's ring fills over the batch), at the same pace as before; the units of a batch dug so far count against the yard's room. Four miners since 2026-11-24 (the owner's; three before): each digs at their own pace, so a mine digs a third more, and its yard holds 20 units (`MINE_YARD_SLOTS`: four slots of five, drawn two by two; 15 in three slots before), so it fills no sooner. Coal and iron mines alike. |
| Coal mine | `C 4` | Stone shaft house round the shaft, ore yard, headframe with its spoked wheel, tool shed; an ore cart and pit props in front, crates of stone at the side; past the shed a fenced horse gin round a pole, and a pen with hay and a trough | 4 | 30 wood, 40 stone | Digs coal at a coal node, three times as fast as a stone or iron mine digs. Its ore yard stands at one side of the front, before the tool shed, a track to it from the shaft door. The miners go round: down the shaft (out of sight), the ore cart pushed along the track and tipped into the yard, down again, and a turn with the pick at the spoil heap before the shaft house. Needs a stone quarry first, marked or built (since 2026-11-26, the owner's) |
| Iron mine | `C 5` | Stone shaft house round the shaft, ore yard, headframe with its spoked wheel, tool shed; an ore cart and pit props in front, crates of stone at the side; past the shed a fenced horse gin round a pole, and a pen with hay and a trough | 4 | 30 wood, 40 stone, 10 bricks | Digs iron ore at an iron node, for the smelter Its ore yard stands at one side of the front, before the tool shed, a track to it from the shaft door. The miners go round: down the shaft (out of sight), the ore cart pushed along the track and tipped into the yard, down again, and a turn with the pick at the spoil heap before the shaft house. Needs a stone quarry first, marked or built (since 2026-11-26, the owner's), and a coal mine built |
| Sulphur quarry (sulphur mine until 2026-11-30) | `C 6` | An open quarry, the sulphur pit its middle (since 2026-11-30, the owner's: "make it a quary and auto lock it to the round hole, make that part of the design, support buildigns around"): the dark hole, its wall stepped down in terraces - lit on the side the light falls on - the yellow crust round the lip, and over the front lip a timber hoist, its drum and the rope down into the pit; the sulphur yard at its front corner, a track to it from the hoist; the miners' hut and the tool shed at one side, the horse gin and its pen at the other; upgraded, two sheds behind the pit. A shaft house over the pit as the other mines till then | 4 | 60 wood, 60 stone, 80 bricks, 40 iron ingots | **Black powder** (since 2026-11-30, the owner's; `config::BLACK_POWDER`, [black-powder-plan.md](black-powder-plan.md)). Digs sulphur on a sulphur pit, at a stone quarry's pace, while the town holds less than 60 (`SULPHUR_KEEP`); for the black powder maker. Only once a brick kiln and a smelter are both built (BUILD A BRICK KILN BEFORE A SULPHUR QUARRY, FINISH THE ...), and only on a pit, its middle on the pit's (A SULPHUR QUARRY MUST STAND ON A SULPHUR PIT). In hand it goes onto the nearest pit within 48 px of the mouse (`PIT_SNAP`), its middle on the hole's, so Q and E turn it round the hole and nowhere else; further off it follows the mouse, red (since 2026-11-30). The first building to cost iron ingots. Works, is carted from, upgraded and ages as any mine. Yours to place only |
| Crystal mine | `C 7` | The sulphur quarry's shape (`Kind::pit_quarry`), in its own colours: the pit's wall grey rock, blue crystal round its lip, the yard's blocks blue; the timber hoist, the miners' hut, the tool shed and the horse gin as the sulphur quarry's. After each blast a cloud of rock dust rises from the pit, and the blast is heard (`mine_blast`) | 2 | 60 wood, 80 stone, 80 bricks, 60 iron ingots | **Magic** (since 2026-12-01, the owner's; `config::MAGIC`, [magic-plan.md](magic-plan.md)): blasts blue crystals out of a crystal vein - set on its middle as a sulphur quarry on its pit - for the stone circle. A workshop since 2026-12-02 (the owner's: "like a producer, like smithy"), its card's band 1 barrel of black powder > 5 crystals: its two miners fetch the powder, keeping 4 barrels, and each batch of 5 is one blast - about 11 crystals a day, the mine's pace without horses. No horses, hay or horse cart (its gin and pen stand empty; a save's horses are led to the hall). Till 2026-12-02 it dug as a mine, haulers keeping it 2 barrels. It digs while the town holds fewer than 40 crystals (`CRYSTAL_KEEP`), and 10 more for every stone circle still to be built. Measured on its own as a workshop (`tests/workplaces.rs`): 40 crystals in 3 days, stopping at the 40 it keeps (as a mine with its horses fed: 50 in 3 days, 10 barrels). Needs a black powder maker built first; only the player places one |

Any mine can be upgraded on its card (since 2026-11-21; for 100 gold until 2026-11-26, since then for 30 wood and 40 stone, and since 2026-11-27 twice that, 60 wood and 80 stone - the owner: "make upgrades 2x expensive, that will promote new buildings instead of just upgrading" - and 40 bricks, `MINE_UPGRADE` - see *Upgrades* below; its upgrade button is a thick one with an up arrow, since 2026-11-26): it then takes twice the miners (eight, a crystal mine four; six until 2026-11-24), and two more sheds go up behind it, either side, where the ground is free (else it is upgraded without them). Once only.

**Upgrades** (since 2026-11-26, the owner: "materials, built like a site"). Pressing a mine's, a hauler's or (since 2026-12-06) a bridge's
UPGRADE button orders it: the haulers carry its materials from the nearest stores to the building (kept
apart there, not counted as town stock) - before any other load but a starred site's and the soldiers'
(since 2026-11-30, the owner's: they went last of all, after every other load). **A stone quarry
fills its own upgrade's stone** (since 2026-12-16, the owner: "Stone Quarters will dedicate all their
stone output until their upgrade is completed ... filled automatically from the mine instantly"):
the stone lying in its yard goes into it the moment it is ordered, up to the 80, and every batch dug
after goes into it first, the rest to its yard, till the 80 are there. Its quarriers dig for it
however much stone the town holds, and no stone is hauled to it - only its wood and bricks. Once all are there up to three builders (`UPGRADE_BUILDERS`)
work it in - 2,400 ticks of work in all (`UPGRADE_WORK`; a bridge's by its length), as a roof is put on a house. The building goes
on working meanwhile. Its card shows UPGRADING with the work as a bar, and BRINGING with what has come of
what it takes while anything is still missing. Done, it is upgraded as before. Every upgrade takes at
least 40 bricks (`UPGRADE_BRICKS`; the owner, 2026-11-27: "all upgrades require at least 40 bricks"), so
none comes before a brick kiln.

Mines stand on nodes: the richest spots of stone, coal and iron, found when the map is made,
no two of a kind within 600 px of each other (so there are few), and always one of each on the
home hills near the start (above). None lies in the opening the first town stands in (within 320
px of the start, where the forest's ragged edge has closed at its farthest; the owner,
2026-11-29, for stone: the rock of the two outcrops by the start had put a quarry's spot in it on
8 maps of 18 looked at; any ore since 2026-12-02) - the richest spot outside it stands for that
ore. None lies within 100 px of the map's edge (since 2026-12-02, the owner's: `NODE_EDGE`);
a seam there with no node shows as plain rock. **Every node shows in the
ground as cracks** (since 2026-11-29, the owner: "a in game indication where the mines/quarry
can be built"), whatever is in hand and at every zoom: a few dark fissures out from its middle,
about 30 px long, wandering and forking, wide at the middle, a pale lip along each so they show
on a coal seam's black too - the same for that node every time. A tree's crown, water and a
building hide them, so a worked node shows only what its mine leaves bare. A mine (the stone
quarry is one, called STONE MINE until 2026-11-29, its worker QUARRIER) must stand on a node of
its kind, one mine to a node; while one is being placed, each node of its kind in view is drawn as a patch of rock - a jagged outline round
it, faintly filled, the same for that node every time - green if free, amber with a mine site
going up on it, red worked by a mine (since 2026-11-27, the owner: "not a perfect circle but
something to indicate its status" - a thin ring, green or red, before). A mine never runs out,
does not wear the land away and digs as much old as new (since 2026-11-29, the owner's: till
then it dug less as it aged, down to half after twenty years, its share written over its node).

**Sulphur pits** (black powder, since 2026-11-30; the owner: "the sites will be fewer, like half
or a third of coal sites, can have a pit hole like design instead of cracs, should be sulphur
yeallow, brown, steamy"): a fourth kind of node, for the sulphur mine. A map has two fifths as
many as it has coal nodes (`SULPHUR_SHARE`), rounded, and always one: 4 to 10 coal nodes, 6 to
14, 18 to 44 on the maps looked at; one of them on the home hills, about 800 px from the start. They
lie in the rock, none within 96 px of another node, none within 600 px of another pit, none in the opening
the first town stands in. A pit shows as a dark hole with a brown wall and a ragged lip crusted
yellow, specks of yellow round it, and steam rising from it - not as cracks. It is no ground of
its own: the rock about it is plain rock. A save from before has its map's pits added when it is
loaded.

**Pulled down, a stack** (since 2026-12-01, the owner: "On deletion of a building place the
material on the ground for it, in its center. return 75% of the building cost/value, all storage
materials are kept and placed on the grounds. new buildings can be placed on these stacks, but they
must be cleared before the building can be built, these stack will have a medium priority by the
haulers"). A building the player pulls down with CLEAR leaves a stack of goods on the ground at its
middle (by its door if its middle is in water): three quarters of each good it was built of,
rounded - a house's 20 wood 15, a smithy's 35 wood, 20 stone and 15 bricks 26, 15 and 11, a cannon
tower's cannon still 1, a mage tower's 5 rune stones 4 - and of a site, three quarters of what was
built in so far, with what was brought to it and not yet built in whole; and everything it held,
whole: a store's goods, what a workshop made and what it works with - between orders too, and a
house's firewood and an unlit charcoal kiln's wood (lost till 2026-12-05) - a mine's or a farm's yard,
logs felled on it. A stack within 6 px of another goes into that one. Nothing goes into a store by
itself: the stack is counted where it lies (the count), and the haulers carry it off - a medium
call, after the starred sites, the soldiers' loads, an upgrade's materials, a crew's own output and
the urgent loads into workplaces, before any building and any other load (only the forester's hut
is built before it) - every last one of it, not only full loads. Empty, it is gone. A stack is
drawn as a heap of each good in its colours, the most in the middle; it stamps nothing on the map:
it is walked over, and a building may be placed over it, but its site is not built till the stack
on it is carried off (its sign on the status overlay: A STACK LIES ON IT - WAITING FOR CARRIERS TO
CLEAR IT). Wall stairs leave theirs too. Burnt down or smashed by the dead, a building leaves
nothing, as before, and a store's goods are lost with it; a camp struck or a building the game
pulls down itself puts a store's goods into the other stores, as before.

**Crystal veins** (magic, since 2026-12-01; the owner: "crystal mines can be blue"): a fifth kind
of node, for the crystal mine, placed as the sulphur pits are - in the rock, a quarter as many as
there are iron nodes (`CRYSTAL_SHARE`), rounded, and always one; none within 96 px of another
node (a sulphur pit too), none within 600 px of another vein, none in the opening. On the map
looked at (seed 1): 46 veins to 184 iron nodes. One lies on the home hills, about 800 px from the
start. A vein shows
as the sulphur pit does, in grey rock with blue crystal round its lip, and no steam. A save from
before has its map's veins added when it is loaded.

**Every pit and vein takes its quarry** (since 2026-12-01, the owner: on his map two crystal veins
of seven could never be built on, one in rock ringed by mountain, one between mountain and a
stream). A sulphur pit or crystal vein lies only where its quarry fits turned any way: its middle
in the rock and everything within 32 px of it (`PIT_FIT`; the quarry reaches 31) ground a building
may stand on - no mountain, water or stream - and clear. Where the middle of a square's rock does
not do, the nearest spot in the square that does is taken; with none, the square is passed over.
A save whose pit or vein has ground no quarry fits on, and nothing marked on it, has it moved when
it is loaded to the nearest spot one fits, within 256 px (on the owner's map: 105 px, 50 px and
under 10 px for the crystal veins, 50 px for a sulphur pit).

Children play in gangs of up to six: the children of the same patch of houses run together
along the streets and round the houses. A gang takes up a game for a while, then another:

| Game | What it looks like | When |
|---|---|---|
| Flock | Running about together, each a little apart | Any day |
| Ring | Hand in hand in a ring, going round | Any day |
| Tag | One chases, the others keep to the far side from it | Any day |
| Follow the leader | Single file, winding after the leader | Any day |
| Ball | Two lines throwing a ball between them | Any day |
| Kites | Kites up on the wind, on strings, held by half the gang | Windy autumn days, by one gang in ten - and only over a meadow: open grass or stubble 40 px across with no trees, buildings, fences, crops, roads, water or ruins in it, within 160 px of the gang. The gang walks out to it (by its meeting point if the way is blocked); with no meadow near, it runs about instead. So only a few children - about 5% - fly kites at once |
| Snowballs | Two sides throwing snowballs, a snowman between them, left standing till the thaw | While snow lies |
| Puddles | Splashing along the wet roads | After rain |

Children do no chores (since 2026-12-02, the owner: "children's chores can be eradicated"; a
quarter of the time before, a gang fetched kindling for the hearth, gleaned grain from the
stubble or carried water from the well, a little each).
Children keep to their porch in a downpour, as after dark.

Pointing at a building opens a card: how many live or work there, and what is wrong. Clicked, its card
stays open and shows the rest: what it takes and makes, the goods there, and what it made each of the
last six days, today so far and over the past year. A store's shows how full it is and every good it
keeps. Pointing at a forester, forager or hunter's lodge also marks the
places its people have worked lately.

### What the villagers do on their own

For the first two days after the town hall is marked they build only what you mark, so there
is time to lay the village out (no countdown on screen since 2026-11-20).

**Their sites give way to yours** (since 2026-11-30, the owner: "we dont want auto geneated things to
block buildings, this also makes the auto generated towns look less dense than human created ones"). A
site the villagers marked themselves (`Building::founded`) on which no work is done yet - the brown
ground in a frame - does not stand in the way of a building you place: the ghost shows green over it,
and placing it takes their site away (what was carried to it is left there in a stack, as with any site
cleared) and marks yours there; they mark what they still want somewhere else. A site of theirs with
work done on it, your own sites, walls and moats, and whatever is built still stand in the way. Before,
their sites blocked yours like any building, and a town left to them showed brown squares round its
houses where nothing could go.

**What stands in a building's way** (since 2026-12-10, the owner: "so many places i think is possibe but
is not ... patios and other wooden structure or boxes should be buildable areas still"). Another
building's body - its walls, roofs, work floor, garden - is in the way; **its loose things are not**:
the barrels, crates, stacks and box of firewood round it (`Pose::clutter_round`) are built over, and
come back when the building over them is pulled down (`Game::restamp_round`). **A neighbour's door**
keeps only its step and the pixels round it open, and the cell it opens onto walkable (fewer than 7 of
its 16 pixels built on) with an open cell beside it (`Pose::shuts_door`; till then nothing at all on
the door's whole 4 px cell - a door's step lies on the first cell wholly free before it, up to 6 px
out from its wall). **While the ghost is red it says why**, above the hint line - SOMETHING IS IN
THE WAY, BLOCKS A DOOR, THAT GROUND IS KEPT CLEAR - and marks what is in the way yellow, a door's step
included (`Game::place_blockers`); until then only red, the reason told only on a click.

Since 2026-11-23 they build only inside a build area (*The build area and its zones*, below),
since 2026-11-26 (the owner) only in one whose **AUTO BUILD** box is ticked, and since
2026-11-27 (the owner: "town hall does not support auto build, only the town planner building
allows automatic building") only in a **town planner's**: the hall has no build area. Until you
build a town planner the villagers build only what you mark. The box
tops each town planner's panel, ticked to begin with. A planner whose area holds the hall plans
the town as the hall did - its houses, workshops and farms about the hall; one out on its own
draws building to itself. The tests and the headless scenarios set a planner beside the hall
(`Game::plan_by_hall`) for the player's first.

They look for sites every 100 ticks of the working day. When a search for a kind of building
finds nowhere to put it, they leave that kind alone for a while before looking again (since
2026-11-24): 200 ticks, twice as long each time in a row it finds nowhere - 400, 800 - and at
most 1,600 (a little over five hours of the day); the wait is over once a place is found.
Fire pits are looked for at every pass. (`SEEK_REST`, `SEEK_DOUBLINGS`. On 11 maps a town left
to itself for a year came to 270 people on average with the wait and 277 without, between 71
and 476 from map to map: no difference that can be told from the dice.)

One site at a time, never more than eight open and one more for every 20 people (since
2026-11-19: 16 at 160 people; before, eight whatever the size), yours first, and nothing is
started that the woodpile cannot pay for. Nor do they found another building of a kind while one
of that kind is still a site - for houses four, or one for every 2 homeless, up to half the sites
the town may have open (two, and one for every 4 homeless, until 2026-11-26: the owner wanted
faster houses). In order of urgency:

| Need | Response |
|---|---|
| Wood running short | A forester at the forest's edge (always allowed; its 25 wood are felled by idle hands while it waits) - one for every 60 people and every 12.5 homes and sites at most, by this rule and the town plan's alike (since 2026-11-30, the owner's: first 20% fewer, at one for every 35 people, then half - "i just want to decrease the count of foresters"; before, one for every 12 people and 10 homes and sites, by this rule only. Their number is set while wood is short, till the town has some 200 people; a stricter rule alone was caught up with, as the town plan's founded the rest. Three towns grown 40 days had 3 foresters each against about 7, as many people; the wood in store hardly changed - by then 60-64% of all wood made came from clearing building sites, 14-18% from the foresters) |
| A forester marked and no clay pit yet (since 2026-11-26) | A clay pit at the shore nearest the town hall inside any planner's build area (since 2026-11-30; within 1,280 px of the hall before, else by the town) |
| An iron mine or a house at tier 2; and from the first day of summer whatever stands (since 2026-11-26; stone no longer waited for) | A brick kiln with the industry, ahead of the other sites; two from summer on, the player's counted |
| The first brick kiln marked - the player's or the villagers' - with no charcoal burner and no coal mine yet (since 2026-12-02, the owner: "vilagers found the first charcoal burner at the same time as a kiln is built") | The first charcoal burner, at the forest's edge, at once: its coal fires the bricks |
| Summer's 4th day, no arrowsmith yet (since 2026-11-26, the owner's) | The first arrowsmith, ahead of the other sites - by a garrison or tower it would serve, else with the industry - so it stands marked out before summer's 5th |
| Summer's 6th day, no woodwright yet (since 2026-11-26) | The first woodwright, ahead of the other sites, so it stands marked out by the 7th: the militia's wooden arms for the first wave |
| From the first day of summer, no weaponsmith yet (since 2026-11-26) | What the first weaponsmith needs, ahead of the other sites, each as it opens: a stone quarry (the coal and iron mines' lock), a coal mine (or from summer's 3rd a charcoal burner, if none could be marked); then an iron mine once the coal mine stands, a smelter once that stands (the brick kilns come then too), and the weaponsmith once the smelter stands (since 2026-11-29, *Iron step by step*, raids or not; from 2026-11-27 with the raids on the iron mine waited for autumn and the weaponsmith for the first wave). The player's own counted; stone waited for on site |
| From the first winter (since 2026-11-26) | An arrow tower where the houses stand thickest: one for every 12 houses, never within 150 px of another |
| Homeless adults, more than the free beds, and the food will last to the harvest (since 2026-11-26) | A house, as below - before any new farm, lodge or dock |
| Food will not last to the harvest | A hunter's lodge where there is game, or a forager's hut - whichever there are fewer of, the lodge first; in winter only the lodge |
| 20 people (and every 20 more) | A fishery on a bank within 700 px, its pier straight out into the water |
| Food will not last to the harvest, 60 people (and every 90 more; every 60 till 2026-12-02), and 30 wood to spare | A mushroom farm by the farms, houses and food trades (since 2026-12-02): it grows in winter too |
| More people than farms, docks, lodges and foragers can feed | A farm where the land is green: six tenths or more of the ground directly round the barn (the 48 px disc a full field would fill) green in the farm aura - lush grass, open or under trees - as the land lies before the farm is marked, so that half and more is still green once the barn, its yard and the farmhouse stand on it; of the 16 places looked at the greenest round the barn, then the best field (since 2026-11-29, the owner: "at least half their area directly around the farm building ... the more the green directly around the farm building the better"; by the field's worth alone before, which let a field all dry grass pass: of 21 farms in four towns 5 had less than half green, one 8%). Open land first, soil under trees counting for a quarter (since 2026-11-28, the owner; by soil alone before, which put most farms in thick forest). Else a hunter's lodge or a forager's hut; and only if none of those can be founded either, a farm on poorer land - whatever green there is, the greenest still first |
| More homeless adults, grown-ups on the road and 10 more (about a day's newcomers; since 2026-11-26, the homeless alone before) than free beds | A house close among the others, in a row: the next plot along an existing row, or the row across the street from it, door to door; else beside the nearest house. A row holds six houses, then a gap is left for an alley; a house is never put between two rows where it would make one longer than six |
| 100 people, and 20 stone | Town houses instead of cottages |
| 80 people (another for every 80 more) | A hauler (since 2026-11-20; before, a logistics center at 120 people once there was a cart): where the most industry jobs are within 200 px (workshops, mines, foresters, charcoal burners, smelters), never within 250 px of another hauler, built or a site; none while no spot is that far (the owner's, 2026-11-22: before, they bunched a building apart). With no industry yet, by the houses. With a side along a road where it can (since 2026-11-24, the owner's): the best spot facing a road among the industry (its front just past the open ground left round a building) is weighed against the best anywhere among it, a side along a road - at least half of the side with road within 10 px - worth as much as ten more industry jobs near. In twelve towns grown 40 days, 54% of the haulers stood by a road when founded (15% before), the towns as big |
| 120 people (another for every 120 more; since 2026-12-03) and 5 iron ingots in store | A mason with the industry |
| 40 people (and every 150 more) | A bridge where it opens up land they cannot reach yet: ground to walk on at its far end, not water or a shore's edge (since 2026-11-24; a second bridge was marked out beside the first, out into the bay) |
| A forester, mine or charcoal kiln more than 240 px from any store | A storage yard 30-70 px from it, on the busiest ground - one for all it brings within reach - set in against what stands nearest (since 2026-12-01, *Built tight*) |
| People bringing in food more than 240 px from any store - a farm, forager, hunter, fishery, mill, bakery, brewery, pig farm, mushroom farm or hay cutter | A barn by the workplaces (a small barn until 2026-11-22), beside a path, on the same bank (never across water from what it serves) |
| Any other workplace that makes goods, more than 240 px from any store (since 2026-11-22: a small barn before, which no longer keeps what they make) | A storage yard, placed the same way (a small yard until 2026-11-22; and until then a mine with no store within 90 px got a small yard 24-50 px from it) |
| A workplace (not a farm, market or hauler) more than 200 px beyond the town, with no home within 120 px | A house 26-110 px from it, for its people (not held back by the town's own houses waiting to be built) |
| Too little room for the harvest | A barn by the farms, houses and food trades, toward the town hall |
| A good's stores nine tenths full, or a load of it waiting at its maker with no room for it (since 2026-11-20) | The store that holds the most of it - a storage yard (whatever it keeps) or a barn (food and its makings) - beside its makers, else in town; one of a kind at a time |
| 100 people and a brewery | The first alehouse as near the town hall as it fits (since 2026-11-24, the owner's: a tavern till 2026-12-02, then more taverns at 400 people and every 200 more) |
| 100 people, an alehouse, and 6 lived-in houses with no alehouse within a 20 s walk (since 2026-11-21) | Another alehouse where those houses stand thickest (since 2026-11-22, the owner's): of spots 30-90 px from one of them, the one with the most within 100 px, at least 6 within 150 px (so never by a lone few), the most worn ground breaking ties; never within 200 px of another alehouse, built or a site; one site at a time |
| 100 people, and 6 houses or more outside every fire brigade's reach (400 px) | A fire brigade where the most such houses are within its reach (since 2026-11-22) |
| 6 houses or more within 200 px of one another with no market within 250 px (since 2026-11-26, the owner's: "an autobuild if market is not covering a house area"; one for every 40 people before, which left houses without) | A market stall, 16-40 px from the house with the most of them about it (one stall since 2026-11-25; a pair side by side before) |
| Grain in store | A windmill by the farms, houses and food trades, then a bakery likewise; the first at any size, then a pair for every 200 people (100 till 2026-11-30, the owner's: "decrease the mills by 30%, first can stay unchanged"; past the first few the grain set how many, about one per 145 people in two towns grown 80 days, so the cap is set below that) |
| 70 people and a mine | A hay cutter, if none stands yet, then a horse farm with the industry |
| 60 people, and honey, wheat or potatoes to brew; another for every 150 more (since 2026-12-03) | A brewery by the farms, houses and food trades |
| 40 people | A stone quarry on a stone node first (60 people until 2026-11-26, 80 until 2026-11-24), then a coal mine and an iron mine, if there is a seam near enough: within 900 px of the town hall, iron (which is scarce) within 1600 px. No coal or iron mine until a stone quarry is marked, for the villagers or the player (since 2026-11-26, the owner's), and no iron mine until a coal mine stands (since 2026-11-29; marked till then) - for the plan's iron too |
| Iron ore in store and an iron mine | A smelter by the iron mine, and a storage yard beside it at the same time. With a coal mine on the same bank within 300 px of the iron mine, midway between the two; else 40-100 px from the iron mine, as near it as there is room (since 2026-11-22, the owner's; before, anywhere 40-100 px from it) |
| 20 people, less coal in store than 4 for every hearth (a bakery's oven one since 2026-12-01; a brick kiln one since 2026-12-02), wood to spare | A charcoal burner at the forest's edge; one more for every 80 people |
| Iron ingots in store | A smithy where its tools are wanted (since 2026-11-23, the owner's; before, beside a smelter, one for every 150 people): 40-100 px from a store that takes tools and iron (a storage yard), at the one with the most places of work that use tools - at farms, foresters, mines and workshops - within 400 px, counting only those with no smithy within 400 px of them. Never within 400 px of another smithy, built or a site; and after the first only where 12 such places stand together (a smithy forges for some 400 hands, so more of them only shorten the carry) |
| A garrison, and arms or armour it wants (the woodwright: a militia company short of men, since 2026-12-04; the arrowsmith also a company of bowmen at the town hall short of men, since 2026-12-07) | The woodwright, weaponsmith, arrowsmith or leatherworker there is none of, where its work is wanted (below) |
| The town plan short (since 2026-11-18): an industry holding under half its aim, every place in it filled and none a site, and free hands to work another | Another of its workplaces: a forester (within the cap of one for every 60 people and 12.5 homes and sites, since 2026-11-30), a hunter's lodge or forager's hut, a stone, coal or iron mine (or a charcoal burner for coal), a smelter by the iron mine - only while every smelter that stands has ore to smelt and the stores hold a day's ore (27) for another (since 2026-11-23) - or the woodwright's, weaponsmith's, arrowsmith's or leatherworker's whose arms are short: short of what the stores hold the metal for, and only while every one of its kind that stands has work, a woodwright's and a weaponsmith's for every 100 people, an arrowsmith's for every 150 and a leatherworker's for every 500 at most (since 2026-11-23) |
| Less hay in store than the horses want, outside winter | A hay cutter on open ground outside the town, and one more for every 96 horses |
| 80 people (one more for every 80 more), something in store to feed pigs, and the stores under half full of meat | A pig farm on open ground outside the town |
| 60 people (one more for every 60 more), and under 30 wool in store (since 2026-11-19) | A sheep farm on open ground outside the town |
| A sheep farm, wool or hemp in store, and someone with no warm coat by spring (since 2026-12-03, no coat at all before; since 2026-11-29; wool beyond 10 kept for coats until 2026-11-30) | A spinner with the industry |
| 10 yarn in store, and someone with no warm coat by spring | A weaver with the industry |
| Hides in store, and a leatherworker or a weaponsmith - or a weaver, and someone with no warm coat by spring | A tannery with the industry |
| 100 people and a garrison | An armory by the industry |
| 40 people | A carpenter's with the industry |
| A home with no fire within 110 px | A fire pit nearby, while there are fewer than one per 50 villagers |

**Blocks** (since 2026-11-23, the owner's): the villagers build homes in blocks of two rows back to back -
six cottages a row (a block of 2x6), three town houses (2x3) - each home a plot along its row from the
last, wall to wall a pixel apart (two before), the block's other row behind it, the two rows' gardens
and woodboxes a pixel apart, doors facing out onto the streets either side. A block full, the row goes
on past a 24 px gap, a cross street; the next block across the street faces it door to door, turned
2 to 5 degrees against it, as is a block begun on its own. Cottages and town houses keep to blocks of
their own kind. **A block of town houses has one turned** (since 2026-11-29, the owner's: the blocks
were all alike and stood in stacks; [pictures](town-houses/README.md)): the house at one end of a
block as long as it gets stands a quarter turn, 2 to 5 degrees off, across the far end of its plot -
its door to the cross street, its length closing the yard between the two rows, a 20 px alley left
between it and its row - and is built before the block's other plots; the other five stand as ever.
The villagers' own blocks only: the player's house tool snaps into straight rows. And a town house
is looked for beside another town house two times in three, so that their blocks grow (among a
hundred cottages each one founded stood alone before). Most town houses are two cottages joined,
though - three in four in a town two years old - and there the pair at a block's end is joined
turned (the building table, *Town house*). A plot behind a row, the block's other row, counts for more than one across the street (`BACK_WORTH`, since 2026-11-24: of some thirty houses as few as two stood back to back; now 17 to 26 on six maps).

**Tidied away** (since 2026-11-24, from the audit): what a store holds with no room for it - the
wood left over from building a barn, a garrison or an armory -
is carried to a store that keeps it, to the last unit; a supply brought to a built workplace is
set down only up to what it keeps, the rest taken back to a store; a workshop's hand cart
whose workshop is gone, and any hand cart in the hands of someone with nothing to do with it,
is put in the nearest store with room for one; the villagers found no more leatherworkers than
one for every 150 people (one for every 500 since 2026-11-30, the owner's: the first as soon as a garrison
stands, the second from 500 people).

**Out of town**: the country trades the villagers found - a forester's hut, forager's, hunter's lodge,
charcoal burner's, hay cutter's, sheep and pig farms - stand at least 48 px from every home, never nearer
the hall than 10 px past the town's edge, and never nearer the town planner whose turn it is than 70 px
(since 2026-11-23: about a planner the search began 10 px from it, and a forester's hut went up beside a
house).

**Built tight** (since 2026-11-23, the owner's): every other building the villagers put up in the town -
workshops, barns, the armory, alehouses, haulers, garrisons - is drawn in against its nearest neighbour a
pixel at a time until a pixel is left between them (two before; until then only the bakery, smithy,
brewery, carpenter's, mill and barn were), square to it or, one in three, 2 to 5 degrees askew (5 to 14
before). Market stalls and fire pits keep their own rules (storage yards
did till 2026-12-01). **A store stands against what it serves** (since 2026-12-01, from the owner's
own town: his stores 2 px from the next building in the mean, the villagers' 13 and some alone in the
fields - [town-layout-study.md](town-layout-study.md)): a barn or a storage yard is drawn in against
the building nearest it too, and is put out on its own only where no spot looked at has a neighbour.
**Lodges in hamlets** (the same day): a woodcutter's, forager's, hunter's or charcoal burner's lodge
goes in tight beside another trade out there - a lodge, a mine, a store within 90 px - where the
forest serves as well (a quarter of its ring wooded counts for it), never nearer a home than 48 px:
little knots of trades and their store at the ends of the roads, as the owner's own.
Nothing the villagers mark out, and no tent of a tent city, stands on the lane before a door - seven
pixels wide, from the front wall out past the cell the door opens onto and six more - and no building is
put with its own door facing into another (storage yards, walked into from any side, have no lane). A farm's own house obeys it too, and nothing of a building's own yard - an alehouse's tables, a forager's racks - is laid on the cell its door opens onto (since 2026-11-24: at some headings they shut the door, and nobody could walk in).

Farms, foresters, hunters and foragers are founded outside the town - beyond how far its houses reach -
so the ground between is left for the town to grow into. (How far that is: one and a half times
the homes' mean way from the hall, town houses counted with the houses since 2026-11-28. Before,
their way out was added up but only the houses divided by: from the first town house, at 100
people, the town "reached" further than it did, by its second year past the town planner's build
area - and from then on not one farm, lodge or forager's hut was founded, with half the town
out of work and starving. And never more than half way out of the build area the hall stands in: houses go up
beside the far lodges too and hamlets grow round them, so in two years the homes' mean way out
was the area's edge, with nothing beyond it left to found a farm on; the outer half of a build
area stays open to farms and lodges.)

Town buildings go to their part of the town (since 2026-11-18). The industry keeps together - the
carpenter, leatherworker, tannery, logistics center and horse farm, and the armory by them: the first of it goes just past the last houses on the side toward
the foresters and mines its goods come from, and the rest beside it. The food trades
and barns - mill, bakery, brewery - go by the farms, the houses and each other. Each pull is soft:
a site counts for more the nearer it is to its own kind and to the town hall, weighed with how
busy the ground is, so a very busy road can still win. What has a reason to be out stays out:
lodges and mines, farms and docks; the yards and barns by far-off work; the
smelter by its iron mine. Storage yards go by far-off work, by a new smelter and by the makers of a good
whose stores are full; of the stores only the armory joins the industry. The smiths go where their work is
wanted (since 2026-11-23, the owner's; for a day before, all beside a smelter): the smithy by a storage
yard among the workplaces its tools go to (the table above); a weaponsmith 40-120 px from a garrison with
no weaponsmith within 200 px, a woodwright and an arrowsmith likewise (one garrison for all since
2026-11-26) - their smiths cart what they make straight to the nearest garrison gathering it - as near it
as there is room and on the hall's side rather than the far one; the next arrowsmith by a tower, ballista
or arrow supply with none within 300 px; and with each of those served, by any such garrison. With no
garrison standing they go with the industry, but the rest of it never gathers round a smith.

**Stone roads** (since 2026-11-22, the owner's): each paving yard's ROADS slider sets how much stone
a day (0 to 100 since 2026-11-25, 50 before; 10 to start with; 5 until 2026-11-23) goes to paving,
and the town's road stone is all its built yards' together. Each yard's card charts its stone used a day
(since 2026-12-01, the owner's): the town's stone used fills the yards' sliders in turn, the first
built first, so each shows what its own slider paid for. With no paving yard built, nothing is
paved (since 2026-11-27, the owner's: the slider was the town plan's till then, and every town
paved from the start). The player builds the yards; the villagers never mark one, but the
headless stand-in does (one by the stores as soon as it can be paid for), so the scenarios and
tests have stone roads as before. With no site to build and no load to carry, a
free hand paves before any other odd job - and up to two free hands, one more for every 50 people, pave before any errand at all, building and carrying included, while the day's road stone lasts (since 2026-11-24: before, a growing town always had a site or a load for every free hand, and nothing was paved after the first days); stone carried back unlaid counts again for the next paver; and beside each pixel laid, any packed pixel with stone on two sides is laid too, so a road goes down whole, not in strands with dirt between: at a store with stone it takes a load (up to 5, no more
than is left of the day's road stone) and walks to the busiest worn path in reach - the nearest
pixel worn to 200 of 255 (240 until 2026-11-23, when the owner saw few stone roads by day 8) - then follows the road from there as far as it
is worn to packed road, a stone for every 13 pixels (since 2026-11-30, the owner's: 30% more a stone; 10 until then, 4 until 2026-11-23), laid in tight, slightly angular gray cobbles with thin dark joints, the same whichever way the road runs (since 2026-12-06, the owner's: "tighter ... less dirt, maybe even a lightly edgy"; cut setts in rows for an afternoon before; round cobbles with wider joints from 2026-11-24; squares in rows before that; `dokumentation/roads/`); lightly walked paths are not paved (the
owner's, 2026-11-22); with no stone where they stand they walk to the nearest store that has
some. A stone road is walked at twice the pace of grass (faster than any worn path, 1.7x, or old
road, 1.6x), counts as a road for everything else, and never wears away. Buildings may still go
up on it. The yard's panel shows how much of the day's road stone was taken, all the yards
together, and how many free hands there are.

Nobody with free hands sits idle: with no site to build and no load to carry, they fell the
nearest trees while the stores have room for wood (up to twice the plan's aim for it), with less
than ten days of food per head they go foraging, and failing both they mine loose stones (up
to twice the aim for stone). **While the stores hold under 20 stone, a loose stone comes before
all of that** (`STONE_KEEP`, since 2026-11-26, the owner: "always try to keep a storage of
20") - **for three at a time**: no more than three are out for loose stones at once as an odd
job, under 20 or not (`STONE_HANDS`, since 2026-11-27, the owner: "make sure that not everyone
runs for the stones in the beginning of the game" - a new town has no stone, and with the
settlers' wood no trees wanted, 37 of some 52 went at once). And while they hold under 20 and nobody is at it, **one villager is always sent to mine
stone**, whatever their work (since 2026-11-26, the owner: "someone should always cut stone
until the 20 mark, at least 1"): the jobless first, then whoever is in the trade last in the
work order, as for a company - never a builder on a site or one with a load in hand. They
drop what they were at, mine stone after stone, carrying each in, and go back to their work
once the stores hold 20 (`Game::cut_stone`). Since 2026-11-20 (the owner's) there is no cap on how many fell -
sites and loads always come first - and with no tree or stones in reach of the fire or hall they
stand at (the middle of a grown town is cleared), they walk to the town hall, or the nearest
forester's hut, that has some in reach, and gather there. (Before: at most a quarter of the
village felled, and only up to the aim, from where they stood - in a grown town dozens stood
about with wood short.) Clicking one standing about says why there is nothing for them.

The town hall comes with its settlers: 30 grown-ups and 6 children (30 since 2026-12-01, the
owner's; 35 from 2026-11-26, 30% fewer, the owner: "the game needs to slow down"; 50 and 8 till
then).

Most buildings cost 30% more than they did (`COST_RAISE`, rounded up to a multiple of 5 since 2026-12-01,
the owner's; the owner, 2026-11-26: "increase the material cost of buildings by 20-40%, houses should be
0% change"); the building table has what they cost now. Not raised: homes, walls, gatehouses and wall stairs,
and those whose figures are the owner's own - foresters, stone quarries, masons, the training ground, the
black powder and the magic buildings. A clay pit stands by water (within 40 px since 2026-11-30, the
owner's; anywhere from 2026-11-26, when the villagers looked for a shore out to 1,280 px first, else dug
by the town; by water only before); the villagers open an iron mine once a coal mine stands.

A tree on a site is felled as a forester fells one (since 2026-11-26, the owner: "any one
working on a site will fell the tree the same way as a forester, and then chop up the wood"):
it comes down and lies where it fell, and is cut up there before its wood is the site's. (Till
then it went at a stroke.)

Whoever holds the axe works at the forester's pace (since 2026-11-27, the owner's: "make it the
same slow process as the forester"): the builders clearing a site, a charcoal burner felling
for the kiln and the free hands all take a forester's time to fell a tree and to cut it up (375
ticks at `FORESTER_PACE` 0.7, about 536; they worked at the full pace till then). A farmer
clearing the farm's own land keeps the farm's pace: a farm in the forest is to sow its first
spring, and the farms gave little of the wood. Measured before the change on the full-size map, seeds 1-3, the villagers
building, days 1-24: the sites gave 60-81% of all the wood made, the foresters 14-35%, each site
clearer 22-25 wood a day at the axe against a forester's 14-16. The settlers' camps on the road
and the tent cities' clearing are as they were (their wood is not the town's).

**The start** (since 2026-12-04, the owner: "town hall shall instantly be placed once starting the game",
"game starts with a militia of 4"): a new game has its town hall standing at the map's start, with a barn, a
storage yard, the settlers and, out before it, two of the militia with spear and wooden shield and two
bowmen with a full quiver of wooden arrows each (since 2026-12-07, the owner: "start with 2 militia and 2
bowmen"; four of the militia till then). The settlers' wagons also bring arms for four more of each
(`START_KIT`): 4 wooden spears, 4 wooden shields, 4 bows and 12 sheaves of wooden arrows, to hire with at the
hall. The rest of the map is black till somebody of the town has seen it, and nothing is built there - by
you or the villagers (NOT EXPLORED YET) - so the companies are sent out to find the ore
([fog-plan.md](fog-plan.md)).

The town hall stands the moment it is placed, a barn and a storage yard beside it. The settlers mark out
nothing about it on their own: there is no town planner yet. A farm that is sowing, reaping or clearing
its land (clearing since 2026-11-26, the owner: "4 extra hands can be used to chop down the trees") takes
four more hands than its jobs, so in the busy seasons the jobless work the fields (only the jobless:
nobody leaves other work for a helper's place); when the work is done it lets them go again, to fetch and
carry or take other work.

**A farm by a forest, on rock, and tidying its field** (2026-11-30, the owner: "if a farm is placed
beside a forest and have open farmland to the side will it build the farm land on the open
grassland or cut down trees?", "if on the side of a mountain with grassland, will it still build
same size farm on the grassland even if the farm building is on the stone?", "allow farmers to
clear forest and stones from its field when the farm is sown as well"). A field is laid out
from the barn outward, nearest first; past 24 px of the barn (`FIELD_CLEAR_NEAR`) a pixel under
trees counts 40 px further away (`FIELD_FOREST_DETOUR`), so a farm at a forest's edge sows the
open grass and fells only the trees close by the barn - measured, nine tenths and more of its
first field on the grass, under a tenth of the forest within its reach felled by its own hands
by midsummer (the town's free hands fell for wood as ever, wherever is nearest). The field goes
on across roads, paths and **bare rock, sand and gravel** to the grass beyond, sowing none of
them (since 2026-11-30: a barn on the rock 20 px from the grass sowed nothing at all), and
every sweep - sowing, reaping, mowing, clearing - crosses them so. Its reach stays 79 px from
the barn (further only beside other farms), so a barn deep in rock sows what grass lies within
it: 20 px in, some 6,300 px; 40 px in, some 3,600. In its **down time** - nothing to sow, reap,
mow, fence or clear, any season - a farm's own hands (no more) **tidy its field**: they fell the
trees and gather the loose stones standing within it (its crops or stubble within 6 px of them
in six of the eight ways round, `TIDY_REACH`), so next year's field is whole; the forest beside
the field and the stones beyond it are left (`Task::Tidy`).

**A farm in the forest** (the owner, 2026-11-28: "forest farms get a few more hands to clear the
forest, even taking foresters ... people who decide to chop wood prefer to chop wood around
forest farms first, if more space is needed"). A farm *short of room* is one with trees where
this year's field is to go, while it sows, or with less sown and cleared than a full field,
after; before its first sowing, one whose land has less open ground than a full field - grass
or bare earth, no tree on it, nothing built or trodden on it (since 2026-11-30, the owner:
"clear only if land is short"; a farm built after the sowing with grass enough round it had
cleared its forest all winter, having sown nothing yet). While it is:

- it takes **eight more hands** than its jobs, not four, as long as it has trees to fell -
  clearing, or sowing with forest where the field is to go;
- **foresters fell on its land first**: a forester setting out from a hut within 400 px of
  the barn goes to that farm's land - the nearest such farm, the tree nearest its barn,
  whatever stands - and plants nothing again there. The wood goes to the stores as ever.
  (Free hands felling for the stores were sent there too, for a day, as the owner asked: each
  log then went back to a store across the fields between, and an open farm on their way lost
  more than half its crop under their feet - the ground trodden too hard to sow on its land
  350 px without them and 3,000 with, before the harvest; 1,480 meals and 570. They are not
  sent: the farm's eight more hands are the free hands' way to its trees, and those carry
  the wood to the barn.)
- its land counts as **cleared when a tree is cut up**, whoever felled it. Till 2026-11-28 it
  was counted when a hand was *sent* to a tree, felled or not, and in the sowing too, where
  the ground is sown and counted as that: a few tries, or a spring's sowing, made a full
  field of half a one, and the farm cleared nothing from summer to spring;
- its hands go from the barn's door to a tree by a **planned way**, round the barn. They went
  straight at it, and with the tree behind the barn stopped at the wall and came back to try
  again - 3,700 times a year on a farm in thick forest.

Measured on a farm with woods all round it and eight hands to begin with: 2,850, 3,400-4,100
and 5,000 px sown in its first three springs before (of 7,200), and 250, 300-420 and 510-580
meals; 2,800-3,700, 7,200 and 7,200 px after, and 80-120, 620-670 and 740-950 meals. The
first year gives less: the field is sown later, behind the felling, and its own hands' feet
are about on it.

In the towns the villagers build (the three valley maps of *What the food buildings give,
measured*, four years, before and after): farms with a full field in year 4, 0, 1 and 6 of 14,
24 and 19 before, 8, 6 and 9 of 28, 26 and 15 after; ground sown in year 4, 31,000, 45,000 and
71,000 px before, 102,000, 96,000 and 74,000 after; the farms' meals over the four years 8,100,
11,000 and 28,100 before, 16,200, 19,400 and 20,600 after - twice and 1.8 times as much on the
two wooded maps, a quarter less on the open one (one run each: towns differ from run to run by
about as much). Starved in four years 844, 1,574 and 981 before, 511, 1,347 and 837 after.
Two things are lost for it. **Less of what is sown is reaped**: on fields of 5,000 px and more,
110-250 meals a thousand px before and 70-170 after - more feet on the farms' land, felling and
carrying wood. And **the woods go**: with 26 and 28 farms clearing, the foragers' huts and
hunters' lodges of the two wooded maps gave 2,000-2,500 meals each kind in year 4, where they
gave 3,600-6,100; all the food made in year 4 is 5% more than it was, not more.


Only foresters spare the young trees and plant new ones: a hut fells for two days, then for a day its
foresters set three saplings round each spot it felled lately (`FELL_DAYS`, `PLANT_CLUSTER`) - on any day
while there is wood enough, on none while wood is very short, and never at a hut set to CLEAR CUT. Anyone
else who fells trees takes whatever stands and plants nothing.

## How much is made

On 2026-11-25 the owner found far too much of everything late in a game, so the land gives a
fifth less: a tree takes 375 ticks to fell (300 before), a miner 600 ticks a unit (480) and loose stone 38
ticks a pixel (30; 150 ticks a unit since 2026-11-26), a field 5 pixels of crop a unit (4), foragers and
hunters 375 ticks a spot (300) with forage and game growing back a fifth slower, and bees a fifth less
honey. Fish are the exception: the docks were a little weak, so the water holds a quarter more and grows
back a quarter faster.

On 2026-11-28 the owner raised three: a field's crop by a fifth (a unit for every 4.17 pixels of
full soil, 5 before), the game in the woods growing back 35% faster (1.35 a day in a square all
woods, 1.0 before), and the fishers fishing through the ice in winter at a quarter of their pace
(nothing in winter before). And while the food will not last to the harvest the villagers may
have two farm sites open at once (`FARM_SITES_SHORT`; one waited for the other before). Measured
after (`tests/town_food.rs`, the same three valley maps, three years, no raids): 4, 0 and 0 starved
in the three years, the towns at 1,260 to 1,380 people at its end; meals per worker-day over the
three years - hunter's lodge 5.1 to 7.0 (3.6 before), forager 5.7 to 5.9, dock 6.6 to 7.9, pig
farm 7.8 to 8.0 before its feed, farm 2.5 to 4.2 (410 to 650 a building a year). Still, 900 or
more of each town had no work by then, and one ended its third winter with 1 food in store.

(`tests/town_food.rs` counted wrong until 2026-11-28: a building's count made as the day turned - a pig
farm's cull - read as nothing new when it matched the day before's, and a reading on the midnight tick
counted a day twice; the figures above this paragraph were taken with it as it was, and are low for the
pig farm.)

**What the food buildings give, measured** (2026-11-28, `tests/town_food.rs`: three valley
maps of 8192 px, four years, no raids, the villagers building; years 3 and 4 a worker-day, all
four years a building - after that day's changes: a find of forage 2 not 3, farms founded on
open land first, the town's reach counted right):

| Building | Meals per worker-day | Meals per building a year | |
|---|---|---|---|
| Pig farm | 7.8 (5.4 after feed) | 480 (330 after feed) | Eats 31% of what it gives, in other food |
| Fishing dock | 6.9 | 440 | Nothing in winter (a quarter since these runs); the catch 40% up since 2026-12-02 |
| Forager | 5.4 | 380 | 12.8 and 790 before: a third less a find, and 15-17 huts to a town sharing the woods where 2-6 stood |
| Hunter's lodge | 3.6 (7.6 its first year) | 290 | Falls as its woods are hunted out, and with 16-18 lodges to a town |
| Farm | 2.6 | 450 | 1,200-2,000 with a full field: 8 farms of 57 had one in year 4. All a town's farms together gave three times what they did (36,700 meals in years 3 and 4 on the three maps, 10,900 before) |
| Sheep farm | 0.3 | 20 | Wool is what it is for |
| A house's garden | - | 11 | |

The mushroom farm (since 2026-12-02) is not in these runs. On its own, fully staffed by a store
of wood, it made 3 batches a day in spring and 3.5 in two winter days (`tests/workplaces.rs`,
`tests/sim.rs`): 24 to 28 forage a day from 6 to 7 wood, 6 to 7 meals a worker-day, and the only food
building that gives as much in winter. In a town the villagers built (`tests/town_food.rs`, seed 1, 40
days, no raids) they founded the first on day 20 and had 5 by day 40, which gave 8.1 meals a worker-day -
about 4 batches a day, 800 of their 2,136 meals in the winter - beside the hunter's lodge's 9.2, the
forager's 7.1 and the dock's 5.8 in the same first year. Unlike those it shares nothing, so it will not
fall off in later years.

**Per worker, measured alone** (2026-12-04, `tests/food_balance.rs`, the second year, the workers
housed round the hall): pig farm 16 meat a worker-day, 10.5 after its feed (20 and 14.5 at 20 meat a
pig), sheep farm 0.8 (24 meat a year; the rest of what the test counts there is wool, about 100 a year since it was halved that day), farm 13.0, hunter's lodge 10.6, forager 9.8, fishery 5.8 (some
680 px from the houses). The pig and sheep farms keep one worker since that day, the owner's, and a
pig gives 16 meat, so none stands above the farm. The table above is older, with two workers there.

A farm's full field is the strongest food there is - 1,200 to 2,000 meals a year, three to five
foragers' huts - but few farms have one. What holds them back:

- **Forest.** Open land is taken first now, where there is any within reach: on one map 7 farms
  of 19 had a full field by year 4, on the two wooded ones 1 of 38. A farm founded in forest
  fells a fifth to a third of its trees a year and sows next to nothing its first year.
- **Feet.** A town's first farm is marked 110 to 240 px from the hall, and the town grows over
  it: on one map the ground of its land trodden too hard to sow went from 2,250 px to 6,200 in
  two years, most of it over the winter stubble, and its field from 7,200 px sown to 4,332,
  2,341 and 1,011 in its fourth spring (found, not fixed).

**A town the villagers build, over four years** (the same runs): until 2026-11-28 not one farm,
lodge or forager's hut was founded after about day 56 (the town's reach, under *What villagers
found*): 3 farms a town to the end, and 375, 104 and 272 starved by the end of year 2. With the
reach right the farms are 14, 24 and 19 by year 4 and 40, 0 and 0 starve by the end of year 2;
the towns grow nearly twice as large (peaks of 900 to 1,500 people, 480 to 830 before) - and still starve
from the third winter (844, 1,574 and 981 dead in four years, 903, 1,370 and 1,220 before, of
a fifth to a third more arrivals over the four years). Newcomers come whatever the stores hold, 5.6 a day
and 1.4% of the town more, 17 a day at 800 people (4 and 1%, 12 a day, in these runs); a farm is founded
only when the last is built, one at a time (two at a time while food is short since these runs), and feeds
few its first two years in forest; so from year 3 most of the grown-ups have no work and the food made
does not keep up. The player's population lock is what holds a town at what it can feed. Alone and fully
staffed (`tests/food_balance.rs`, the second year, measured before the forager's change): farm 990-1,710
on open land and 360 in thick forest, forager 930, pig farm 640 (460 after feed), hunter's lodge 480,
sheep farm 144.

## The least kept in store

The workshops that make goods as they are wanted - the brick kiln, the weaver (its coats
and clothes together) and the smithy - also keep the stores stocked whatever is wanted now (the
owner, 2026-11-25: 12 pots in store and nobody at the potter's, before the potter went on
2026-12-02): they work on until the stores hold
40, or 0.3 a head of the people if that is more - 60 at 200 people, 240 at 800 (`MIN_STOCK`) - and never
under 80 bricks (`BRICKS_LEAST`). Tools take iron the arms want too: 10, or 0.05 a head - 40 at 800
(`MIN_TOOLS`). What is wanted now and a few more still counts when that is more. The goods the town plan
steers - food, wood, stone, coal, iron ore and iron - have their own targets by the people
(`PLAN_PER_HEAD`, `PLAN_FLOOR`); the mill, bakery, brewery and tannery work whatever they are given.

## Stores

Goods are kept in barns and in storage yards; the town hall keeps none (since 2026-11-29, the owner's),
and has a barn and a storage yard beside it from the start. Each store holds its own goods: a barn 1,000
in all, a yard 600, whatever they are, and a few carts besides. A barn keeps food and its makings -
forage, meat, fish, bread, potatoes, wheat, flour, honey, ale, hay, and the barrels food is kept in - and
nothing else; a storage yard whatever a barn does not; no good fits in both (the owner, 2026-11-22: until
then a barn took every good and a yard all but what spoils). People carry what they gather to the nearest
store with room for it, eat at the nearest store that has food (a store with none is no supper: they walk
on to one that has - or, with every store empty, to a market with food on its stalls however far, since
2026-11-24 - and go hungry only when there is none in any store, on any stall or in their own pantry), and
fetch fuel and workshop sacks where there are some. What a full store cannot take is carried on to
another, or set down over its room: nothing is lost (since 2026-11-24, "The count"). Never in the town
hall, which keeps nothing (since 2026-11-30, the owner's): with no room anywhere, over the room of the
nearest store that keeps it - a camp struck, the stores full, puts what it held into them, not into the
hall. (A store you pull down leaves its goods in a stack where it stood.) Fires, building sites and the
like use only what has been carried to them (see "Nothing teleports"). Pointing at a store shows its card
(see "Building cards").

### What a store gathers and sends away

Every store has a setting for every good it keeps (a storage yard, a barn, an armory, an
arrow supply and an explosive storage always on `AUTO` since 2026-12-03, the player setting what
they take and how much instead: *Targets*, below):

| Setting | What the store does with the good |
|---|---|
| `PULL` | Gathers it: haulers bring it from other stores |
| `EMPTY` | Sends it away: haulers carry it off to a store that gathers it, or failing that to one nearer the middle of the village |
| `KEEP` | Neither: it stays where it was handed in |
| `AUTO` | The store works out which of the three it is, from what stands around it |

Every store starts on `AUTO` for everything. A building looks to the nearest store that keeps a
good. The store **pulls** a good if anyone who uses it looks to that store, **empties** it if only
those who make it do, and **keeps** it otherwise. It is worked out again whenever something is
built, marked out or removed.

| Uses | Goods |
|---|---|
| Houses | Forage, bread, fish, meat, potatoes, wood, coal |
| Market | Forage, bread, fish, meat, potatoes |
| Windmill / bakery / smithy / carpenter | Wheat / flour and coal / iron / wood |
| Brewery | Honey, wheat, potatoes, barrels |
| Alehouse / fire pit | Ale / wood |
| Mines and horse farms, once there are horses | Hay |
| Spinner / weaver | Wool and hemp / yarn and leather |
| Brick kiln | Clay, coal (wood till 2026-12-02) |
| A house earning its new roof | Stone (shingles) or bricks (tiles) - all of it, not topped up at half |
| A building site | Everything it is built of |

So the yard beside a forester out in the forest empties its wood toward the houses, and the
warehouse beside a mill gathers wheat.

**Ticked goods** (since 2026-12-02, the owner: "a way to disable input of resources"). A storage
yard or a barn takes the goods ticked on its card - all of them to begin with. An unticked good
has no room there: nobody brings it or hands it in, and working out what a store gathers looks
past it to the nearest store that takes it. What the store already holds of it is carried away to
a yard or barn that takes it, anywhere, as long as one has room (`Building::barred`, `Command::Bar`).

**Targets** (since 2026-12-03, the owner: "0 is no target. but if you set 100, haulers will want
to fill up to that number"; in place of setting whether a yard or barn gathers a good or sends it
away). Each good at a yard or barn may have a target (`Building::targets`,
`Command::StoreTarget`), at most what the store has room for:

- A store under its target is filled up to it, by whole loads, from another yard or barn.
- Between yards and barns only what is **over** a store's own target is moved, for any reason;
  with no target, all of it. Whoever uses a good - workshops, building sites, houses, markets,
  soldiers - takes it from the nearest store whatever its target.
- Which store it comes from is weighed: what there is to carry, up to a load, over the walk. Less
  than a load is fetched only from within `TARGET_NEAR` (300 px) - unless the whole target is less.
- A good with no target is still evened out between the stores as the table above says, after the
  targets; a store with a target is never brought more than that this way. (It may hold more: people
  hand in what they bring at the nearest store with room, and a nearly full store sends a load on.)
- A store that has run out of a good used near it is brought a load urgently, target or not.
- An armory, an arrow supply and an explosive storage have ticks and targets too. With no target
  they stock themselves as ever, from any store. With one they are filled up to it, and between
  them only what is over a store's own target is moved; a yard or barn is never filled from them.
  Their loads go first, as all the soldiers' do. Explosives - black powder, fire shells, thunder
  shells - are kept in the explosive storage or a yard, never in an armory or an arrow supply.
- The other loads to a target, and unticked goods carried away, wait for other work - but at least one errand in
  `TARGET_TRIPS` (10) is one of them while there is one to carry, before all but the starred
  sites, the soldiers' loads, arms waiting at a smith and an upgrade's materials. While a logistics
  center's haulers wait for loads, the carrying is theirs.

Click a store to pin its card. On a garrison's, a tower's or a logistics center's, click a good to change what the store does with it: gather (pull), send away
(empty), keep, and back to auto; the mouse over a good names it with its setting, "(auto)" if the
store worked it out, "(set)" if you did. **A yard's, a barn's, an armory's, an arrow
supply's and an explosive storage's card** lists its goods two side by
side, as the statistics do (since 2026-12-03, the owner's): a box, the small icon (the name in its
tip), what is here, and the target between a - and a +. A click on the box or the icon ticks the
good or unticks it (the icon dimmed). The - and + step the target by 10 (Shift 100, Ctrl 1,000; arrows by the sheaf of 20),
a click on the figure types it (Enter sets it, Escape leaves it; Tab sets it and types the good
below it, down the left column and on down the right, Shift and Tab the one above, round from the
last to the first: since 2026-12-06); it is gold once met, red while
the store holds less. Over the goods, CHECK ALL and CLEAR tick and untick them all, pressed in
when all are; the targets stay. Its health is under its capacity. The town hall has no card since 2026-11-29: what it stored is its barn's and yard's, each
clicked for its own; clicked, the hall opens only the town plan. `Esc` or a second click closes it.

### Building cards

Laid out as the owner's reference screenshots (2026-11-18): the name centred over a rule, then
rows of a label at the left and its value at the right, rules between sections, goods as icon and
figure. A problem is one short red line; there are no hints and no descriptions. Clicking a building pins
its card at the right; pointing at one shows only its name, its first figure (workers, grown-ups,
builders) and any problem. A bridge keeps its line of text.
- **An animal farm** (pig farm, sheep farm; since 2026-11-29, the owner's): a block for each thing it
  gives, as a workshop's - the feed eaten at midnight (the kind most kept there as its icon; a day's
  worth, here/most) > what comes out, and a ring to the midnight it comes on, by the clock, not by the
  people at work (empty with no keeper or the pen still to clear, or a pig farm short of feed). Pig farm:
  feed > piglets (today; FULL at 12) and SLAUGHTER > 32 meat (the ring over the nights till the herd is
  full, and the one after). Sheep farm, which grazes and eats nothing: WOOL > tonight's shearing, LAMBS >
  +head (today in spring, else the ring to spring), CULL > meat (the ring over the year to the first night
  of autumn). Each tip says when. Horse farm (since 2026-12-02, the owner: "you know when the next horse
  is gonna be produced"): hay (a unit a horse a day, none while they graze) > +1, the ring how far the
  next foal is raised - it comes of the breeders' work, not at midnight: one for every 16 hours of a
  breeder's (`HORSE_TICKS`) - and the tip when it comes, from the work left shared by the breeders over
  today's working hours left and then whole working days (TODAY, TOMORROW, IN 3 DAYS); no ring, and why,
  while nobody works there, the pen is still to clear, the horses are unfed or no horse is wanted at a
  mine or for a cart.
- **A store**: "On fire", or "Nearly full: wood, stone" in red; pinned, then every good it can keep.
  A barn's, storage yard's, armory's, arrow supply's and explosive storage's are the list above.
  The others' (logistics center, towers, garrison, field camp) are icons, each with the amount, a
  bar for how full its room is (amber when nine tenths full), and a mark for what the store does
  with it, set by a click: a green arrow down (gathers), a red arrow up (sends away), a dot
  (keeps); the good under the mouse is named in a tip beside it with what the store does with it.
- **A house** (in pictures since 2026-11-23, each with its words in a tip on the pinned card): a person
  for each grown-up's bed, filled for each there (no children since 2026-11-26, the owner's); its roof
  (thatch gold, shingles brown, tiles red) with its tier; the roof coming, and where its drinkers go; its
  troubles as signs - on fire, no food (food crossed), cold; then its food and its fuel as icons. (Its
  contentment and wants till 2026-12-03.) Pointed at: the people and the troubles in words. Clicked, thin
  white lines run from its door to each of its grown-ups (see *Who lives and works where*).
- **A building site** (in pictures since 2026-11-23): its builders as people against how many it
  takes, a hammer and a bar for how far built; "waiting for wood" as the wood's sign, crossed;
  then **Materials required**: its wood and stone brought to it - built in or lying on the site -
  against all it costs, "0/15" for a small site just marked, filling as the haulers set it down and staying full
  while the builders use it up (since 2026-12-01, the owner's; from 2026-11-21 **Left of total**,
  what was still to be used; before that, what was on the site against what it still took). Pinned, a star left of its name (since 2026-11-18; at the top right until 2026-11-23): clicked,
  the site is starred and its card shows a small green star with its place, 1, 2, ... in the
  order starred; clicked again, the star goes. Free hands build the starred sites before any other, the first starred
  first, and bring them what they lack before any other load (see below). **Ctrl+click** on the star
  stars every site of that kind still going up, in the order they were marked, after those starred
  already; with all of them starred, it takes all their stars away (since 2026-11-30, the owner's;
  the star's tip says CTRL+CLICK: EVERY HOUSE SITE).
- **A wall** (or a moat, or a gatehouse in one; since 2026-11-27, the owner's: none had a card
  before): a click on any piece of it opens the card of its whole line - how many of its pieces
  stand of all ("Built 3 of 7"), its builders, a hammer and a bar for how far it is built, and
  **Materials required**, the stone and wood brought to all of it against all it takes - a piece
  standing as all of its own (since 2026-12-01; **Left of total** before, what it still took). Pinned while any of it goes up,
  the star stars every piece of it still going up at once (and clicked again, none): the
  whole wall built and supplied first. The town's haulers carry to its pieces as to any site,
  though they never build.
- **Any other building**: workers against its places; "Not needed now" (dim) or its problems -
  pinned as signs since 2026-11-23 (see the workplace card below), pointed at in red words:
  "Nobody works here", "Short of wheat", "Full - waiting for carriers", "Out of wood", "Horses
  not fed", "On fire".

The settings give the haulers their loads:

- A pulling store under half full of a good draws it from the nearest store that empties it, or
  that keeps it and has a load to spare. One that has run out altogether draws from any store with
  three loads or more, and that load is urgent.
- An emptying store sends what it holds, five units or more, to the nearest pulling store with
  room - or failing that to a keeping store nearer the middle of the village.
- A keeping store nine-tenths full of something sends a load to the nearest store with room to
  spare.
- A store among houses that has run low on food altogether (under a tenth of its room) is brought
  whichever kind another store has most of.
- A workshop with people at work and under a quarter of its stock left to work on is brought
  more from the nearest store that has it. (Its own people set off for more sooner, at half:
  *Workshops fetch their own*, below.)

### The town plan

Since 2026-11-18 the town aims to hold so much of each group of goods, and its industries work
toward that rather than stopping dead at a fixed stock (the plan and what is still to come:
[town-plan-plan.md](town-plan-plan.md)):

| Group | Aims to hold | Never less than | Made by |
|---|---|---|---|
| Food | the lean days' worth and six more, per villager | 100 | foragers, hunters, docks |
| Wood | 4 per villager | 200 | foresters |
| Stone | 1 per villager | 80 | stone quarries |
| Metal | half a coal, half an iron ore and half an ingot per villager | 30 of each | coal and iron mines, smelters |
| War | what the garrisons want: a reserve of kit for their free places (one of each weapon for every tenth villager), arrows for every bowman, armour for every soldier without | - | woodwrights, weaponsmiths, arrowsmiths, leatherworkers |

A good's target is never more than the stores have room for, and once there is as much of it as
the stores have room for - what waits where it was made and what is carried counted in - none of
its industry's places are wanted (since 2026-11-26: till then a worker stayed on, idle). How many of an industry's places are
wanted falls smoothly with how much the town holds against its target, so a few keep working as
others stop:

| Held against target | half or less | three quarters | the target | one and a quarter | one and a half or more |
|---|---|---|---|---|---|
| Places wanted | all | 84% | half | 16% | none - but one worker stays on until twice the target |

**The town plan panel** (since 2026-11-18): a click on the town hall shows it at the right, and
nothing else (since 2026-11-29, the owner's: the hall's card and the town screen opened with it
before); a second click closes it. Its two tabs, PLAN and ARMY (since 2026-12-04), are the plan and where
the militia are hired. (From 2026-11-21 to 29 the house at the top of the left-hand
buttons opened it too; it shows the town screen now.)
- **Shares:** a slider for each group - food, wood, stone, metal, war - sets its share of the
  work; moving one moves the others, so the whole is always 100%. A group's aims are multiplied by
  its share against an even one (a fifth): 40% doubles them, 10% halves them (never under a
  quarter nor over three times, and never under the floor). The war group's aim is what the
  garrisons want, so a larger share of war keeps the smiths at it longer. Since 2026-11-23 each
  group is shown by a good's icon (bread, wood, stone, iron, a sword) with its share, and under
  its slider what it holds of its aim, yesterday's change, and the people icon with those at work
  of the places wanted (`3>1`: wants 3, the plan can give it 1) - every figure's words in a tip
  on hover. Under WORK the plans and the groups. (From 2026-11-24 to 27 the hall's build
  area was below a rule - its AUTO BUILD box, slider and zones, now on a town planner's panel
  only.) The plan has a pin of its own: pinned, it stays open whatever else opens
  or closes till its X.
- **Roads:** the stone a day for stone roads was here from 2026-11-25 to 27; it is the paving
  yard's since (see *Stone roads*).
- **Ready-made plans:** Peace (food 30, wood 25, stone 20, metal 15, war 10), Growth (25, 30, 25,
  15, 5) and At war (20, 15, 10, 20, 35). The town starts on Growth (since 2026-11-26, the owner's;
  before, a fifth each). A save keeps the plan it had.
- **For each group:** what the town holds against its aim and yesterday's change, then how many
  work for it against the places wanted - or, short of hands, the places wanted and how many it
  will get, in red.
- **Short of hands:** when there are fewer free hands than the planned industries want, they are
  shared out by the shares: each group gets up to its share, and what one cannot use goes to the
  others by theirs. The free hands are the grown villagers with a home, less those the work order
  keeps where the plan cannot draw them from (at a trade ahead of all the planned ones - the
  farms, at first - on the watch, at a stall). The forecast shows a change of shares at once;
  the town follows over the next hours.

**What arms take** (since 2026-11-18): the arms the garrisons still want raise the aims for what they
are made of - a sheaf of arrows a wood and an iron, a shield two wood and an iron, a bow two wood, a
sword or mail two iron and a coal, wooden arrows a wood - and for each iron, an ore and a coal to smelt
it. (Not mail's two leather: the plan has no aim for leather.) So a larger share of war sets the
foresters, the coal and iron mines and the smelter to work as well as the smiths. And an industry that
holds under half its aim with every place filled gets another workplace from the villagers, while there
are free hands and wood for it (*What the villagers do on their own*).

**Minimum targets** (since 2026-12-01, the owner's: "so the player can set what he thinks are
good targets"): the statistics panel has a field at the end of every good's line, MIN TARGET,
clicked and typed (Enter sets it, Escape leaves it, 0 takes it off; Tab sets it and types the next
good's below, Shift and Tab the one above, round from the last to the first, the panel scrolled to
it: since 2026-12-06), with a - and a + either side of it
(since 2026-12-02, the owner's): 10 a click, Shift 100, Ctrl 1,000, never under 0 (arrows by the arrow,
as typed); it shows 0 with none set, gold
once the store holds as much, red while it holds less. While the town's count of a good (as the
panel's STORE: what waits where it was made and what is carried counted in) is under its minimum
target, its makers work as if the town were short of it and want every place, whatever the plan
or their own keep says - where full stores stopped them, they still do. It reaches: wood, stone, coal,
iron ore and iron (the plan's aims); wild food, meat and fish (each its own: foragers and mushroom farms,
hunters, docks, though the town has food enough); tools, bricks, coats and yarn (their stock aims); clay,
sulphur, crystals, black powder, cannons and rune stones (their keeps); barrels, hand carts and horse
carts (the carpenter's wants); and the smiths' arms (the garrisons' wants). What is made whenever it can
be - flour, bread, ale, leather - and the farms' and herds' goods, which go by the seasons and their
animals, it does not change. A save keeps the targets.

**The nearer worker takes over** (since 2026-11-18): once a day, at midnight, two workers of the
same trade at different workplaces swap them when each walk gets at least 8 px shorter; and a
free villager living 60 px nearer a workplace than its furthest worker takes that worker's place,
who is then free. No workplace gains or loses a hand by it; the watch and the stalls are left as
they are.

**People move house nearer their work** (since 2026-12-03, the owner's; before, nobody moved). By
day everyone looks for a nearer home about every seven hours, one by one - a family is no tie:
into a free place, or changing homes with whoever lives there, whatever their work, if the two
walks get at least 20 px (a cottage's width) shorter in all. The children of a house left with no
grown-up go to the nearest home that has one and a free child's bed; while there are not beds
enough, the last grown-up stays. Nobody moves while the dead are about.

Those not wanted are let go, the one living furthest from the work first, and become free hands
(hauling, building, felling) - and the first the garrisons recruit. Any other workplace (a mill,
a bakery, a smithy and so on) lets its people go once it has had nothing to do for a whole day,
and takes people on again as soon as there is work. Farms keep their seasons. Free hands fell
trees only while the town holds less wood than twice its target (and the stores have room), and
pick up loose stones likewise (only up to the target before 2026-11-20). In a village built by the headless `ui` scenario, after twelve
days 34 of 94 villagers are free (21 of 97 before), with wood at 450 against a target of about 376
(751 before).

A starred site (its card's star) comes before everything: whoever has free hands builds the first
starred site that has room for another builder and wood or stone to build with, else carries it
the nearest load it waits for - then the next starred site - and a builder at an unstarred site
leaves it while one calls; a starred site's wood and stone are kept full, always urgently. Its
star goes once it stands. People at their jobs keep working. Loads into the soldiers' buildings and stores (armory, arrow supply,
towers, ballistas, garrisons, camps) go before any civil load - in war, from a day before a raid until the dead are gone, before a
starred site too. So do arms waiting at a weaponsmith or arrowsmith, fetched from the first one made and carried
straight to a garrison that wants them, else to the nearest armory or arrow supply (since 2026-11-24, the owner's: they
used to wait for five, after every building site, and went to the hall first). Otherwise, whoever has free hands
takes the nearest urgent load into a workplace or a site that has run out before any building work (a market's site too, since 2026-11-30: it was left out, and one waited two days by the hall); otherwise the nearest load, an urgent one counting as four times as near; at
most four loads are set out at a time between two stores. Free hands are the villagers without a
trade, the logistics center's haulers, and the crew of any workplace that has nothing to do - its production target met, its yard
full, or nothing to work on - until the town plan lets them go. Such a crew carries out what its own workplace has made before it
looks for other work.

Barrels: the first settlers bring ten. Each of the first twenty in a store gives it room for ten
more food, meat, fish and ale. Each also keeps twenty of fish and meat: of a catch or a load of
meat handed in at a store whose barrels are already full, a third spoils (counted as used, and shown in the food's table: since 2026-11-24). A brewery fills one with
every batch, so the barrels go out of the stores with the ale.

### The build area and its zones (since 2026-11-23, the owner's)

The villagers used to build across the world and beyond the walls. Now they mark out buildings
of their own only inside a **build area**: a circle round every town planner (a building in the TOWN menu,
30 wood, only the player builds one) - not round the town hall since 2026-11-27 (the owner). What you mark
yourself goes anywhere, as before.

- **How wide**: the BUILD AREA slider, 0 to 100% of 1,000 px (1,600 until 2026-11-24, the
  owner's). 100% to begin with. At 0% that planner has no area: with no planner's area the
  villagers build nothing at all.
- **How far on foot** (since 2026-11-30, the owner's): a spot inside the circle is still refused
  when the walk to it from the planner, the way the villagers go, is longer than 1.5 times the
  area's radius - three quarters of the circle across (1,500 px at 100%; `PLAN_WALK`). Round a
  bend of water still goes; across a lake, a day's walk round its end, not.
- **Where the sliders are**: on the panel a click on a town planner opens, its PLAN tab (the hall's on the
  town plan from 2026-11-23 to 27); a planner's site opens on its SITE card - its progress and what
  it needs - with PLAN a tab away (since 2026-12-06), to be set before it is built.
- **The ring**: while a town planner is pointed at or its card is pinned, every build area is
  ringed on the map, that one in gold; while a town planner is being placed, its ring at full
  size.
- **Where areas overlap**, a spot is the nearest planner's.
- **Zones**: under the size, four sliders say how much of each kind of building goes in that
  area - HOMES (houses, fire pits, markets, alehouses, fire brigades), FARMLAND (farms, foragers, hunters,
  fisheries, hay cutters, sheep, pig, horse and mushroom farms, mills, bakeries, breweries), WORKSHOPS
  (foresters, mines, smelters, charcoal burners, clay pits, kilns and every workshop, the haulers) and
  STORES (barns, storage yards, armories, explosive storages). They are weights, one planner against the
  others: the planners take turns at each zone, each as often as its weight is of all their weights
  together. With homes at 100% round one planner and 100% round another, half the houses go to each; at
  100% and 25%, four in five to the first; at 0% none ever go there. With one planner alone its weights
  change nothing but at 0%, which stops that kind altogether.
- **A town planner out on its own draws building to it**: on its turn the villagers look for a
  spot about the planner itself (and the houses or workshops already in its area), not about
  the hall. One whose area holds the hall plans about the hall and its town, as the hall did.
- **What it does not cover**: mines, fisheries, clay pits and bridges still go only where the
  ore or the water is - so only if that lies inside an area; a farm's own house goes with the
  farm whatever the homes' weight; anything of no zone (bridges, towers) goes anywhere
  inside an area. The tents the homeless pitch and the roads are not planned.
- A small area fills up, and then the villagers stop building there. That is the point of it.

The clerk does nothing: one villager sits in the office by day, last in the work order (set its
workers to 0 on its card to have the hand back). Saves from before 2026-11-23 do not load.

### Carts

Whoever sets out from a store with a load to move takes a cart if the store holds one: a
logistics hauler a horse cart while one of the spare horses is free to draw it, else a hand cart;
anyone else helping out - a fisher with no fishing, a smith with no iron, the jobless - a hand
cart only (the owner, 2026-11-22: until then they took horse carts too). A hand cart carries
three loads (30), a horse cart six (60) and goes 1.4 times as fast - so one hauler takes several
of the loads waiting. Once the load is delivered the cart goes back into the store it was
delivered to (any store with room for carts).

A hand cart is a planked bed four pixels square on two wheels, its shafts in the hauler's hands.
A horse cart's bed is nine long and five wide on four wheels, its horse nine long before it, the
driver riding it (since 2026-11-18; settlers' wagons the same). The load shows in the bed: logs, lumps of stone, coal or ore, sacks. Carts are
drawn at any angle and follow the road round its bends. Carts in a store stand beside it, two
hand carts on one side and a horse cart on the other, where there is room.

Every mine also keeps a horse cart of its own and a third horse to draw it, parked at its side
with the horse hitched. Once 10 of its stone, coal or ore wait, its first miner loads the cart,
drives it to the nearest store with room (the yard by the mine, as a rule), and brings it
back, the horse to the pen. Haulers leave a mine with its own cart alone while its yard has room;
a full one they fetch from too (since 2026-11-24: with the cart out it once stood full). A horse farm breeds the
mine's third horse along with its pair; if the driver dies on the road, the mine's cart is lost and the
mine is sent another horse (a store's cart, and any load, goes back into the stores: "The count").

**A forester's hand cart**: a forester's hut keeps a hand cart of its own, and no horse. The
foresters stack their logs at the hut instead of carrying them to a store (up to 15); once 10
wait, the one who brought the last of them loads the cart, pushes it to the nearest store with
room and back, and parks it by the hut. Haulers fetch from the stack too.

The spare horses are those not at a mine, a fire brigade or a mason's, nor a horse farm's breeding pair.
Each logistics center is sent one for every horse cart it keeps. They are fed each morning where they
stand, and only then can they draw a horse cart; each horse cart in use takes one. A horse farm breeds a
horse for every horse cart as well as three for every mine.

The hauler's six haulers (twelve once it is upgraded) do nothing but carry. Of the loads waiting they take
the one with the most wanted for the walk (since 2026-11-20): what they can carry of it over the way to
the store and on to where it goes - ten wood wanted a little further before one wood near; loads into a
workplace or site standing idle for want of them still come first: each goes there first in the morning
for a cart or a horse cart, keeps it all day, and puts it back at the end of the day. With nothing to haul
they wait at the center; they never go felling or foraging. Spare horses not out with a cart stand tied at
its rail, eight to a center, noses in the hay. A logistics center gathers carts, horse carts and hay from
the other stores.

**A site is cleared whole before anything goes up** (the owner's, 2026-11-29): its builders fell
every tree and then mine every loose stone on all of its ground - under it, a strip of 6 px round it
(since 2026-12-04, the owner's; 2 before), at its door, in its garden and yard, and a mine's horse gin or
an animal farm's pen. No tree or stone there is ever just gone (the
owner, 2026-12-04: "we should always clear the stones like we clear trees"): the wood and the stone go
to the building as far as it needs them, and the rest waits there for the haulers. A stone takes as
long as a tree. Only the town hall and its stores, which stand at once at the start of a game, have
theirs cleared at once, and the wood and stone are kept. What its builders leave of a pen's trees, its
own people fell first: a new mine's miners, a shepherd, a horse breeder. The trees and stones in a
farm's field are its farmers' to clear.

Every horse belongs somewhere: to a mine, a fire brigade or a mason's, to a horse farm, or - one that came
with settlers - to the nearest horse farm, else a logistics center (farms kept two in a pen by the barn
until 2026-11-20; no longer), else the town hall. Each morning a mine short of its pair is sent a horse,
from the nearest horse farm with more than its breeding pair or from a wagon's horse; once at a mine, a
horse stays there for good - its building pulled down, it is led off as one that came with settlers (since
2026-12-04; gone with it before). Then the horses eat, where they are. In spring and summer the horses at a
horse farm, a mine or a farm's pasture graze their pen and need nothing else, while at least 30% of it is
grass (unworn ground that grows, with nothing on it but stubble). Otherwise a unit of hay each - two at a
mine or quarry, its gin pair and its cart horse alike (`MINE_HAY_PER_HORSE`, since 2026-12-02, the
owner's: six a day for a mine's three) - hay is their only feed - of what is kept where they stand (a
store's own, or the hay haulers bring to a mine, a horse farm or a farm), all of it or none: short of
enough for every horse there, none is eaten and none is fed. A mine's pair walks the horse gin while its
miners are at work, round and round the pole, and the mine digs 30% faster (half again as fast until
2026-12-03) - but only on a day both were fed; otherwise they rest in the mine's pen by the hay. A pair
come after the morning's feeding, or whose hay comes after it, is fed once the hay is there (or, in
spring and summer, grazes) and works the same day (since 2026-12-05; till then it waited for the next
morning, "HORSES NOT FED" all its first day). A horse
farm's herd goes about its pen in pairs between the grass and the hay; it raises more only while its herd
is fed and horses are wanted. Fed horses beyond the farms' breeding pairs, and wagon horses, are the spare
ones that draw horse carts. Hay comes from the farms and the hay cutters: while the stores hold less than
the horses need - eight days a horse in spring; from summer on enough for every horse until next summer (a
mine's counted twice), as far as the stores have room - a farm mows the grass on its land in summer and
autumn once the day's reaping is done (up to 600 pixels a day, 5 to a unit of hay - since 2026-11-19, was
300 and 20; the mown grass grows back as stubble that can be mown again), and every second unit of wheat
reaped leaves one of straw. The hay waits at the farm for someone to carry it in to a barn. The first
settlers bring 40 hay to the barn beside the town hall, and until a farm stands, whenever the stores hold
less hay than the horses need (and the grass is not under snow), villagers with nothing else to do mow the
grass 25 to 140 px from where they are with a scythe, 5 pixels to a unit, five units to a load carried
back to a store.

Loose stones lie in fields (since 2026-11-20, as Banished has them; scattered pixels before): where a slow noise rises, stones of 3 to 9 pixels across, lit on one side - most on rock and gravel, fewer on poor ground, rarely on grass - and since 2026-11-26 under the trees too, a third as many as in the open on the same ground, hidden by the crowns till the trees go (on a 4096 map of lake land 752 of its 1,848 stones). **They make a stone map, like the tree map** (since 2026-11-26, the owner): each stone is one thing, giving 1 to 5 stone by its size, and is mined whole in one trip - a while at it for each unit (150 ticks; four pixels picked up at 38 ticks each before), carried in, and gone for good. Anyone with nothing better to do mines them while the stores have room for stone, once felling and foraging have nothing for them - before those while the stores hold under 20.

Goods: forage (what foragers find and kitchen gardens grow), fish, potatoes, wheat, flour,
bread, meat - all of them food - and honey (for the brewery; no longer eaten since 2026-11-19, and
milk is no more), wood, stone, coal, iron ore, iron ingots (the iron the smiths work), hemp, hides, leather (hides tanned at the tannery),
tools, yarn, wool (shorn at the sheep farm), coats (woven from yarn by the weaver; clothes till
2026-12-03), warm coats (2 yarn and a unit of leather, from the weaver; since 2026-11-30, the
leatherworker's of leather and wool before), clay (dug at a clay pit by water), bricks (fired from clay at
the brick kiln; roof tiles until 2026-11-25), and wooden spears and wooden shields (from the woodwright,
for the militia; since 2026-11-26). The top bar shows all the food as one number; pointing at it lists
each kind, with a TOTAL row (since 2026-11-30). Beside the number, in brackets: **how many days the food
lasts** at winter's rate (since 2026-11-21). It counts the stores, the markets and the houses' pantries; a
meal a day for everyone, for every soldier fed from the stores and the pigs' feed; less what the hunters,
fishers, foragers and pig farms made a day on the winter days already gone by - nothing before the first
winter, the worst case. If more is made than eaten, it reads OK. The town screen's FOOD LASTS is the same
figure. Whoever brings food in eats of it first; the rest is for the others. At a market or a store people
eat meat first, then fish, then bread, then forage, potatoes, wheat and flour (as porridge); at home,
whatever the pantry holds most of (since 2026-12-03). Hides go to the tannery, and its leather to the
leatherworker, the weaver and the weaponsmith; wool and hemp are spun into yarn at the spinner's, and yarn
woven into coats and warm coats.

Wheat comes in as grain. It can be eaten as it is, but milled and baked it goes half as far
again: a miller carries a sack of grain from a store to the mill and brings back flour; a baker
does the same with flour and bread.

Workshops fetch their own (since 2026-11-23, the owner). The mill, bakery, mushroom farm, smithy, smelter,
spinner, weaver, tannery, brick kiln, leatherworker, brewery, carpenter's, woodwright, weaponsmith,
arrowsmith, black powder maker, cannon maker, bomb forge, stone circle and crystal mine each keep a day's
work of what they work on and of their supplies (for the full crew, 45% of a day each: a bakery about 54
flour, a smithy 14 iron; never under a load), where one load was kept before. When a batch is done with
the stock down to half, one of its workers sets off for more from the nearest store - with the workshop's
own hand cart if it stands there, three loads at once - and brings the cart back to stand at the workshop.
What they make goes out the same way, a cart's worth at a time, and only to a store with room for it: with
none, it waits on the shelf and the work stops (before, a load with nowhere to go was taken to the hall
and what did not fit was lost). Each such workshop wants a hand cart from the carpenter's, carried there
like any supply ("OUT OF CARTS" on its card only once there is a carpenter's); the carpenter's makes one
for each besides the town's own. Haulers still bring the stock, but only once it is down to a quarter, and
such a load weighs half in their choice unless the workshop is out.

Tools make farmers work up to half as fast again, masons up to 30% faster, miners up to 30% faster
(`MINE_TOOL_BOOST`, since 2026-12-02, the owner's; half as fast again before), foresters up to 15% faster
(`FORESTER_TOOL_BOOST`, since 2026-12-01, the owner's; half as fast again before) - and since 2026-11-30
(the owner's) the workers at the black powder maker's, cannon maker's, bomb forge, carpenter's,
fletcher's, weaponsmith's, woodwright's, smelter and brick kiln up to 15% faster (`WORKSHOP_TOOL_BOOST`),
kept, carried and worn out the same way. The smithy makes its own and uses none; the weaver's, spinner's,
leatherworker's and tannery and the food trades use none. Each farm, forester's, mine and workshop of
these keeps its own (since 2026-11-23, the owner: until then the stores' tools counted for the whole town
and one in sixteen vanished from the store each day): up to two for every place of work, carried there
from the stores by the haulers and shown on its card. With a tool for every place it works at the full
pace, in proportion with fewer, at the normal pace with none. Each worker wears out a tool after 12 days
of work there (`TOOL_LIFE`; 16 till 2026-12-02) where it makes the work 15% faster, and as much sooner
where it does more (`TOOL_LIFE_BOOST`, since 2026-12-02, the owner's): 12 days at a forester's or
workshop, 6 at a mine, quarry or mason's (30%), 3.6 on a farm (50%) - not winter at a farm, nor time off.
A workplace with fewer tools than places is brought them urgently, and a load of tools counts twice its
size when a hauler picks what to carry; a hauler takes no more than the workplace has room for. The smithy
forges only while the stores hold fewer than the workplaces are short of (or than *The least kept in
store*). Scarce iron goes to tools first (since 2026-11-23, the owner's: tools speed the mines that dig
the ore): of the iron in the stores, what the tools still wanted take - an ingot for two, less what the
smithies hold - is kept from the weaponsmiths and arrowsmiths, and till a smithy is marked out the 10
ingots its founding waits for. After the tools, swords come before mail, and iron arrowheads share the iron with them (since 2026-12-03,
the owner's; after both before): an arrowsmith makes wooden arrows only with no iron to spare, and is
brought none for them. A workplace out of
tools says so on its card and the status overlay only once the town has a smithy.

Markets are where the village is fed. Each keeps a stock of its own - up to 60 food - which the haulers
bring from the nearest store that has it, like any other load: two loads at a time, and urgently when the
market has run out of what it wants. Households eat supper at home from their pantry while it has food,
else at the market near them if it has food, else at a store. (With no food in any store they go to the
nearest market that has some, whatever the distance - 2026-11-24. Before, whoever lived out of a market's
reach went to the hall, found nothing, and was counted a day hungrier beside 800 meals on the stalls.)
Supper is had in the evening; one who comes home after it - a hauler, a hunter far off - still eats at the
door, at any hour of the night, and one who went a whole day without eats first thing in the morning: at
home, at the market or at a store, before any work (2026-11-24: before, they waited for the next evening,
and a third of a town of 300 had missed a day). Households carry food home only while the stores
themselves hold more than a few days of it: what stands on the stalls is not counted for that. All of that
only while someone minds a stall: a market with nobody at it is brought nothing and hands nothing out.

Ale is drunk at the alehouse: of an evening every grown-up there has a mug while there is any, and works
5% faster for the next three days (`ALE_PACE`, `ALE_DAYS`, since 2026-12-03). (It brews from honey, wheat
or potatoes: barley went with the trader on 2026-11-26, and the good itself on 2026-12-02.)

There is no gold (since 2026-11-26: see *No trader, no gold*; its last words - the guards'
pay, an inn's beds by the coin - and the mercenaries' code gone on 2026-12-02).

A mine keeps what it digs in four storage slots in its yard, each a square block that appears when full.
Villagers with nothing else to do carry the blocks to a store. A mine with full slots stops digging; a
mill and a bakery keep what they make the same way, in three.

## Farms

While you place a farm, the ground it could reach is tinted:

| Tint | Meaning |
|---|---|
| None | Nothing can grow: rock, sand, water, paths, buildings |
| Red | Poor soil |
| Yellow | Middling soil |
| Green | Good soil |
| Faint orange | Another farm already reaches this ground (neighbours can work it together) |
| Thin tint | Forest: good land once cleared, which is slow |

Villagers found buildings only where they can walk to.

Each farm chooses for itself what to grow or keep, and chooses again every spring, so farms
change as the village and the land around them change. Food comes first, but not all of one
kind: good soil grows wheat, with a farm of potatoes for every two of wheat; poor soil is
shared between potatoes and grazing cattle (sheep are kept at the sheep farms only, since
2026-11-19). While the village is not short of food, up to a third of
the farms turn to hemp. Pigs are kept at the pig farms
only (since 2026-11-20; before, a large village with a surplus turned farms to pigs).

In winter, when the fields lie under snow, the farmers of a farm short of land clear forest for
next year's fields; the others fell the trees and gather the stones standing in their field, and
otherwise have the winter off. Until 2026-11-29 they spun hemp, and
wool, into yarn in the barn; that is the spinner's work now, all year (the owner: the farmers
spinning was "not logical for a player"). The weaver weaves the yarn into clothes (see Clothing).

A wheat farm grows potatoes too, on the side behind its barn, so its fields show two patterns.
The farmers carry the wheat in themselves; the potatoes, and the straw, are set down at the barn -
however much there is (15 at most till 2026-12-04, the rest lost) - and fetched by whoever has free
hands, like a mine's blocks. Up to 255 of each: past that the reaper carries the potatoes in, and the
straw is left on the field, not counted (since 2026-12-05; counted as made and lost before).

| Crop | Looks like | Gives |
|---|---|---|
| Wheat | Close furrows, turning gold | Grain |
| Potatoes | Ridged rows with bare earth between | Food; grows well even in poor soil |
| Hemp | Tall dark lines up and down | Hemp |
| Cattle | A fenced pasture, brown animals | A little meat every day (milk before 2026-11-19, at the same rate); more meat and a hide when one is slaughtered |
| Sheep | A fenced pasture, white animals | No longer kept on farms (since 2026-11-19): see the sheep farm |
| Pigs | - | No longer kept on farms (since 2026-11-20): see the pig farm |

A farm that grows a crop keeps no animals (since 2026-11-20; before, a few in a pen at the side
of the barn). Fences are
rounded, lumpy shapes, no two alike, and nobody walks through them, so no path crosses a pen; a
pasture around a barn has a gate toward the barn door.
As soon as a farm's first fields are sown it sets out three bee hives behind the barn. The
bees make honey and the fields give up to 30% more; both count for more the closer the fields
lie, on average, to the hives.

A farm in the forest is as good as one on open land: it chooses what to grow like any farm and
sows its first spring, its people felling the trees in the way as they sow (they are wood for
the village). That wood is the farm's own make (since 2026-11-21, the owner): whatever it fells
sowing, clearing for next year or closing a pen is logged day by day, and its card shows a chart
of the wood felled a day over the last week, with the year's total, under its statistics, and the
felled logs waiting at the barn under PRODUCTION, while it has felled any in the past year. Fields spread onto open grass before forest: a forested pixel counts as 40 pixels further from
the farm, except within 24 pixels of the barn, where the trees are cleared first so the farmers
do not walk round them.

Every farm grows a crop: one that keeps cattle sows potatoes round its pasture.
Each farm the villagers found gets a farmhouse a few steps from the barn door, set at an angle
of its own; whoever lives there takes the farm's jobs.

A farm that turns to animals first fences its pasture, which costs wood (one unit per ten pixels
of fence) and stops when there is none. Then the herd grows by one every four days up to its
limit; once it is full, an animal is slaughtered every four days. Meat and hides wait at
the farm for someone to carry them to a store. A farm that
goes back to crops takes its fence down.

Roads and paths do not stop a field: it goes on past them on the far side, the road or path
itself left unsown. Where a field meets a road, the farmers fence its edge instead of sowing it,
so the road and the crop keep apart. Such a fence can be climbed, but slowly.

Farms can stand side by side. Each works only its own land - the ground nearer its barn than
any other farm's - so neighbours split the ground between them, and a farm with neighbours close
by (within 79 px; 72 till 2026-11-27) reaches further out for a full field: up to twice as far. The farm aura shows
the ground that would be a neighbour's in orange. A farm chooses what to grow once a year.

The line between two farms' land is no ruler's (since 2026-12-06, the owner: "none straight lines
close to straight but it it is manual work not industry"): it wanders about 9 px to either side
of the straight line halfway between the barns, over a stretch of 40 px or so, and so does the
line where a wheat farm's potatoes meet its wheat. The land still fits together - no ground is
two farms', and where two barns stand in line a whole number of pixels apart, the line of pixels
as near one as the other, which lay unsown down the middle, is gone. Fields sown before keep their crops: where the line has moved,
the farm whose land it is now reaps what stands there, as the crop it is
(`farm-borders/README.md`).

A crop farm sows as soon as it stands, if it is the sowing season (spring and the first part of
summer) - a farm finished in the middle of spring sows that spring.

A crop farm that could not sow a full field - hemmed in by forest, or finished after the sowing
- clears the forest on its land in autumn, once the day's reaping is done, and through the
winter, until there is room for a full field next year. The trees are wood for the village.
**Its farmers fell them as a forester does** (since 2026-11-26, the owner; before, the crowns
were cleared a patch at a time and no tree felled): the nearest tree on the land is felled, cut
up where it lies, and its wood carried to the barn, onto the farm's pile of logs for its fences
and the haulers - tree by tree, about four trees a farmer a day. **The loose stones on its land
are mined the same way**, each whole, and carried to a store. A farm hand walks round the barn
to a tree behind it, and fells one they cannot quite reach - a wall, water in the way - from
within 8 px (since 2026-11-28: before, they walked straight at it, stopped at the barn's wall
and swung the axe there at nothing, a whole felling long, again and again - over half the farm
hands' time in a forest farm's first spring, and a farm in thick forest sowed nothing in two
years). While sowing, the farmers fell the
trees in the sowers' way likewise - so a farm deep in forest sows less its first spring than it
did (in a forest of a tree every 3 px, about a fifth of a field, against half a field in three
days before).

At sowing time the farm picks the year's field at once - the nearest free ground on its land,
a full field (7,200 pixels since 2026-11-27, the owner: "increase farm size of farm land with 20%"; 6,000 before) and a tenth more for what gets trodden into paths before it is
sown - and two farmers, the sowers, walk it in furrows side by side: swaths four pixels wide,
back and forth along the way the barn faces, casting seed from the right hand, the crop coming
up where they have passed. A full field takes about two days. The other farmers fell the trees
in the sowers' way and, once there are none, go about other work until the reaping. If a sower
stops (night, a meal) another farmer takes their place the next morning. A field that runs short
(built on or trodden into paths before the sowers got there) is picked again and the sowing goes
on. As a farm's field is large, villagers found another farm for every 40 of them.
No field is sown on ground another building keeps - an animal farm's pen and the lane to its
gate, an alehouse's yard - from the day its site is marked out
(since 2026-11-30, the owner's: a pen's site was sown over before its fence went up). A farmer
stopped by a building in the field - a house, a market, a stable - walks round it (since
2026-11-30, the owner's: before, they stood against it stepping to and fro, some a whole day;
a town's newest farm sowed almost nothing for three days of its first spring).

A crop is sown pixel by pixel, and each pixel grows on its own through visible stages, so a
field's colour shows how far along it is. From midsummer the farmers reap whatever has ripened.
What still stands in winter dies.

## Cards as Whisker Wood's (since 2026-11-20)

A workshop's card shows what it makes as a band - what goes in and how much, what comes out and
how much (GRAIN 5 > FLOUR 5), the time a batch takes in its tip - and beside it a ring, filled as far
as the batch at hand has gone (`art::ring`, a piece any card or panel can use). Since 2026-11-21
the mines (STONE 5, a batch at the mine's own pace) and the charcoal kiln (WOOD 50 > COAL 50, its
burn of 2 days) have the band and ring too; the time is the place's own (a windmill's
by the wind, a mine's by its deposit), and the ring comes round just as a batch is made
(`Game::batch`). A workshop's ring is its one batch (since 2026-11-25, the owner's: a smithy's ring
went from 100% to 80%, each worker having had a batch of their own and the ring showing the
furthest): every worker at it adds to the same batch at their own pace, so it fills from 0% to
100% and starts again from 0%, and holds its place overnight. A mine's ring is the mine's own (since
2026-11-24, the owner's: with several miners it jumped and lost its place): each miner at work adds
to it at their pace, so it fills steadily, holds its place overnight, and comes round to empty at
the very tick its batch comes up into the yard. Those who gather out in the open - foresters,
foragers, hunters, fishers, hay cutters, farms - have none: there is no batch to show. The sheep,
pig and horse farms have rings of their own, to the next of what each gives. A store's card,
pinned, is one page under headings (since 2026-11-21; two tabs before): STORAGE - its capacity as
a bar, what is nearly full - and LOGISTICS - every good it has room for, held or not, to set what
it gathers and sends, or a yard's or barn's ticks and targets (a logistics center's WORK and HAULING IN THE TOWN come first). Pinned, the
goods stand in groups under their names (in a store with targets in the same order, without the names), as Whisker Wood's warehouse (2026-11-20): FOOD (what is
eaten), RAW MATERIALS (wood, stone, clay, hemp, grain, hides, wool, hay), ORES AND FUEL (coal, iron
ore, sulphur, crystals), GOODS (the rest made in the town) and ARMS AND GEAR.

A workplace's card, pinned, is one page under headings (tabs until 2026-11-21, the owner's), in
pictures since 2026-11-23 (the owner: cards with less text, faster to read; every picture's words
in a tip on hover): WORK - a person per place, filled for each at work, with a - and a +; what it
makes as a block (since 2026-11-24, the owner's): every good that goes in, one above the other -
its icon, what a batch takes in gold and what is here of the most kept here ("2 14/20": red when
short of a batch) - > what comes out the same way ("1 3/15": amber at its most, or while the
town's stores are full of it and the workshop waits), and the batch at hand as a ring with its
percentage; the batch's time, what each good is and why it waits are in the block's tip. A mine
shows its ore out and its dig batch; a charcoal burner its kiln (50 wood > 50 coal). Where tools
are used (farms, mines, foresters, the mason's, and the smelter and most workshops since 2026-11-30) a second
block: the tools, one used up at a time, here of the most kept (two a place), > how much faster its
people work for them (with one a worker "+50%" on a farm, "+30%" at a mine or the mason's, "+15%" at a
forester's or a workshop), and the ring how far the next tool has worn out; a mine a third block for its horses
(since 2026-11-24): the hay they eat (two a horse a day since 2026-12-02) here of the most kept, > "+30%" while a
fed pair walks its gin (+0% without), and the ring the day their feed lasts ("-" unfed), its tip
saying how many horses there are and whether they were fed or graze; its pen; its problems as the status overlay's signs (on fire, nobody
works here, full, a good crossed for what it is out of or short of; words only for what has no
sign). STATISTICS - a bar chart of what it made each of the last six days and today so far (today's in
gold, growing as the day goes on; pointed at, a day is outlined and its tip names that day's
figure alone, off the bars the year's; since 2026-11-24 for foragers' food, hunters' meat and
fisheries' fish too), and the past year's total at the right; then a ringed dot with how many the town plan wants
there, and a gold padlock with the most the player allows. Then its goods as icons - on a
workshop or a mine (since 2026-11-24) only what the blocks do not show (a hand cart, hay for its
horses), in one grid without names; elsewhere, as farms and hunters, under two names:
PRODUCTION - every good it makes, by-products too (a hunter's hides, a farm's straw; a product
clicked is switched off or on), with no figure a day under it since 2026-11-29 (the owner's: the
STATISTICS chart shows each day) - and NEEDS, everything else it has in stock and its supplies,
each with its fill bar (a market: STALLS). **The - and +** set the most who may work there (down to none,
up to all its places): those over it are let go, and the town plan fills no more than that; the
figure shows gold while set, and + back up to all its places hands the building back to the plan;
with Ctrl or Shift held, - goes straight to none and + to all.
**The star** left of its name (since 2026-11-23; a PRIORITY switch across the card from
2026-11-21) switches the workplace first or back, as a site's star puts it first: put first, its
places are filled before every trade's (only the hall's night watch comes before), drawing hands
from any other work however far away it is, and all its places are wanted whatever the town plan
says (up to the most set with - and +); its people are the last a garrison takes. The star shows
gold while on, and the card pointed at says so too. Not on a logistics center, the hall or a market.
**The switch** right of the star (a power sign; since 2026-11-30, the owner's: "I want to be able to
disable a building") **disables the workplace**: nobody works there - its people are let go to
other work at once - nothing is made there, and nothing is carried to it but its horses' hay;
what it made and has waiting is still fetched. The town plan does not found another of its trade
in its place while it stands disabled. The switch shows red while it is off, its card says
DISABLED - SWITCHED ON AGAIN BY ITS SWITCH (with the sign), and the status overlay (R held) shows a red power sign
over it. A click switches it on again; putting it first (the star) switches it on too, and
disabling it takes it off first. Only on built workplaces with a star - not on houses, stores,
military buildings or sites.

## What a building made

A workplace's card shows what it made yesterday and over the past year - the last 32 days,
whatever the date (`Building::made_days`, since 2026-11-20; before, this calendar year only).

## Ground a building keeps

Since 2026-11-20 some buildings keep ground beyond their footprint, which nothing else may be
built on ("THAT GROUND IS KEPT CLEAR"), and none is placed where its ground is built on or on
ground another keeps: an alehouse its drinking yard - the tables and benches, 27 px across and 8
deep before it, and 11 px wide down its free side.

Since 2026-11-22 (the owner's: a house could be built in a sheep farm's pen while the farm went up,
its fence standing only once it was finished; and two sheep farms side by side had their pens over
each other, a shepherd stuck against the other's fold) a sheep, pig or horse farm keeps its pen and
the lane along its shed to the pen's gate, from the day the site is marked out. No pen goes on another's, nor on an alehouse's yard; two
sheep farms side by side stand about 41 px apart, middle to middle. The ghost shows the pen's fence
and, faintly, the pen and the lane. While the site is built, the fence line to come is staked out
on the ground (since 2026-11-23, the owner's): a stake every 4 px with pale twine between, open at
the gate. Zoomed out
further than 2, only the twine shows. The fence goes
up in its place when the building is finished. Walls may still be drawn through any of it: a wall across a pen
becomes part of its fence. Tents and camp fires keep off it too; a company's camp keeps its ring
clear of an animal farm's whole ground (the farm, its pen and the lane).

## Removing a building

A building removed leaves trodden earth where it stood. Since 2026-12-01, three quarters of each
good it was built of (of a site, of what was built in so far) and every good it held lie in a stack
at its middle, for the haulers to carry off. A site removed before anyone worked on it
(nothing built, no tree felled) leaves the ground as it was, with no footprint (since 2026-11-20).

## Farm pens

A farm that grows a crop keeps no animals and no pen (since 2026-11-20; before, a pen by the
barn with a few cattle and spare horses, put up wherever it fell - on a house too). A farm that
lives by its animals fences its pasture round the barn; each way out the fence stops 10 px short
(`FENCE_BERTH`; 3 px till 2026-11-24, which put it on the cell a house's door opens onto)
of the first building in its way, so it never closes round a house or a workshop, and leaves a
lane to walk between.

**Doors stay open** (2026-11-24). The cell a door opens onto is kept clear: no door is found on
a fence - a neighbour's pen, a pasture - or on a mountain's rock (the place is refused, "NO ROOM
FOR THE DOOR", or the villagers found elsewhere), and every twenty ticks whatever lies loose on
any door's cell - a neighbour's woodbox, a crate, a garden's posts, a pen's fence - is taken up.
Before, a house could be founded with its door on a stone quarry's horse pen, a fire brigade's
door could end under the woodbox of the town house joined beside it, and a farm's under one of
its own crates: built, never staffed or lived in right.

## Which site is built first

A bridge being built can be clicked like any site: its card, and the star to put it first
(since 2026-11-20; before, a bridge had no card at all).

A starred site first; then a forester's hut, the nearest first, before any other site however
near (since 2026-11-20, the owner's: wood first; before, it only counted as four times as near); any wall,
gate or moat counts as eight times as near, and one a giant
broke as 32 times (since 2026-11-26, the owner's: walls first; before, only a broken wall, at eight);
so does a site nobody has begun a day after it was marked (`SITE_WAIT_DAYS`, since 2026-11-26:
with newcomers coming whatever the stores hold, a far house waited all day while 34 cleared the
near sites); the rest by how near they are, one nobody is building four times as near. A builder on a
wall's site works on two hours past the evening
(`WALL_OVERTIME`, since 2026-11-26), while every other site's builders stop.

## The mason

Since 2026-12-03, the owner's. Its four masons (eight upgraded, since 2026-12-16) do, in this order:

1. raise a wall or gate a giant broke;
2. mend what is damaged, up to two masons to a building, and fetch what it is mended with;
3. with a horse cart free, take a site what it waits for from their yard;
4. build, a starred site first, else the nearest; then carry any other load a site waits for;
5. with none of that to do, what any free hand does.

A mason at a site leaves it when something is damaged, but not a breach. A damaged building takes
the good it is built of most, of the four the yard keeps, in proportion to the health missing;
one built of none of them takes work alone. By itself it mends in 12 days (4 till 2026-12-03).
Since 2026-12-16 (the owner's) **anyone mends**, mason or none: the free hands carry what it takes
from the stores, urgently, and mend it before any site but a forester's hut (after a broken wall);
a damaged workplace's own people stop work to do it. Its sign and health bar stand over it in the
view the while, and it gives off no smoke ([military.md](military.md), *A building's health*).

**The yard** keeps 50 wood, 100 stone, 50 bricks and 20 iron ingots, and hay for two horses. It is
filled while the stores hold twice as much of a good as it keeps, so it hoards nothing the town is
short of. Only sites and mending are supplied from it: no household or workshop takes from it.
**Two horse carts** stand there, one to each horse. **With tools** (worn as they build) masons build
and mend 30% faster, less with fewer tools than masons.

## Workers help build

While more building sites want hands (their material there or on its way) than there are
villagers without work, the workmates beyond the first of every workplace leave their work to
build and carry for the sites - all but those who make food (farms, foragers, hunters, fishers, mushroom and pig
farms, millers, bakers, hay cutters) and the logistics haulers
(since 2026-11-20; before, only villagers without work built, and a fast-growing town's sites
waited on a handful of them).

## Seasons

A year is 32 days: eight per season. A day is 6 minutes at speed ×1, so a year is a little over three hours.

| | Spring | Summer | Autumn | Winter |
|---|---|---|---|---|
| Daylight | 73% of the day, sunrise 03:12, sunset 20:48 - the same all year (since 2026-11-20; before, 90% in summer and 40% in winter; the same day an hour longer at each end, the owner: 04:12-19:48 before) | 73% | 73% | 73% |
| Work hours | The same all year: from 03:48 to 18:38 (an hour earlier and later since 2026-11-20) | | | |
| Fields | Sowing; tidying the field | Growing, first reaping; tidying | Reaping; clearing forest if short of land; tidying | Clearing forest if short of land, else tidying; standing crops die |
| Woods | Forage and game | Forage and game | Forage and game | Game only: foragers rest, hunters hunt |
| Births | Most | Some | Few | Rare |
| Newcomers | Normal | Normal | Normal | Normal (few before 2026-11-26) |
| Fuel per lived-in house | — | — | A log and a quarter's worth a day (5 every 4 days) | Two and a half a day (5 every 2 days) |
| Fishing | Yes | Yes | Yes | Through a hole in the ice, a quarter as fast |
| Farmers | Sow | Sow, reap | Reap | Clear forest for next year's fields |
| Snow | — | — | — | Slows anyone off the trodden paths |

Snow comes to the open land first and creeps in toward roads and buildings, which it reaches
last. In the thaw the roads clear first, and the drifts against the walls are the last to go.

Newcomers grow with the town (since 2026-11-19), and **stream in every day** (since 2026-11-26,
the owner: "don't make them all pop in at once"): each morning, whatever the stores hold, 5.6 and
1.4% of the town's people make up their minds to come - winter the same as the rest of the year
(the owner: "why is no immigrants joining during the winter?"). That is the day's newcomers, and no
more: nothing waits for another day. They come in one group, setting out in the morning, most by
one of the old roads - with the town under attack, or people without a roof, all the same. None come
to a town that has fallen. The player can
lock the population on the town screen: then only grown newcomers come, into free beds, under a
cap (see *The population lock*).

**More come after the first year** (since 2026-12-16, the owner: "after year one we want to
increase the population gain by 10% the first six months ... the next six months ... 20% ...
Then the year after that we do 30%"): the day's newcomers are 10% more in the first half of
year 2 (spring and summer), 20% more in its second half, and 30% more from year 3 on - each
against the first year's figure (`IMMIGRATION_BY_HALF_YEAR`, `IMMIGRATION_LATER`). Births are
as before.

## The end of a town

The game is over when **the town hall falls** (since 2026-11-29, the owner's: the dead tear it
down - no sooner than two game hours after the first blow on it, four while a soldier stands by
it; [military.md](military.md), *The dead*) - the page then says THE TOWN HALL FELL - or when no
one is left alive in the town: no villager (newcomers still on the road
do not count) and no soldier (since 2026-11-19). The raids grow without end
(see [military](military.md)), so every town falls in the end; how long it held is its score.
The game pauses under the **game over** page: how long the town held, and its record - the most
who lived in it at once, the newcomers, the born, the raids, the dead slain, the buildings burnt
and smashed, and the deaths by cause (cut down by the dead, soldiers fallen, starved, frozen, of
old age) - and the ten longest-held towns on this machine, this one in red if it is
among them, each with its map's layout and the map's number (and the first wave's days late when not DEFAULT, "Valley, +6 days", since 2026-11-28; the difficulty from 2026-11-23 to 2026-11-25;
its kind before). `NEW GAME`, `KEEP WATCHING` (the game runs on
among the ruins) or `QUIT TO THE TITLE`. The table is kept in `scores.txt` in the save folder.
(`dokumentation/menus/game_over.png`)

A town the **debug tools** were used in (`F8`: instant build, instant garrison, the dead
switched off or on, a wave spawned by hand, every building rebuilt at once, the towers' ammunition filled as the window opens - [running.md](running.md), *The debug tools*) is
marked for good, the mark kept in its save: its fall is shown on the game over page but not
written into the table. None of the tools is the game's own doing: with them off and unused
the rules are as they were. The **peaceful town** (a town two years old that no raid has come
to, loaded from a row of its own in the LOAD list) is where they are meant to be tried.

## Weather

Some days bring a shower: four in ten in spring, three in ten in summer, half the days of autumn,
none in winter (it snows instead). A shower lasts from an hour and a half to seven hours. Every
game has the same weather on the same day, as it has the same wind.

- **Rain** falls in streaks slanting with the wind, drops splash, and the day is greyer.
- **Wet ground** is darker, thatch too, and puddles stand in the ruts and the low spots of the
  roads, rippling while it rains. The ground dries over a third of a day once the rain stops.
- **Rain on the water** (since 2026-11-18): rivers, lakes and the sea ripple as the puddles do,
  more the harder it rains (close up only).
- **Heavy bands** (since 2026-11-19): the rain is not even. Patches of heavier and lighter rain,
  some 15 to 160 px across, blow over with the wind - 24 to 132 px a second, faster the stronger
  it blows - and change shape as they go. Under a band the puddles and the open water ripple
  thickly and more streaks and splashes fall; in a lull between bands only a few.
- **Thunderstorms** come with more than half of the summer showers, one in five in spring and
  one in ten in autumn:
  lightning flashes now and then, a jagged bolt and a flash that lights the land, day or night.
  Each flash is followed by distant thunder, heard wherever the camera is, 8 dB under the other
  sounds (since 2026-11-21, the owner's).
  About once a year it strikes the ground near the village (see *Fire*), with a loud crack and boom
  at full loudness instead.
- **Clouds** drift over on fair days, their shadows gliding across the land one way, each keeping its shape until it passes out of sight.
- **Dust** rises behind the carts on dry roads.
- **Washing** is taken in at night, in the rain and while snow lies.

Children keep to their porch in a downpour and splash through the puddles after it. Nothing
else in the village minds the weather: it is for the eye.

## What the village remembers

- **The dead** lie where they died, wrapped in a shroud - at the door, if they died at home -
  **a day**, as the enemy's bones do, and are gone; a necromancer may raise them meanwhile.
  Crows wheel over them. (Since 2026-12-02, the owner: the graveyard "does not rely carry a
  purpose any more".)
- **The bitten turn** (since 2026-12-07, the owner's; [danger-plan.md](danger-plan.md)): a
  villager the dead cut down **rises as a skeleton where they lie within the hour** (15 s at
  speed 1) - unless a soldier is within 100 px of the body then, when it is laid to rest for
  good. One breach in the walls can spread. Fallen soldiers do not rise, nor those killed by the
  map's own dead (a lair's, its wanderers, a free band): they would bring the dead into the safe
  circle.
- **Bones and blood.** Where one of the dead is cut down its bones lie **a day** and are gone
  by themselves - nobody carts them off (since 2026-11-29, a play tester's ask and the owner's
  ruling) - and the ground they fell on is stained
  black, a ragged blotch to every 16 px of it, fading over eight days: a field of the fallen
  stays dark through the next raids. Where a villager or a soldier falls, blood, red on the
  snow, and a giant's heap of bones: gone after four days. Crows wheel over them.
- **Burned buildings** leave their shell for two seasons: the ground charred black, a broken
  ring of black beams. A new building can go up over it.

## Fire

- **Lightning** strikes the ground in a little under half the thunderstorms, about once a year,
  somewhere within 800 px of the town hall. It hits the nearest building within 30 px of there,
  which catches fire if it can burn (the town hall, the armory, the towers, walls, gates and fire pits
  cannot); else the nearest tree,
  which starts a forest fire; else the bare ground, which is only scorched.
- **A forest fire** burns out from the tree to a radius of 12 to 28 px over one to three hours,
  the trees in it gone and any building it reaches alight, and then dies. The ground stays
  charred for two seasons; the forest grows back as anywhere else.
- **A burning building** burns down in 14 game hours (a day till 2026-11-29) unless it is put out. The grown villagers within
  200 px (out of doors or at home, not running from the dead) come and form a
  bucket line from the nearest water within 250 px - the edge of a river or lake - to
  the building: one every 6 px, twelve at most. Every one in place at the line counts; the fire
  is out once enough water has been thrown on it, more for a bigger building and the further
  the water. With a full line and the water beside it a house is saved in about two hours; with
  three hands it takes most of the day. A building with no water in reach burns down. A building saved stays charred
  where it burned, and works on.
- **A fire brigade's fire wagon** (since 2026-11-24, the owner's; a hand-pulled water cart
  and one volunteer from 2026-11-22) does away with the line. The brigade keeps the wagon - a
  horse cart with a water tank, its bed painted red - and one horse to draw it, led in from a
  horse farm and fed hay as a mine's cart horse is (till it has one, the wagon is pulled by
  hand). When a building burns, the nearest brigade whose wagon is home goes, however far
  (since 2026-11-30, the owner's: a coal mine 444 px from its brigade burnt down with nobody
  there; only within 400 px till then), and the 15 grown villagers nearest the brigade,
  wherever they are (with no cart in hand), drop what they are
  doing - at work, asleep at home, on an errand - and run to it, half as fast again as they
  walk. The first there drives the wagon to the fire - drawn up 8 px clear of the building, on
  the side toward the brigade that has open ground - and pumps; those after go on to the fire,
  stand round the wagon and throw water from it. The pump alone throws as much as a full line
  of twelve with the water beside it, and each of the crew a hand's worth more, so a full crew
  puts a fire out about twice as fast; the wagon's water never runs out, and needs no
  shore. A house is saved in about an hour. The fire out, the driver takes the wagon home at
  once, whatever the hour, its horse back in the brigade's stall, and everyone goes back to
  what they were doing. One wagon to a brigade: a second fire while it is out waits for it (a
  house burns for 14 hours), or gets a bucket line as before if it has water in reach; so does
  any fire in a town with no brigade. Nobody works at a brigade.
- **Nobody works in a burning building** (since 2026-11-22): its people leave it when it
  catches fire - a farm's leave its fields too - and nothing is made there till the fire is
  out. They are free to be called to the line or the cart.
- **The dead's fires** are put out the same way, but nobody comes while the dead are at the
  building.

## The look of a lived-in village

None of this changes what anyone does.

- **Trees come down whole** (since 2026-11-19): a felled tree takes its own crown and nothing
  else; the trees about it are drawn again over the gap, so a clearing's edge is whole crowns,
  never ragged pieces. In thick forest one tree leaves only a small gap; a forester plants the
  felled tree's own place first (`dokumentation/trees/`).
- **Felled trees lie until chopped up** (since 2026-11-19): a
  felled tree falls to the ground, into the open where it can (else away from the feller), and
  lies there as a trunk with its broken crown. The same villager chops it up where it lies, as
  long again as the felling took, and only then is there wood (by the size of its crown). A
  trunk still lying at evening, or when the wood is no longer wanted, stays until someone comes
  back for it: a forester chops up the trunks lying before felling another tree, and its place
  is planted only after. Trees felled by a camp or for a tent are gone at once, as before.
- **Work floors lie flat** (since 2026-11-18): a storage yard's ground, a workshop's work floor
  (the tannery's between its vats, the smithy's, the mill's sack bay, the brewery's, the cart
  yard) is trodden earth drawn as a path is, puddled in the rain, throwing no shadow; a yard's
  low rail throws only a short one. Before, they were a flat olive slab that cast a building's
  shadow and looked raised.
- **Marks on the ground** about the buildings: straw
  before stables, farms, the logistics center and the alehouse; chips and shavings at foresters',
  carpenters' and building sites; ash round the fire pits; soot at the smithy; coal dust at a coal
  mine, spoil at the others; flour at mills and bakeries; scraps at the market; guts at the docks;
  blood at the hunter's lodge.
- **Woodpiles:** a house's woodbox is as full as its store of fuel, so it fills in late summer and
  empties through the winter.
- **Animals:** hens pecking before a third of the houses by day; a dog at every fifth house, at the
  heels of its children at play or lying on the porch; a cat's eyes in the dark at every seventh;
  crows on the stubble in autumn and winter, lifting now and then to settle elsewhere, and wheeling
  over the dead and bones.
- **The stocks** stand before the town hall, someone in them on one day in three.
- **People:** the homeless go in rags; whoever had ale that evening weaves on the way home.

## People

The village starts with 30 adults and 6 children, wood for fifteen houses (300, 200 until 2026-11-21; 60
more when the player places the hall; on a generated map 600 in all, see *The land*) and 1,000 food in the
barn beside the hall.

- **Routine:** by day their job (since 2026-11-19 the homeless take any work, from where they
  are, but a logistics hauler's), else building or carrying goods - the carrying left to the logistics
  haulers while any wait for a load - else felling trees or
  foraging if wood or food is short, else sitting by a fire or standing about the market. In the evening
  they eat - at
  home if the pantry has food, else at the market near by or a store - and gather at their fire pit - a
  third of them at their house's inn, if it has
  one (since 2026-11-21: the nearest alehouse within a 20 s walk with seats left for
  them; before, all went to the first tavern built, however far). From there they
  may wander over to a neighbouring fire, alehouse or market: it is these walks between
  neighbourhoods, not to the centre, that wear the cross streets. Then home — to the porch,
  where they sit out the evening before going in, at 22:36. The night is from then to 03:48.
- **Their own hours:** nobody keeps exactly the common hours. Each villager's day is shifted,
  the same every day: about a third rise up to an hour before the rest, the others up to an hour
  and three quarters later. So a morning starts with a few early risers.
- **Going home together:** the evening ends by fire, not by person. Those who share a fire pit
  go home in three bands, each at its own hour, so the dark ways are walked in company and a
  neighbourhood's windows go dark a few houses at a time. (Those with no fire keep their own
  hour.)
- **Talk:** villagers who come within a few steps of one another by day - on their way somewhere,
  standing about a fire or the alehouse, or farming side by side - now and then stop and talk,
  turned to each other, for three to eight seconds, and then go on (and not again for a while).
  It costs them that time. Guards on their shift and children do not.
- **Bubbles:** at full zoom a small picture in a bubble shows over the heads of those talking:
  their trade (a pick, a sword, a sheaf, a hammer), what they
  are short of (water, food, a house), or nothing much (a heart). Now and then someone on their
  own shows what is on their mind the same way. At most twelve bubbles show at once, and none
  when the view is zoomed out.
- **A pause before the turn:** standing about, a villager waits a moment before setting off for
  a new spot.
- **Places to sit:** buildings have seats that people take, turned toward what the seat faces:
  - Fire pits have four benches round the fire, eight seats facing it. Those who find no seat
    stand beyond the benches, turned to the fire.
  - An alehouse has four tables before it and two down its free side, four seats each - 24
    (since 2026-12-02; 16 before) - and four lanterns, one at each front corner and two down
    that side, that burn all night.
  - Mills, bakeries, smithies, breweries, carpenters' and mines have a bench by the door.
  Two times in three someone standing about takes a seat if the place has any; the seats are
  offered in turn.
- **Breaks:** a worker at a workplace with a bench sits down on it now and then, for six seconds
  at a time - about a twentieth of the working day, and the work waits meanwhile. Nobody takes a
  break while the village has less than ten days' food per head, or less than two logs per hearth.
- **Watching:** someone standing about within 70 px of a site where people are building goes
  over, one time in three they move, and stands a little way off turned to the work. Children at
  play gather by a site in their patch every other time their gang moves on.
- **A building finished:** when villagers finish a building, everyone within 50 px of it who is
  building there, standing about or at play stops for five seconds and turns to it, hearts and
  exclamation marks over their heads. (A flag flew from its roof for two days till 2026-12-08:
  taken out, the owner's - a few pixels that looked out of place in the painted world.) The first to
  be given a bed in a house so new carries a bundle home. (A building put up whole - at the start
  of a scenario - gets neither.)
- **Children after dark:** from sunset children at play keep to their own porch, until they are
  called in.
- **Lamps:** a house is lit while someone is at home, and a workplace's door lamp burns only
  while someone is at work there (or on a break outside). The town hall, an alehouse, a baker's
  oven, a smith's forge and a burning fire pit are never dark.
- **No guards** (since 2026-12-09, the owner: "drop guards, they are not needed in the current
  game"): the town hall hires none, and those of an older save go back to ordinary work; a
  tower is manned by its crew, the villagers hiding in it and a company posted by it. Till then:
  the town hall took one worker as a guard for every 25 people (one to twelve);
  when the town shrinks, the last hired go back to ordinary work. Half are on duty by day and half by
  night, changing over daily: by day they
  walk between the stores, markets and fire pits; by night, each with a lamp, they walk between the alehouses
  and the fire pits. With towers built, the guards on duty man them instead. Off
  duty, the night shift sleeps by day. While the town is attacked (one of the dead within 300 px
  of a building or a soldier) every guard is on, out of bed at any hour, and mans the towers
  (since 2026-11-26, the owner). (The guard post was dropped on 2026-11-17: it did nothing
  a guard on the streets does not.)
- **Towers against flyers** (since 2026-11-26, the owner): with a crow within a tower's bowshot
  (175 px), the grown villagers nearest its door, within 120 px, fill its empty places - out of
  their houses too - and shoot with its bows and arrows; they come down once no flyer is within
  half as far again. From the first winter the villagers found arrow towers themselves where the
  houses stand thickest: one for every 12 houses, none within 150 px of another tower.
- **Market stalls** are minded by the children of farming families. If no farm has a child, a
  farmer must leave the field to do it, and goes back once there is a child for it. With no farm at
  all, someone without work minds one (since 2026-12-04; shut till then).
- **No trader, no gold** (since 2026-11-26, the owner: "drop the trader and drop the gold as it
  will do nothing"): upgrades are paid in materials brought and built in (*Upgrades*).
- **Children** are born to two adults with a house of their own, a free bed and a fed village.
  They play around the house from first light until they are called in, at games and now and then
  a chore (see *Buildings* above), do not work, grow up in 24 days - three seasons (since 2026-11-30, the owner's; a year till then) - then leave to make a home of
  their own. They go in dyed tunics: red, ochre, green or blue.
- **Old age** takes villagers after six to eight years (since 2026-11-30, the owner's; five to seven till then).
- **Hunger:** four days with nothing to eat kills. The days without a supper count wherever the
  villager is (since 2026-11-21, the owner's): one who cannot reach food, stuck on a mountainside,
  starves though the stores are full. Before, hunger was counted only at a store with the town's
  food all gone, so the stuck lived on for ever. A newcomer counts from the day they walk in (on the road they eat what they brought: since
  2026-11-24; before, from the day after they set out, and a group two nights out in the snow
  came in two days hungry).
- **Tent cities** (since 2026-11-18): the homeless sleep in tents of their own ("HOMELESS TENT"
  on its card; a company's are "TENT"), two to a tent,
  six tents round a fire, on the open ground nearest the town hall, every way round looked at (since
  2026-11-20; before, the first way round with room, which could be far out across a forest), beyond the town's last house that way (at least
  120 px from the town hall, nothing built, sown or fenced within 40 px, off any farm's land and
  off busy paths) - nearest **counting the way walked** (since
  2026-11-26, the owner; as the crow flies before: a clearing behind water was taken over one a
  short walk off): as the crow flies, plus whatever a way round adds beyond a quarter more. With no
  open ground within 700 px of the hall so counted, the city goes **into the forest** instead, the
  nearest forest so counted: the first of its sleepers to reach a tent's place fells the trees on
  its ground (and the fire's) quickly, a tree every 6 seconds, down whole, then pitches it; a city
  at the forest's edge gives out its open places first. (Since 2026-11-26 a villager who has taken
  up a bow is never put on the hall's watch, as the watch never takes up bows.) The ground stays cleared: a later city there
  - the same homeless or others - pitches on it with nothing to fell. At bedtime each walks to their
  place; the first there pitches the tent (and lays the fire, lit with what they find lying about -
  no wood from the stores). A tent is free and
  keeps out the cold like the hall. A tent nobody slept in last night is taken down at noon, and
  with a city's last tent its fire. Those in tents still count as homeless, so houses are still
  built for them; whoever gets a house gives up their place.
- **Cold:** on winter nights the homeless with no tent take shelter in an alehouse or the town
  hall, where it is warm; out in the open, winter nights kill a grown villager after four; in a
  house with no fuel the cold builds slowly — a winter without fuel takes the children and the old.
  With nothing warm to wear, each cold night counts one more (see Clothing).
- **Bonuses** (since 2026-12-03, the owner's, in place of happiness; `npc-bonuses-plan.md`): what a
  villager does and has makes them faster or slower, and their window lists each as a line, green
  or red. At the work itself - the batch, the felling, the sowing, the digging, not the walking and
  carrying - each times the others:

  | What | Work |
  |---|---|
  | A mug of ale at an alehouse in the past 3 days | +5% |
  | Three kinds of food or more in the house's pantry | +5% |
  | The house's roof: tiles (shingles +5% and tiles +10% for a few hours on 2026-12-03) | +5% |
  | A day or more without a meal | -10% |

  And walking, everyone, children too: +5% the day after an evening by a fire pit; in winter -20%
  with no coat, -10% in a plain coat, nothing lost in a warm one - and half that in the four days before
  winter and the four after it, but the first spring's; -5% after a day without a meal (the owner,
  2026-12-03). Soldiers lose nothing, in the cold or hungry.

  **Soldiers with ale** in the past 3 days hit 10% harder - a hit one point more with a chance of a
  tenth of its points - and their arrows fly 20 px/s faster. Haulers bring it to the towers and the
  other posts with a crew (10) and to the camps' kitchen tents (30), and each takes a mug every third
  day; those at home in a garrison go to its alehouse of an evening, a third at a time, sit a while
  and walk home - not with the dead near the town, and called out, they go from there. A ballista's,
  cannon's, mortar's or mage tower's shots go by the share of its crew with ale. A company's order
  menu shows how many of its soldiers have had ale, how much harder their training makes them hit,
  and how many are hungry, each in its tip's words.
  Each house is given the nearest alehouse within a 20 second walk of its door that has seats left
  for its drinkers (timed along the way there, roads quicker: about 560 px across grass, up to about
  950 px along a worn road; an alehouse seats 24), and a third of its grown-ups go there of an
  evening - another third each evening, so each goes every third. Ale is drunk nowhere else (with
  supper too till 2026-12-03). Households take home the kind of food their pantry holds least of,
  and eat what it holds most of, so the kinds last.
- **House tiers** (since 2026-11-19): every house - cottage or town house - starts at tier 1, under
  thatch. Its next roof has a flat price (since 2026-12-03, the owner's): 15 stone for shingles,
  then 15 bricks for tiles (10 of each until 2026-12-04), twice that at a town house. The
  villagers see to it on their own, once a day, for as many lived-in houses as the stores have for it over what the sites want: with
  100 stone and 30 bricks kept for the town (the player's minimum targets, if more). The haulers carry it
  there - all of it - and a free
  villager comes as roofer - one to a house, by day - and works on it a while (1,200 ticks). Then
  the house is a tier up, drawn again under its new roof. Its card shows
  the new roof coming (the stone or bricks so far, then the roofing); the town screen how many
  houses are under thatch, shingles and tiles. A tier once reached stays. A damaged house is mended before its
  next roof.
- **Clothing** (since 2026-11-19, `clothing-plan.md`): a coat keeps a villager warm for two years, a
  warm coat - the weaver's, with leather - for three (clothes and coats till 2026-12-03: the goods
  were renamed). Newcomers come in a coat as good as new; children born here have none. From autumn,
  anyone with no coat to last till spring goes for one of an evening, as for fuel, to the nearest
  store that has any, and puts it on there - a warm one if the store has one. Once there is a
  warm coat in store for everyone with none, those in a plain one go to change it for a warm one
  (since 2026-12-03, the owner's: the plain one is worn out, and gone). With no coat they gain a cold
  more each cold night (2 in a house with no fuel, 4 out in the open) - so freeze sooner; a warm coat
  keeps a cold off each (none in a house with no fuel, 2 out in the open). Nobody looks any different
  dressed. The town screen shows how many will have no coat, and no warm one, by spring.
- **Newcomers** come to stay in groups, not one by one:
  - Whatever the stores hold (since 2026-11-26), about 5.6 more people a day, plus 1.4% of the
    town's people, make up their minds to come (15.6 and 13% till 2026-11-26, the owner: "the game
    needs to slow down").
  - They come every day, as one group (since 2026-11-26, the owner: "make sure everyone streams
    in no matter what every day, in a group per day"): the day's newcomers set out together by
    one of the old roads and camp together if night falls on the way - homeless in the town or
    not, the dead about or not. Only the player's population lock holds them back, and a town
    that has fallen gets none. (Till then eight without a roof held them off, so did more dead
    than living, and a larger town sent a group more for every 50 people.)
  - About a third of a group are children, when that leaves more than two grown-ups.
  - A group of six or more brings a horse-drawn wagon with 60 food. The horse and the wagon
    (a horse cart) stay with the village. A group of ten or more also leads a second horse in.
    Both horses walk to where they are kept.
  - They do not wait for a bed: they build their own.
- **Nobody walks the roads by night.** Newcomers who
  are still more than 400 px from the town hall at bedtime make camp: a fire and a tent for every
  two, the wagon drawn up beside it. In the morning the camp is struck and they walk on. No group
  sets out after dark.
- **A clearing to camp in** (since 2026-11-18): in the hour before dark such a group looks along
  its road ahead, up to 150 px, and up to 40 px either side of it, for open ground with no tree on
  it 20 px round that it can walk straight to from the road; the first found is its camp, and
  each of the group stops there on coming within 50 px of it. At dark, with none found, they camp
  where they are (the spot with fewest trees within 40 px), and the grown-ups on foot fell trees
  there - each the nearest, a felling's work apiece - until nine tenths of the ground is clear; a
  rider stays with the horse. Nobody goes more than 50 px to their own group's camp: one further
  along the road at dark camps where they are.
- **Groups camp together** (since 2026-11-18): two groups on the road within 140 px of each other
  (twenty minutes' walk) camp as one. The group nearer the map's edge does not look for a
  clearing of its own; it walks on until the other has camped, then walks to its fire, if the way
  there is clear. Up to three groups can join one camp, which is struck when the last leaves. Of the wood, two logs feed the
  fire; the rest is left lying in a stack where they camped, greying, gone after 60 days. The
  clearing stays.

## Nothing within reach

Foresters, hunters, foragers and hay cutters work what lies round their building. When they
look and find nothing - the lodge's woods hunted out, the meadow all mown, no tree a forester
may fell - they are free hands for two hours, like anyone whose workplace has nothing to do: a
site to build on, a load to carry, else the fire or the market. Then they look again. Meanwhile
the building's card says **NO GAME IN REACH** (or GRASS, TREES, WILD FOOD). Since 2026-11-28
(the owner: "npc stuck on doors during the day"; a whole-town simulation found these standing
at their own door for two to eight hours a day, looking again every minute, the card reading as
if they were at work). A hay cutter or a lodge that says so day after day stands in the wrong
place.

A workshop whose finished batch waits for something that is nowhere to be had - the iron for
a sword's blade or a shield's rim, the coal, mail's leather - has no work either, and says **SHORT OF IRON** (or of what else it
lacks: **SHORT OF LEATHER** for mail, since 2026-12-02).
A weaponsmith does not begin a batch of shields with no iron in the town, nor mail with too
little leather (since 2026-12-02); the iron since 2026-11-28 (
swords, mail and arrows were looked at, shields were not - the batch was begun, could not be
finished, and its smiths went in and out of the door, thinking again every tick, for as long as
there was no iron).

## Knowing how things stand

The top bar is three plaques with the world between them, each figure a picture and a number.
**Since 2026-11-29** (the owner's) its first figures - the people, the available workers and the
soldiers - open on a click, not on hover: the people and the
soldiers each a card under the figure, in pictures with their words in tips, and the
available workers the work order. **Since 2026-12-10** (the owner's) the people's card shows on
hover instead: while its figure is pointed at, and while the mouse goes on down onto the card
(its tips and its last line still in reach); a click on the figure does nothing. The people's card (flush with the bar's left edge when it ends
above the left-hand buttons, as on a tall screen; beside them otherwise - since 2026-12-02, the
owner's: "looks strange on high resolutions"): the grown-ups, the children and the soldiers;
yesterday's change, the free beds; those on their way; who works (since 2026-12-03); what
the town has lost, by cause, a picture each with when the latest was; and a last line that takes
the view to where the latest was lost, again to the one before. The soldiers': those with swords and those with
bows. Who works, in the people's card (since 2026-12-03): those working; those employed with no work,
whose workplace has nothing for them to do just now, whatever the hour (`Game::workless`: many of
them, and there is too much of some workplace, or it lacks what it works on); and the free hands,
with no workplace of their own - a hauler's temporary hands among them, nobody still on the road -
and how many of those are building, hauling and idle. The top bar's two figures are the grown-ups
and the free hands. The figure clicked again, a click anywhere else, or `Esc` closes the card. Under a
figure that opens something - a card, the work order, where a good is made - a small gold arrow
hangs below the plaque while the mouse is on it (**since 2026-11-29, later**, the owner's: only
on hover; before, under every such figure always), and stays, bright, while what it opens is
open. Where someone dies a small skull
floats up from the spot and fades out, in 3 s at speed 1 (the owner, 2026-11-29; till then a
skull on a red-rimmed plate marked the spot for a day, saying what it was when pointed at, and
was taken away by a click) - none for one who died of old age (the owner, the same day). A notice
says each loss as it happens, old age too.
The first plaque holds the people: everyone, the soldiers among them (since 2026-11-26, the owner's: one
who joins the army is "a 0 sum change", not a fall in the people), those without work, and - only
when there are any - the homeless, soldiers and the
dead in sight (all on the map till 2026-12-04, [fog-plan.md](fog-plan.md); clicked, since 2026-11-25, the skull takes the view to each group of the dead in
turn, the biggest first: those within 120 px of one another, chained, are a group), and after it,
while any is in sight, the **necromancers**: a hooded figure with a green staff and their count
in red (since 2026-11-25, the owner's: "some icon to indicate a summoner exists, and the
amount"); pointing at it says how near the nearest is to the town hall, and a click takes the
view to each in turn. **Every figure is green if it rose yesterday and red if it fell**
(people, food, wood, stone, coal, iron), amber still meaning a store nearly full. The second holds the
stores, sorted (since 2026-11-18, the owner: "basic resources show like wood/coal/iron but rest
we should hide behind its own menu like food"): all the food as one figure; the other goods (a
barrel) and the arms (a shield; that order since 2026-12-02, the owner's - the arms first before),
each a group shown by its icon and the total of its goods (since
2026-11-22, the owner: "add a total sum to the side of them so they look like the other fields"),
green or red by yesterday's change like the others, amber when one of its goods is nearly full; then
wood, stone, coal and iron, always, even at 0, and last the arrows. Pointing at a
figure or a group shows a table (a line a good with the top bar's small icons since 2026-11-29, the owner: "tighter"; 16 px icons in rows twice as tall before): each good, how much is AVAILABLE (the count: in the stores, where it was made, on its way - "The count"), how that changed YESTERDAY
- green up, red down - and its PRODUCTION and CONSUMPTION: what came into the stores and what was
used a day, on average over the last four days (`FLOW_DAYS`), each with a small arrow when the
latest two days were above or below the two before (since 2026-11-21, the owner's; green when
more is made or less used, red the other way). A group lists all its goods, even those at 0: the food the whole larder;
the arms swords, bows, shields, leather and iron armour, arrows, wooden arrows and bolts, wooden
spears and shields, then the cannons and what is shot with powder and magic;
the other goods hemp, honey, hay, hides, iron ore, sulphur and crystals, then leather, wool, yarn,
coats, clay, bricks, ale, tools, barrels, carts and horse carts. A table too tall for the screen is
laid out in two columns. The third, at the
right, holds the date (the season in three letters), a pause button and four arrows for the speeds, as
many filled as the
speed (three filled is x4). **The wave timer** (2026-11-23, the owner: "a timer for when the next
wave will spawn in the top right, in how many days") is a small plaque of its own under the
third, its right end with it: a skull and `15D`, the days left rounded up (since 2026-11-28, the
owner: icons tell it faster than words; `WAVE IN 15 DAYS` before, and the words are in its tip).
On the raid's last day it counts hours in amber (`14H`), and `NOW` once the dead rise. It
counts to their rising at dawn, 06:00 of the raid's day (`RAID_RISES`; since 2026-11-30, the
owner's: before, it counted to the day's midnight and said `NOW` six hours before them), and so
does the war panel's raid line (`6H - E`, its tip DAY 40 AT DAWN ... IN 6 HOURS). Pointing at it gives the day the raid comes and the side it comes from, as the war panel
does, and what it brings (since 2026-11-27, the owner's): `ABOUT 34 OF THE DEAD:`, then a line
for each kind there is any of - skeletons, armoured, giants, hounds, crows, bloated,
necromancers - worked out as the raid itself is (`Game::raid_mix`) for the town as it is now:
the skeletons grow with the people, so it is about. It shows from the town hall's marking, as long as raids are on, and goes on counting to
the next raid while the dead are on the map. Cards and panels at the right open under it
(`RIGHT_TOP`). Placing a building shows
no note: the ghost is green or red, and a refused site says why when clicked. The ghost keeps
one shape wherever it is moved, and the building is built as it shows (since 2026-11-21: a
brewery's, smithy's or fishery's ghost changed between its layouts as it was moved about); the
buildings the villagers found themselves still take whichever layout fits the ground. An alehouse's ghost
shows its drinking yard, before it and down its free side, as a dotted area. A horse farm's and a sheep or
pig farm's show their pen's fence, open at its gate, with the ground inside faintly tinted - green, or red
where the farm cannot go. Clicking a villager with a hand cart or a horse cart shows, at the top left,
what it carries, where it set out from and where it is going (and where after, if it is carrying a load
on), the building it came from marked red and the one it goes to green with a dotted line to it; `Esc` or
a click elsewhere lets it go.

**Badges** (2026-11-19): a round badge with a ring that fills clockwise from the top. Over a building site
the mouse is on, a hammer: the ring shows how far it is built.

**Who lives and works where** (2026-11-19): clicking a house or a workplace draws a white line,
one screen pixel thin, from its door to each grown-up who lives or works there, wherever they are.
Clicking any villager in sight draws the same lines from them to their home's door and their
workplace's door (none for what they lack). A click on a tower or a ballista is the building's - its card and
panel - never a villager's or a soldier's up on it (since 2026-11-30, the owner's: "When i click on towers i
neer want to click on the npcs in that tower"), as one on the town hall is never a settler's. The lines follow the people as they move; a second
click on the same building, a click on open ground, or `Esc` clears them. (They replace the
green house-to-work lines of 2026-11-18.)

**Why a villager does what they do** (2026-11-20, the owner's): clicking any villager also opens
a note at the top left, laid out like a building's card, kept up to date as they go, till `Esc`
or a click elsewhere. Its title is what they are: their trade (`Kind::worker`: FARMER, FORESTER,
QUARRIER, HAULER, SMITH...), GUARD, FREE HAND with no job or
CHILD (since 2026-11-22, the owner: "make it a title like Farmer"; before, "WORKS AT THE
FARM"), with a rule under it. Then what they are doing; why - the choice behind it, with the places and figures (a load
for the barn because it has run out of wood, a site needing hands, felling because wood is 120 of
225 wanted, supper out because the pantry is empty, sheltering for a winter night with no house);
their cart, and why they have it (a hauler takes one from the logistics center, a horse cart
when a fed horse is there; anyone fetching from a store takes one there and takes it back once
the load is in; a mine's or forester's own cart); a line for each thing that makes them faster (green) or slower (red), with
how much (since 2026-12-03, see *Bonuses*); and under CARRIES all they have with them, listed as a
store's goods are - icon, how many, name: the hand cart or horse cart, the load, a bow and its
iron and wooden arrows, the coat (since 2026-12-03, the owner's; a line of words before). (Their home and work, and the
next stop on their way, were taken off on 2026-11-22, the owner's.) A free hand standing about says why there is
nothing to do: no site, no load, every site manned, haulers waiting for loads, and the wood,
food and stone the town wants already in store.

A hand cart or a horse cart its hauler still has at nightfall stands parked in the road before the house till morning. The build menu is a row of
categories along the bottom; clicking one opens a list rising from it, a row to each building:
its picture, its name and its key. The food is two of them (since 2026-12-02, the owner's):
HARVEST, what is gathered with nothing brought in - farm, forager, hunter's lodge, fishery and,
since 2026-12-06, the hay cutter (in RESOURCES from 2026-12-01, when HARVEST was full) - and
KITCHENS, what turns something brought into more food - mushroom farm, pig farm, mill, bakery,
brewery. The row stands left of the minimap; where it does not fit there (a screen
narrower than 1920 x 1080, or the minimap made larger) it takes the whole width and the minimap
stands above its right end, and narrower still the tabs show their pictures and keys only, each
name in a tip. The minimap's top left corner dragged makes it smaller or larger (kept in
`settings.txt`). The name is the building's one name, the same as on its card
and in every message (since 2026-11-21, the owner: one change renames it everywhere; so "Forester",
not "Woodcut", and "Stone quarry", "Horse farm", "Garrison" and so on), and the key is the one
it is bound to in the settings. The list keeps clear of the minimap. Pointing at a building shows what it costs, who it houses or
employs and what it makes, beside the list. After each building's name, how many of it stand, built or going up ("Smithy (2)").

Clicking a good or a group in the top bar (wood, coal, the food, the arms, ...) opens a list of where it is made under the figure, in the place of its goods table (**since 2026-11-29**, the owner's: a modal - the table is not shown while it is open; clicked again, it shuts and pointing at the figure shows the table again; till then the list stood at the left, beside the other panels, with the table over it): every building that made some this year, most first, each row its picture and name as in the build menu, then how much and how far and which way from the middle of the village (the kitchen gardens together as one row, by the house's picture); a row clicked shows that building; `Esc` or its X closes it. Opening a top bar card closes it - one thing open under the bar at a time.

**How full the stores are** (since 2026-11-30, the owner's): the food's, the arms' and the other goods' tables, and their lists of where they are made, start with the store that keeps them - its picture from the build menu - and how full all of that kind are together: BARNS 67% FULL - 739 OF 1100. The food: the barns (each barrel in one adding its room for food, as it does). The arms: the armories, or the storage yards while no armory stands. The other goods: the storage yards. Amber from nine tenths full, as the figures on the bar; NO BARN YET while there is none. (The arms' and the other goods' lists said WHERE THE FOOD IS MADE till then; now ARMS and GOODS.)

A workshop that makes several things (the carpenter's: barrels, carts, horse carts; the weaponsmith's; the arrowsmith's) shows each of them on its pinned card; clicking one switches it off there - it is crossed out and not made there - or on again.

**A carpenter's order** (since 2026-11-21, the owner's). A carpenter's pinned card has, instead of
barrels, carts and horse carts in its PRODUCTION list, an ORDER section: a row for each, with
its icon and name (clicked: switched off or on, as above), how many the stores hold, and `-`
[figure] `+` for how many more to make. The `-` and `+` step by one, ten with Shift, a hundred with
Ctrl, all the way (0 or 999) with both; clicking the figure lets it be typed (Enter sets it, Esc
leaves it, Tab sets it and types the order below, Shift and Tab the one above, round: since
2026-12-06). While anything is ordered the carpenter's makes it whether the town wants it or not -
one of each ordered good in turn, carrying off what is on its benches before it starts the next
- each made counting its order down (a barrel batch is two). With everything ordered made, it
goes back to making what the town wants, as before. An ordered good the stores have no room for
waits, and the town's wants are made meanwhile. The order is each carpenter's own.
**Its card keeps its layout when an order is given** (since 2026-11-29, the owner's: a woodwright
built and an order made, everything shifted down). A workshop that makes to order (the
carpenter's, the weaponsmith's, the arrowsmith's, the woodwright's, the leatherworker's) shows its work band and its
chart from the start, before anything is ordered: with nothing to make, the band is the recipe it
made last, or its first good's, with an empty ring, and the chart its first good's. An order then
changes only the figures in them; the ORDER rows under them stay where they were. So does a
leatherworker with no armour wanted (since 2026-11-30). And the band is as tall as the most goods
any batch of the workshop's takes, whichever it is on (since 2026-11-30): a weaver's warm coat (yarn and
leather) and its coat (yarn), an arrowsmith's arrows (wood and iron) and its bows (wood), are
one height.

**A weaponsmith's and an arrowsmith's order** (since 2026-11-21, the owner's) work the same way,
a row per item: shields, swords and mail; bows, arrows, wooden arrows and bolts. Ordered,
a smith's makes them whatever the garrisons want, one of each in turn, then goes back to arming
the garrisons. An ordered good with no iron (or coal) for it in the stores or at the smith's
waits. A workshop with an order it can make is given all its places, as one put first
(PRIORITY), till the order is made.

**A leatherworker's order** (since 2026-12-16, the owner: "a plus for the Leathersmith, so he can
produce armor on order, like the rest of the weapon producers"): one ORDER row, leather armour,
with its - and +. Ordered, it is made whether a garrison wants armour or not (and before the
stores hold the 10 weapons armour otherwise waits for), from the leather brought to it, each made
counting the order down; then the leatherworker's goes back to the garrisons' wants. Clicking the
armour's name switches it off there: it is then made only to order.

**A black powder maker's, a cannon maker's and a bomb forge's order** (since 2026-12-01, the
owner: "add orders like carpetener has for its production"): the same ORDER rows - black powder;
cannons; fire shells and, with magic, thunder shells. Ordered, they are made whatever the town
keeps (POWDER_KEEP barrels, CANNON_KEEP cannons, SHELL_KEEP fire shells and the towers' stores),
one of each in turn at the bomb forge, then the workshop goes back to making what the town wants.
An ordered thunder shell still waits for its rune stone. Clicking a good's name switches it off
there, as at the carpenter's: it is then made only to order.

`Tab` opens the town screen, and so does a click on the house at the top of the left-hand
buttons, which closes it clicked again (since 2026-11-29, the owner's; a click on the town hall
till then). Pointed at, it opens nothing - none of the four left-hand buttons does (since
2026-11-30, the owner: "only opens if clicked not hover"; from 2026-11-29 the house showed the
screen while pointed at). Its icons and figures stand in three columns, in line from section to
section whatever the figures (since 2026-12-03, the owner's). The scroll under it, which opened the town screen alone, is gone (2026-11-29, the owner's: the house does it now); the left-hand buttons are the house, statistics, the war panel and help. Its line WORK ORDER opens the **work
order**, a panel of its own since 2026-11-23 (the owner's, asked 2026-11-21; before, a list on
the town screen that ran off the bottom of it): the
trades from the one filled first to the one filled last, each with its hands at work out of the
places there are, in two columns. The hauler comes first (since 2026-11-20), then food, then the coal and iron mines (before the
foresters since 2026-11-21), then warmth, then the rest; the garrisons'
smiths and the horse farm come right after the iron chain (they want hands only while there are
soldiers to arm or horses to raise). Each trade has an up and a down arrow at the right of its
line: a click moves it one place (the top trade has no up arrow, the last no down arrow);
people then move to it from the trades below. The panel also opens by a click on the available
workers in the top bar; its X, Esc, or the same click closes it; it is dragged by its frame. It
opens beside the town screen where both fit clear of the minimap - in more, shorter columns
above the minimap if that takes it - else as far right as clears the minimap, over the town
screen's right side (since 2026-11-28; it ran under the minimap before). The town screen also shows who
has no work and whether they are building, carrying or idle; yesterday's change in food and wood;
and the outlook for the year - people gained less lost, how many days the food will last against
the days to harvest, and the fuel against what winter needs. Since 2026-11-23 it is a card in
pictures (a table of names and figures before), each picture's words in a tip on hover: the
people and children as icons with their figures; under WORK those with no work, at
the market and on guard, and one bar split into building (gold), carrying and idle (red); under
HOUSES a roof for each tier and those with no coat, and no warm one, by spring; under YESTERDAY food and wood; under THIS YEAR people,
the days food lasts, the days to harvest, and fuel against what winter needs (green or red).

**The population lock** (since 2026-11-24, the owner's) is the line under the people: a padlock
button, OPEN or LOCKED, and the cap with a - and a + either side that move it by 100 (no lower
than 0, no higher than 99,900); the cap clicked takes a typed figure (Enter sets it, Escape
leaves it). Locked the first time, the cap is the villagers rounded up to the next 100. While
locked, newcomers come grown only - no children in their groups - and only so many as there is
room for under the cap and free grown-ups' beds in the houses not already spoken for by the
homeless and those on the road in (`Game::room_to_come`): a group comes no bigger than that, of
one if that is all, and none when there is no room. Births go on, so the town can grow past the cap of itself. The cap
shows red once the villagers have reached it. The padlock clicked again opens the town to
newcomers as before; the cap is kept for the next lock.

It, the war panel and the town plan can be dragged anywhere by any part that is not clicked; where they were
put is kept until the game is closed.

Every panel has an X at its top right that closes it (the owner, 2026-11-22): building cards, the
town plan, a garrison's panel, a company's order menu, the war panel, the town
screen, statistics, help, the list of where a good is made and a watched villager's note. The
town plan's X lets the hall go too, so a click on the hall opens it again (the hall's card closed
it with it till 2026-11-29). A new game opens with the town hall standing (in hand to mark out till 2026-12-04) and no window (the owner, 2026-12-04; a start message with the story, the map and
the first wave till then).

**Where windows open** (the owner, 2026-11-28: "what is logical"). Two places, by what opened
the window:
- **From the left-hand buttons, at the left.** The town screen, its work order, statistics and the
  war panel stand in a row from beside the buttons, under
  the top bar, each right of those open before it (`Session::left_x`). The war panel opened at
  the top right before, on the cards' place, and closed the card there; statistics opened on
  the town screen.
- **From a click in the world, at the right.** A building's card under the wave timer; a second
  card held, left of it; then the clicked thing's own panel - a garrison's, a town planner's, a
  paving yard's, the town plan - left of the cards (`Session::dock_edge`, `army_panels`). A
  picked company's order menu stands at the bottom right, just above the minimap, flush with its
  frame (since 2026-11-30, the owner: "down right above the map area"); a card over it ends
  above it and scrolls. Where there is no room for it there under the wave timer (320 x 180 UI
  pixels: 1280 x 720), or a panel already open stands over that spot - a garrison's, a planner's,
  a paving yard's, the town plan - it stands left of them as before: that panel is not moved
  aside for it (its HIRE just clicked, the next click would miss). **A building opens one
  window** (since 2026-11-30, the owner's: "no building should ever launch 2 windows"): a
  garrison, a tower of any kind, a ballista, a thunder mortar, a town planner or a paving yard shows its own
  panel and its card as two tabs of it - ARMY, CREW, PLAN or ROADS, then STORE, WORK or SITE -
  its panel's first each time it is clicked; one X closes it.
- **Nothing opens over the left-hand buttons, the minimap or the build menu's tabs.** A card
  over the minimap ends at its top and scrolls (wheel or its bar); left of it, at the tabs. A
  panel too tall to stand over the minimap stands left of it. On a screen too narrow for all
  that is open (480 UI pixels: 1920 x 1080), windows from the two sides meet and overlap in the
  middle.
- A window dragged stays where it is put, and takes no place in its row.

A click on a garrison opens one window on its ARMY tab (its STORE tab is its card, the
goods it keeps; the two stood side by side as two windows till 2026-11-30): there companies are hired (`-` `+` for the size, five at a click - one at the town hall, Ctrl five, Shift ten, since 2026-12-07 - then `HIRE`) and its rally
point set. A click on a company's soldiers, or on its red flag at its post, picks the company
out - a light point over each soldier, the flag gold - and opens its order menu above the
minimap (see [military](military.md)). The menu is kept small, no lines of words (since
2026-11-30, the owner: "i dont want descriptive text"; its whereabouts, `GUARD - AT ITS POST`,
and how far it is trained went then): its name, its figures as pictures, and each good its
soldiers carry between them as an icon and a figure - weapons and shields, leather armour and
mail, the iron-headed and wooden arrows in their quivers (since 2026-11-22,
the owner's) - then its orders, each button as wide as its word.

While a mine is being placed, each spot in view it can go on is outlined: green if free, amber with a
mine going up on it, red worked by a mine.

## Pantries

Every home keeps a pantry of two days' food for each of its beds (10 in a cottage, 50 in a town
house). Its grown-ups eat supper at home while the pantry has food, rather than walking to the
market. After supper, while the pantry has room for at least half its fill and the stores hold
more than two days' food for every villager and soldier, one of them carries a load home from
a store - the kind the pantry holds least of. So in a lean time nobody hoards. Soldiers eat before households:
with no meal left in any store, a soldier's comes from a market, else from the nearest pantry
(2026-11-21).

Those who work where food is made take some home of an evening, on the same terms (room in the
pantry, food to spare in the stores): a forager or a fisher carries the day's catch home rather
than to a store; and one leaving a workplace that keeps food it made - a bakery's bread, a mill's
flour, a lodge's meat, a farm's crop or meat - takes a load of it from there. It is
carried home like any load and goes into the pantry. Children out at play still go to the
market for supper, as ever, but eat from the pantry when they are home. A house's card, when it is
clicked, shows its food.

## Fuel and warmth

From autumn on houses must be heated: a log and a quarter's worth a day in autumn, two and a
half in winter - cottages and town houses alike (25% more since 2026-11-25, the owner's; a log
and two before). Whole logs are burnt: in autumn 1, 1, 1, 2 over four days, in winter 2, 3. The
town hall is warm and lit of itself (since 2026-12-04, the owner's; it burned the stores' fuel before,
nobody carrying it). A house under shingles burns 15% less
than one under thatch, under tiles 30% less (since 2026-12-03, the owner's). A house
burns only the fuel its own people have carried home: it keeps up to 30 logs' worth (24 before),
enough for autumn and winter, and from summer on, while there is room for a load, its grown-ups - and its
children past half their childhood - bring a load home from a store of an evening, wood while
the store has any, else coal (a lump of coal heats like two logs, three till 2026-12-03; since 2026-11-19 the coal is
left for the furnaces and forges first). A load for the house still carried come morning - the walk
home cut short - goes home first (since 2026-12-10: sent to a store with it, which takes no home
load, one turned round at a storage yard's middle all day). Its card, when it is clicked, shows its fuel. A heated
house keeps its roof clear of snow and its chimney smoking; an empty or unheated one is dusted
white - lightly, so the roof's colour and the shading of its faces still show. A fire pit without wood goes dark.

A house's windows light up only while someone is in, so the town lights up house by house as
its people come home. At night the door of a house with someone in shows a lamp, and light spills from it
a little way down the path; an alehouse is never dark, a
baker's oven burns through the night, and the watch carry their lamps, the light brightest on
them and trailing off behind.

Foresters, hunters and foragers rest when the village has plenty. Game and forage live in the
forest, are used up and come back; where the forest is cut down they are gone. Game is small game
- hares, birds, foxes - counted per 128 px square of forest (at most 4 where it is all trees,
back by 1.35 a day), never single animals walking about. A forager gathers mushrooms,
berries and roots (2 food; 3 till 2026-11-28, the owner: a hut gave twice a hunter's lodge or a dock a hand) at every spot, and heads for where there is most to gather, which grows
back fastest - twice as fast in autumn, the mushroom season; in winter there is nothing to gather.
A hunter from a lodge takes an animal at every spot that has one - 1 or 2 meat by turns (3 till 2026-11-27, the owner: "half the production of the hunter's lodge"), and about every other
kill a hide - and heads for where there is most game, within 250 px of the lodge (`WOODS_REACH`; a
forager within as much of its hut). They hunt only under the trees: a lodge among fields or houses
finds little. A lodge keeps a list of its last 40 spots, each put on it as a hunter picks it, and its
hunters never pick a spot within 32 px of one on the list - so they do not hunt the same spot
twice, nor both make for one, but spread through the forest; with nothing fresh near by, a
hunter walks back to the lodge and out to the nearest forest that still has game. With a
pack of 12 meat, or at the end of the day, a hunter carries the kills home to the lodge. Idle
hands that go foraging when food is short only gather; hunting is the hunters' trade. What they
gather is for the stores, not their workplace's making (since 2026-12-05: an idle smith's card listed
the food its hands had gathered). What
villagers carry shows: logs, a basket, meat, fish, stone.
