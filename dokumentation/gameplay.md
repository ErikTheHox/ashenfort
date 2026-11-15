# Gameplay rules

Every number here lives in `src/config.rs`.

You are a god, not a ruler. You mark where buildings should stand; the villagers build them, and
found what they lack themselves. They choose their own crops, jobs and errands.

## The land

Forest is the land's default state: dense, closed forest covers more than half of the 8192×8192
pixel map, right up to the small glade where the game starts - small enough that the first
houses are built of the trees standing where the town will be. Each kind of ground behaves
differently.

| Ground | Farming | Walking | Notes |
|---|---|---|---|
| Lush grass | Best soil (100%) | Normal | |
| Dry grass | Poor soil (50%) | Normal | Large dry regions |
| Bare earth | Middling soil (75%) | Normal | |
| Rock | Nothing grows | Slower | Stone mines quarry it |
| Coal seam | Nothing grows | Slower | Black veins in rocky ground |
| Iron vein | Nothing grows | Slower | Rust-red veins in rocky ground |
| Sand | Nothing grows | Slow | Lake shores |
| Gravel | Nothing grows | A little slower | What a quarry leaves behind |
| Marsh | Nothing grows | Very slow | Too wet to build on |
| Water | — | Impassable | Lakes, and the river |
| Ford | Nothing grows | Slow | The river's shallows: the only way across |

There is always an outcrop with coal and one with iron a short walk from the start.

A river winds through the land. It never runs through the starting glade but is never far from
it. It is too deep to wade except at its fords, so paths gather there. Fishing docks stand on
its banks, or on a lake's.

Four old roads reach the edges of the map, one on each side. Travellers come in by one and leave
by another, and most newcomers arrive by them too, so the same ways are walked again and again
and wear into real roads early.

Forest is slower to walk through and hides whoever is under the trees. Ground that has been
walked before is faster, and the more it has been walked the faster: up to 70% on a road worn
as far as it goes. Routes are drawn to it, so paths that are used get used more.

Trees grow back on land that is left alone, and woodcutters plant a sapling wherever they fell a
tree. A sapling takes two years to become a full-grown tree; young trees are not cut.

One light, in the north-west, lights the whole world: every roof face is shaded by the way it
faces, and buildings and trees throw short shadows to the south-east.

## Buildings

You mark a site at any position and any angle: the mouse wheel turns the building in hand
(Ctrl + wheel zooms), `Q`/`E` turn it smoothly, and pressing and dragging aims the door.
Nothing is turned for you. Villagers build it in stages, using up wood as they go; with no wood
the work stops. Trees felled to clear a site count toward its timber. Building takes time: a
house is most of a day's work for three people.

Each kind has its own outline so it can be recognised at a glance.

| Building | Key | Shape | Workers | Wood | What it does |
|---|---|---|---|---|---|
| Town hall | `T` | Cross | Night watch | 0 | The centre and the first store. Only one. |
| House | `H` | Square, with a porch, a firewood box and a kitchen garden | — | 8 | One household: two adults, up to three children. Its garden gives a unit of food every second day in summer and autumn |
| Farm | `F` | Barn and round silo | 4 | 10 | Sows and reaps the ground around it |
| Fire pit | `P` | Ring of stones | — | 2 | A neighbourhood's meeting place; burns a log a day, two in autumn and winter |
| Warehouse | `G` | Long beamed shed | — | 12 | Adds storage; people eat at the nearest store |
| Tavern | `K` | L-shaped, thatched, red sign | — | 14 | Where a third of the grown villagers spend the evening, and travellers rest |
| Market | `R` | Three striped stalls | 2 | 8 | Travellers buy provisions here: coin for the village |
| Mill | `N` | Round tower, sails across the back | 2 | 12 | Grinds grain to flour |
| Bakery | `B` | House with a glowing oven behind | 2 | 10 | Bakes two of flour into three loaves |
| Fishing dock | `O` | Hut with a pier | 2 | 8 | Food from the water, except in winter. The pier must reach open water |
| Smithy | `Y` | Workshop with a glowing forge at its side | 2 | 10 | Forges two tools from a unit of iron |
| Woodcutter | `L` | Cabin and round tower | 2 | 0 | Fells trees, as far away as it takes, and replants |
| Forager | `U` | Round hut and tent | 2 | 4 | Roams the woods for game, mushrooms and berries |
| Stone mine | `M` | Shaft house and yard | 3 | 8 | Quarries rock within reach |
| Coal mine | `C` | Shaft house and yard | 3 | 8 | Quarries a coal seam within reach |
| Iron mine | `I` | Shaft house and yard | 3 | 8 | Quarries an iron vein within reach |

One mine is enough for a deposit: a second of the same kind cannot be placed within reach of
the first, and the tool is put away once a mine is marked.

### What the villagers do on their own

One site at a time, never more than eight open, yours first, and nothing is started that the
woodpile cannot pay for. In order of urgency:

| Need | Response |
|---|---|
| Wood running short | A woodcutter at the forest's edge (costs nothing, always allowed) |
| Food will not last to the harvest | A forager's hut where there is game |
| More people than farms, docks and foragers can feed | A farm where the soil is good, else a dock on a bank within reach, else a forager's hut |
| More homeless adults than free beds | A house beside the busiest paths, door toward the path |
| Too little room for the harvest, or people working more than 240 px from any store | A warehouse by the workplaces, beside a path |
| 200 people (and every 200 more) | A tavern where the village is busiest |
| 60 people (and every 300 more) | A market where the village is busiest |
| Grain in store | A mill out by the farms, then a bakery in the village; a pair for every 100 people |
| 40 people / 60 people | A coal mine / an iron mine, if there is a seam within 500 px |
| Iron in store | A smithy; one for every 150 people |
| A home with no fire within 110 px | A fire pit nearby: about one for every eight houses |

Farms, woodcutters and foragers are founded outside the town - beyond how far its houses reach -
so the ground between is left for the town to grow into.

Nobody with free hands sits idle while supplies are low: with less than about ten days of wood
they fell the nearest trees, and with less than ten days of food per head they go foraging.

A woodcutter is a forester too. Besides the sapling left at every stump, one is set on bare
ground near by after each tree felled - which takes about as long again - so the forest spreads
onto land that had none.

They do not open stone mines; stone has no use yet.

## Stores

Goods are kept in the town hall and in warehouses, which set how much of each can be held. What
is brought in beyond that is lost. People carry what they gather to the nearest store.

Goods: food, wood, stone, coal, iron, hemp, hops, honey, meat, milk, hides, grain, flour,
bread, tools. Whoever brings food in eats of it first; the rest is for the others. People eat milk first, then meat, then bread, then food, grain and flour (as porridge),
and honey when there is nothing else. Stone, iron, hemp, hops and hides have no use yet; they
are for later buildings (blacksmith, brewery, tanner).

Wheat comes in as grain. It can be eaten as it is, but milled and baked it goes half as far
again: a miller carries a sack of grain from a store to the mill and brings back flour; a baker
does the same with flour and bread.

Tools make farmers, woodcutters and miners work up to half as fast again: fully when there is
a tool for every one of them, in proportion when there are fewer. One tool in sixteen wears out
each day.

Coin is not kept in a store. It comes from travellers buying provisions at the market, and
shows in the top bar once there is any. It has no use yet: it is for taxes and traders.

A mine keeps what it digs in three storage slots in its yard, each a square block that appears
when full. Villagers with nothing else to do carry the blocks to a store. A mine with full slots
stops digging; a mill and a bakery keep what they make the same way.

## Farms

While you place a farm (or point at one), the ground it can reach is tinted:

| Tint | Meaning |
|---|---|
| None | Nothing can grow: rock, sand, water, paths, buildings |
| Red | Poor soil |
| Yellow | Middling soil |
| Green | Good soil |
| Faint orange | Another farm already reaches this ground (neighbours can work it together) |
| Thin tint | Forest: good land once cleared, which is slow |

A line under the cursor gives the sum: how good the field would be, how many people it would
feed, and how much forest stands in the way.

Each farm chooses for itself what to grow or keep, and chooses again every spring, so farms
change as the village and the land around them change. Food comes first, but not all of one
kind: good soil grows wheat, with a farm of potatoes for every two of wheat; poor soil is
shared between potatoes and grazing. While the village is not short of food, up to a third of
the farms turn to hemp and hops, whichever there is less of. A large village (150 people) with
a surplus keeps pigs.

| Crop | Looks like | Gives |
|---|---|---|
| Wheat | Close furrows, turning gold | Grain |
| Potatoes | Ridged rows with bare earth between | Food; grows well even in poor soil |
| Hemp | Tall dark lines up and down | Hemp |
| Hops | A grid of poles | Hops |
| Cattle | A fenced pasture, brown animals | Milk every day; meat and a hide when one is slaughtered |
| Sheep | A fenced pasture, white animals | Less milk and meat than cattle, but on the poorest land |
| Pigs | A small pen | Meat only, and only while there is grain or food for them in the stores |

Every farm, whatever it grows, also keeps a few animals in a fenced pen at the side of the barn
(30 to 38 pixels across, differing from farm to farm, and clear of the fields),
and as soon as its first fields are sown it sets out three bee hives behind the barn. The
bees make honey and the fields give up to 30% more; both count for more the closer the fields
lie, on average, to the hives.

A farm that turns to animals first fences its pasture, which costs wood (one unit per ten pixels
of fence) and stops when there is none. Then the herd grows by one every four days up to its
limit; once it is full, an animal is slaughtered every four days. Milk, meat and hides wait at
the farm for someone to carry them to a store. A farm that
goes back to crops takes its fence down.

A crop is sown pixel by pixel, and each pixel grows on its own through visible stages, so a
field's colour shows how far along it is. From midsummer the farmers reap whatever has ripened.
What still stands in winter dies.

## Seasons

A year is 32 days: eight per season. A day is 3 minutes at speed ×1.

| | Spring | Summer | Autumn | Winter |
|---|---|---|---|---|
| Daylight (work hours) | Medium | Long | Medium | Short |
| Fields | Sowing | Growing, first reaping | Reaping | Nothing; standing crops die |
| Woods | Forage | Forage | Forage | Game only |
| Births | Most | Some | Few | Rare |
| Newcomers | Normal | Normal | Normal | Few |
| Fuel per lived-in house | — | — | One log's worth a day | Two a day |
| Fishing | Yes | Yes | Yes | The water is frozen |
| Travellers | Yes | Yes | Yes | None |
| Snow | — | — | — | Slows anyone off the trodden paths |

Snow comes to the open land first and creeps in toward roads and buildings, which it reaches
last. In the thaw the roads clear first, and the drifts against the walls are the last to go.

## People

The village starts with 32 adults and 6 children, and wood for ten houses.

- **Routine:** by day their job, else building or carrying goods, else felling trees or
  foraging if wood or food is short, else sitting by a fire or standing about the market. In the evening they eat at the
  nearest store and gather at their fire pit - a third of them at the tavern. From there they
  may wander over to a neighbouring fire, tavern or market: it is these walks between
  neighbourhoods, not to the centre, that wear the cross streets. Then home — to the porch,
  where they sit out the evening before going in.
- **The night watch:** the town hall keeps one watchman for every 50 people (one to six). They
  rest by day and walk the town by night from one gathering place to another, each with a lamp
  that lights the way.
- **Market stalls** are minded by the children of farming families. If no farm has a child, a
  farmer must leave the field to do it, and goes back once there is a child for it.
- **Travellers** walk in by the old roads outside winter, rest a night at the tavern (the town
  hall if there is none), buy provisions at the market if a stall is minded and the village has
  food to spare, and walk on. A few stay for good: 1% in a hungry village, 4% in a fed one, 8%
  in a fed one with a tavern.
- **Children** are born to two adults with a house of their own, a free bed and a fed village.
  They play around the house from first light until they are called in, do not work, grow up in
  a year, then leave to make a home of their own.
- **Old age** takes villagers after five to seven years.
- **Hunger:** four days with nothing to eat kills.
- **Cold:** winter nights without a home kill a grown villager after four; in a house with no fuel
  the cold builds slowly — a winter without fuel takes the children and the old.
- **Newcomers** walk in from the map's edges when there is food to see everyone through to the
  next harvest. They do not wait for a bed.

## Knowing how things stand

The top bar shows the people (how many, children, free beds, without work, homeless, on their
way) and every good in store as a coloured chip with a number; pointing at a chip names it and
gives its limit and yesterday's coming and going.

`Tab`, or a click on the town hall, opens the town screen. It shows the **work order**: the
trades from the one filled first to the one filled last, each with its hands at work out of the
places there are. Food comes first to begin with, then warmth, then the rest. A click on a trade
moves it up one place; people then move to it from the trades below. The screen also shows who
has no work and whether they are building, carrying or idle; yesterday's food and wood, in and out; and the
outlook for the year - people gained and lost, how many days the food will last against the days
to harvest, and whether the wood will cover winter.

While a mine is being placed, the view is tinted green where a mine would have enough to dig and
red where it would not.

## Fuel and warmth

From autumn on houses must be heated: a log's worth a day in autumn, two in winter. They burn
coal if there is any, otherwise wood, and a lump of coal gives twice the heat of a log. A heated
house keeps its roof clear of snow and its chimney smoking; an empty or unheated one is buried -
though a snowed-over roof stays a shade darker than the snow on the ground, so buildings can
always be told from the land. A fire pit without wood goes dark.

At night light spills from open doors a little way down the path; the tavern is never dark, a
baker's oven burns through the night, and the watch carry their lamps.

Woodcutters and foragers rest when the village has plenty. Game and forage live in the forest,
are used up and come back; where the forest is cut down they are gone.
