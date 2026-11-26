> **Removed 2026-11-26** (the owner: "drop the trader and drop the gold as it will do nothing"). The trader, the trading post, gold, taxes, mercenaries, hops and barley are gone from the game; this plan is kept as the record of how it worked.

# Gold and the trader (plan)

Status: plan 2026-11-19; the owner's choices at the end of this file. Phases 1 to 4 built
2026-11-19.

The owner's ask (2026-11-19): soldiers no longer cost gold - they already eat, use up arrows and
kit, and keep haulers busy. Gold still comes from visitors at the tavern. A trader comes with a
caravan sized by what it brings: the first time three horse carts each pulling a second wagon
(six in all), growing to ten horse carts at most. It camps near the town on open ground, and a
notice says it has come. To it the town sells processed goods - all weapons and armour, cloth,
barrels (not iron ingots or leather: too raw) - and from it buys leather, iron ingots, stone,
coal and weapons. Goods are carried to the trader to be sold; what was bought and not fetched
when it leaves is left lying where it camped. Extra people come to the tavern with it.

## Where gold stands today

- **In:** taxes at midnight, a coin for every 5 grown villagers (`TAX_ADULTS`; 6.25 since 2026-11-25); travellers lodging
  at a tavern, 2 a night (`TAVERN_NIGHT`); travellers buying provisions at a market (`PRICE`).
- **Out:** every soldier 1 a day (`SOLDIER_PAY`); every guard but the first `GUARD_PAY` a day;
  hired mercenaries 3 a day (`MERCENARY_PAY`).
- **Gates:** a garrison enlists only while the gold would pay every soldier for `GUARD_FUNDED`
  days; guards and mercenaries are hired on the same rule.

## The plan

1. **Gold rework.** *Done:* soldiers and guards cost nothing; enlisting and keeping guards no
   longer wait for gold; mercenaries are still paid; taxes stay. The top bar's gold tip says where
   gold comes from and what it buys.
2. **The caravan comes.** *Done* (three horse carts each with a wagon every visit until
   phase 4; where forest reaches far past the town it camps among the trees, the fire and tents
   left out where trees stand - its people could fell them, as road camps do, later). Every few days, out of winter, a caravan sets out from the map's edge
   along the roads: horse carts, each pulling a second wagon (drawn hitched behind), driven by
   the trader's people, and walks to the town - nothing appears out of nowhere. It camps on the
   nearest open ground outside the town (the road camps' search, made larger): the carts in a
   ring, tents, a fire. A notice ("A TRADER HAS COME - 6 CARTS") and a trader icon on the top bar
   while it is there, with its days left. Its people lodge at the tavern and pay for it. After
   its stay it packs up and drives back the way it came.
3. **Trading.** *Done*, by standing orders (the owner's choice): the trade panel opens from the
   top bar's gold; the yard is a small yard of crates in the ring. Clicking the trader's camp (or the top bar's icon) opens a trade panel: what it
   buys from the town and at what price, what it sells and at what price, and the gold. The
   player sets amounts; haulers carry what is sold from the stores to the camp, and the gold is
   paid as each load arrives. What is bought is unloaded at the camp as a pile and the haulers
   bring it to the stores. When the caravan leaves, a bought pile not fully fetched stays lying
   there, to be fetched later; goods carried out to sell and not yet handed over go back.
4. **The caravan grows**: the more was traded last time, the more carts next time, three to ten.
   *Done:* a pair more after 20 or more traded a pair, a pair fewer under 5 a pair.

### What it trades (first draft)

- **Buys from the town** (the town sells): swords, spears, bows, shields, leather armour, iron
  armour, arrows, wooden arrows, bolts, barrels, carts, horse carts, tools, ale, yarn (there is
  no cloth yet; see below).
- **Sells to the town**: leather, iron ingots, stone, coal, and weapons (swords, spears, bows,
  shields, arrows).
- Prices from `PRICE`, the trader selling dearer than it buys.

## Suggestions for the trader

1. **Standing orders.** In the trade panel at any time: per good "keep N, sell the rest" and "buy
   up to N". When the caravan comes, the haulers start at once without the player - the town
   trades by itself, like it builds by itself, and the player only sets the rules.
2. **Prices that move.** What the town sells a lot of gets cheaper next visit, what it buys gets
   dearer; a good it never sells creeps back up. Worth watching, never a puzzle.
3. **A trading post.** A building where the caravan always camps, close in; haulers carry goods
   to sell there before it comes (it holds them), so trading starts the moment it arrives.
4. **News from the road.** The trader tells what it saw: the next raid's day, side and size
   (giants among them) - for gold, or free to a good customer. Fits a game about defence.
5. **Something to defend.** The dead may fall on a caravan camped outside the walls; a caravan
   lost means the trader stays away for a while. Gives the player a reason to wall in the
   trading post.
6. **Rarer goods.** Horses, a hired company (mercenaries for gold, for a raid's length), ballista
   bolts, seed for a new crop.
7. **Cloth.** A weaver (yarn into cloth) gives the town a good worth selling, as the owner
   named it.
8. **People.** A few of the caravan's people sometimes stay as settlers, like travellers do.

## The owner's answers (2026-11-19)

- **Gold is spent on** the trader and mercenaries. Soldiers and guards cost nothing.
- **Taxes** stay.
- **The caravan** grows from 3 to 10 horse carts, each pulling a wagon: 6 to 20 in all.
- **Trading** is by standing orders: a trade panel open at any time, per good "keep N, sell the
  rest" and "buy up to N"; when the caravan comes, the haulers start by themselves.

## Second round (the owner, 2026-11-19)

"create the trading post, with the caravan a group of settlers comes as well. rarer gods we want
to add also. make the caravan targetable by the enemy. if attacked then the next trader will be
smaller. trader will spawn far away from enemies entry point, on the other side of the map. what
is in the trader should be variable and the amount based on the caravan size."

The owner's answers: rare goods - horses, mercenaries, iron armour and bolts, and seed for new
crops; two settlers for each horse cart; carts the dead smash lose their goods, and the next
caravan is a horse cart smaller for each lost; the trading post is optional.

5. **Far side, varied goods, settlers.** *Done:* in by the gate furthest round from the dead's
   next way in; each kind of goods by chance, scaled to its carts; two settlers a horse cart.
6. **The dead attack the caravan** *(done)*: carts on the road or in camp are struck; a cart takes several
   blows, then is wrecked where it stands with its goods; the next is a pair smaller for each.
7. **The trading post** *(done)*: a building the player places; the caravan camps beside it, and its
   store gathers goods for sale before it comes.
8. **Rare goods** *(done)*: horses (led to the stable), a mercenary company (for the next raid), iron
   armour and bolts, seed for hemp, hops and barley. *Changed 2026-11-20:* every caravan brings
   mercenaries, and they are a company of their own with no garrison, for a season
   (`gameplay.md`, *Mercenaries*).

## Deals (the owner, 2026-11-20)

"for the trader we want 2 lists, left list sell, row item like (icon, name, (- numberInput +)). and
the second list is the buy (only the items he have available). and beneath the 2 lists we get the
gold how much we need to pay or gain. once it is accepted. the trader will take in gold directly
and then he will move each item over from the storage, or a hauler will have to cart it to him.
once the trader receives it then he will release the most expensive item the user bought. as long
as items are moving the trader stays, he will wait up to 3h more for the moving of goods."

The owner's answers: the town is paid as its goods arrive (when it sells more than it buys); a
bought item is handed over, the dearest first, once what has been paid and brought covers it;
the standing orders are replaced by deals; the rarer things are in the buy list. Built: see
`gameplay.md` (*Trading is by a deal*) and `architecture.md` (*Trading*).
