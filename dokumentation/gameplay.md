# Gameplay rules

Every number here lives in `src/config.rs`.

## The land

Forest is the land's default state: about two thirds of it is under trees. The game starts in
a clearing in the middle of an 8192×8192 pixel map. Each kind of ground behaves differently.

| Ground | Farming | Walking | Notes |
|---|---|---|---|
| Lush grass | Best soil (100%) | Normal | |
| Dry grass | Poor soil (50%) | Normal | Large dry regions |
| Bare earth | Middling soil (75%) | Normal | |
| Rock | Nothing grows | Slower | Stone mines quarry it |
| Coal seam | Nothing grows | Slower | Dark veins in rocky ground; coal mines quarry it |
| Sand | Nothing grows | Slow | Lake shores |
| Gravel | Nothing grows | A little slower | What a quarry leaves behind |
| Marsh | Nothing grows | Very slow | Too wet to build on |
| Water | — | Impassable | |

Forest is slower to walk through and hides whoever is under the trees. Worn paths are faster
than any ground. Trees grow back on land that is left alone — not on paths, fields or right next
to buildings — over a few years.

## Buildings

You mark a site (any position, any angle); villagers build it in stages.

| Building | Key | Workers | What it does |
|---|---|---|---|
| Town hall | `T` | — | The centre: stores everything, people eat here. Only one; the button disappears once it is marked. |
| House | `H` | — | One household: two adults and up to three children |
| Farm | `F` | 4 | Sows and reaps the ground around it |
| Fire pit | `P` | — | Where people gather; burns a log a day |
| Woodcutter | `L` | 2 | Fells trees for wood, as far away as it takes |
| Hunter | `U` | 2 | Hunts game in the forest, as far away as it takes |
| Stone mine | `M` | 3 | Quarries rock within reach; needs rock nearby |
| Coal mine | `C` | 3 | Quarries a coal seam within reach |

### What the villagers do on their own

One site at a time, never more than four open, and only after yours:

| Need | Response |
|---|---|
| More homeless adults than room in houses | A house next to existing ones, door toward the nearest path |
| More people than farms and hunters can feed | A farm where the soil is good, else a hunter at the forest's edge |
| The woodpile low and too few woodcutters | A woodcutter at the forest's edge |
| A home with no fire within 200 px | A fire pit nearby |

They do not found mines; those are yours to place.

## Farms and the aura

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
feed, and how much forest stands in the way. Hunters, woodcutters and mines show a similar line.

Crops are sown pixel by pixel in spring, then each pixel grows on its own through visible
stages — tilled soil, shoots, greens, turning, gold — a little faster on better soil. From
midsummer the farmers reap whatever has ripened, every day until winter. What still stands in
winter dies. Poor soil gives a thinner harvest.

## Seasons

A year is 12 days: three per season. A day is 3 minutes at speed ×1.

| | Spring | Summer | Autumn | Winter |
|---|---|---|---|---|
| Daylight (work hours) | Medium | Long | Medium | Short |
| Fields | Sowing | Growing, first reaping | Reaping | Nothing; standing crops die |
| Births | Most | Some | Few | Rare |
| Newcomers | Normal | Normal | Normal | Few |
| Fuel | — | — | — | Every lived-in house burns one a day |
| Snow | — | — | — | Slows anyone off the trodden paths |

## People

- **Routine:** work by day (their job, else building, else sitting by a fire), eat at the town
  hall in the evening, gather at the fire pit, sleep at home.
- **Children** are born to two adults with a house of their own, a free bed and a fed village.
  They do not work, grow up in a year, then leave to make a home of their own.
- **Old age** takes villagers after five to seven years.
- **Hunger:** four days without food kills.
- **Cold:** winter nights without a home kill a grown villager after two; in a house with no fuel
  the cold builds slowly — a whole winter without fuel takes the children and the old.

## Fuel and warmth

Houses burn coal if there is any, otherwise wood. A heated house keeps its roof clear of snow
and its chimney smoking; an empty or unheated one is buried white. That is how to read at a
glance which houses are lived in. A fire pit without wood goes dark.

Woodcutters and hunters rest when the village has plenty, so the forest is not emptied for
nothing. Game lives in the forest, is depleted by hunting and breeds back; where the forest is
cut down it leaves.
