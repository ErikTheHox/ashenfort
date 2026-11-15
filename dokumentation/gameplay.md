# Gameplay rules

Every number here lives in `src/config.rs`.

You are a god, not a ruler. You mark where buildings should stand; the villagers build them, and
found what they lack themselves. They choose their own crops, jobs and errands.

## The land

Forest is the land's default state: dense, closed forest covers more than half of the 8192×8192
pixel map, right up to the small glade where the game starts. Each kind of ground behaves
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
| Water | — | Impassable | |

There is always an outcrop with coal and one with iron a short walk from the start.

Forest is slower to walk through and hides whoever is under the trees. Worn paths are faster
than any ground. Trees grow back on land that is left alone.

One light, in the north-west, lights the whole world: every roof face is shaded by the way it
faces, and buildings and trees throw short shadows to the south-east.

## Buildings

You mark a site at any position and any angle (press and drag to aim the door, or `Q`/`E`).
Nothing is turned for you. Villagers build it in stages, using up wood as they go; with no wood
the work stops. Trees felled to clear a site count toward its timber.

Each kind has its own outline so it can be recognised at a glance.

| Building | Key | Shape | Workers | Wood | What it does |
|---|---|---|---|---|---|
| Town hall | `T` | Cross | — | 0 | The centre: a store, and where people eat. Only one. |
| House | `H` | Square, with a porch | — | 8 | One household: two adults, up to three children |
| Farm | `F` | Barn and round silo | 4 | 10 | Sows and reaps the ground around it |
| Fire pit | `P` | Ring of stones | — | 2 | Where people gather; burns a log a day |
| Warehouse | `G` | Long beamed shed | — | 12 | Adds storage |
| Apiary | `B` | Three hives | — | 2 | Bees make honey; farms nearby reap a fifth more |
| Woodcutter | `L` | Cabin and log stack | 2 | 0 | Fells trees, as far away as it takes |
| Forager | `U` | Cabin and drying shed | 2 | 4 | Roams the woods for game, mushrooms and berries |
| Stone mine | `M` | Shaft house and yard | 3 | 8 | Quarries rock within reach |
| Coal mine | `C` | Shaft house and yard | 3 | 8 | Quarries a coal seam within reach |
| Iron mine | `I` | Shaft house and yard | 3 | 8 | Quarries an iron vein within reach |

### What the villagers do on their own

One site at a time, never more than eight open, and yours come first:

| Need | Response |
|---|---|
| More homeless adults than free beds | A house next to existing ones, door toward the nearest path |
| More people than farms and foragers can feed | A farm where the soil is good, else a forager's hut where there is game |
| The woodpile low and too few woodcutters | A woodcutter at the forest's edge |
| Too little room for the harvest | A warehouse |
| Farms without bees | An apiary |
| A home with no fire within 200 px | A fire pit nearby |

They do not found mines; those are yours to place.

## Stores

Goods are kept in the town hall and in warehouses, which set how much of each can be held. What
is brought in beyond that is lost. People carry what they gather to the nearest store.

Goods: food, wood, stone, coal, iron, hemp, hops, honey, meat, milk, hides. People eat milk
first, then meat, then food, and honey when there is nothing else. Stone, iron, hemp, hops and
hides have no use yet; they are for later buildings (blacksmith, brewery, tanner).

A mine keeps what it digs in three storage slots in its yard, each a square block that appears
when full. Villagers with nothing else to do carry the blocks to a store. A mine with full slots
stops digging; an apiary keeps its honey the same way.

## Farms

While you place a farm (or point at one), the ground it can reach is tinted:

| Tint | Meaning |
|---|---|
| None | Nothing can grow: rock, sand, water, paths, buildings |
| Red | Poor soil |
| Yellow | Middling soil |
| Green | Good soil |
| Orange | Another farm already reaches this ground |
| Thin tint | Forest: good land once cleared, which is slow |

A line under the cursor gives the sum: how good the field would be, how many people it would
feed, and how much forest stands in the way.

Each farm chooses for itself what to grow or keep, and chooses again every spring, so farms
change as the village and the land around them change. Food comes first. Good soil grows wheat;
poor soil is shared between potatoes and grazing. Once the village has food to spare, up to a
third of the farms turn to hemp and hops, whichever there is less of. A large village (150
people) with a surplus keeps pigs.

| Crop | Looks like | Gives |
|---|---|---|
| Wheat | Close furrows, turning gold | Food |
| Potatoes | Ridged rows with bare earth between | Food; grows well even in poor soil |
| Hemp | Tall dark lines up and down | Hemp |
| Hops | A grid of poles | Hops |
| Cattle | A fenced pasture, brown animals | Milk every day; meat and a hide when one is slaughtered |
| Sheep | A fenced pasture, white animals | Less milk and meat than cattle, but on the poorest land |
| Pigs | A small pen | Meat only, and only while there is feed for them in the stores |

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
| Fuel | — | — | — | Every lived-in house burns one a day |
| Snow | — | — | — | Slows anyone off the trodden paths |

## People

The village starts with 32 settlers.

- **Routine:** by day their job, else building or carrying goods, else sitting by a fire. In the
  evening they eat at the town hall and gather at the fire pit. Then home — to the porch, where
  they sit out the evening before going in.
- **Children** are born to two adults with a house of their own, a free bed and a fed village.
  They play around the house, do not work, grow up in a year, then leave to make a home of their
  own.
- **Old age** takes villagers after five to seven years.
- **Hunger:** four days with nothing to eat kills.
- **Cold:** winter nights without a home kill a grown villager after four; in a house with no fuel
  the cold builds slowly — a winter without fuel takes the children and the old.
- **Newcomers** walk in from the map's edges when there is food to see everyone through to the
  next harvest. They do not wait for a bed.

## Fuel and warmth

Houses burn coal if there is any, otherwise wood. A heated house keeps its roof clear of snow
and its chimney smoking; an empty or unheated one is buried white. A fire pit without wood goes
dark.

Woodcutters and foragers rest when the village has plenty. Game and forage live in the forest,
are used up and come back; where the forest is cut down they are gone.
