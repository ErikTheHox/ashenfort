# The military (design)

**No spears since 2026-11-23** (the owner: swordsmen already do for the front line, spears
were needless). The spearmen's garrison, the spear and the weaponsmith's spear are gone;
the town guards carry swords. The *Phases* below are the history of how it was
built and still speak of spearmen.

**No war stable since 2026-11-26** (the owner's): it is dropped, and with it the riders it
trained - raiders, cavalry, horse archers - their horses' pace and feed, the horse pens of their
camps, and the chamber of war (its war panel is the left-hand WAR button). The army is
swordsmen, bowmen and militia. The history below still speaks of them.

**Raiders again since 2026-12-16** (the owner: "Let's reintroduce the horse raiders. This time
they should be a heavy calorie ... Their main aim will be charge. They will fire a few arrows
but ... weak ones ... they can be reinforced with horse armor. which cost two three times normal
iron armor with leather of course They need a shield, they need a sword, they need a bow, they
need arrows"). Heavy cavalry, hired at the garrison (a RAIDERS row beside swordsmen and bowmen):
- **Kit:** a sword, a shield, a bow and a sheaf of arrows (20; stock moves by the sheaf), and a
  horse. The horse farm's horses beyond its breeding pair are led to a garrison with raiders to
  mount (`Game::raider_horses`), after the mines; the farm breeds while a garrison wants them.
  No horse at the garrison, no raider. A recruit takes iron or mail as any soldier does.
- **Horse armour** (3x mail: 6 iron, 3 coal, 6 leather, 12 hours at the weaponsmith): taken when
  there is some, never needed; two more blows to fell its rider. Shown as mail on the horse's
  chest and croup.
- **Hay:** a horse eats 1 hay a day (from its camp's kitchen tent or the town's stores); fed, a
  raider rides at 2x a soldier's pace and charges at 3x; unfed, at a soldier's pace.
- **The charge** (`war::ride_charge`): on attack or guard, from 60 px off the company stands its
  ground a moment and shoots (weak arrows, as wooden ones however tipped, a shot every 5 s - a bowman's every 2.5 -
  60 % of a bow's reach), then rides straight through the dead to open ground 40 px past the
  deepest of them, wheels about, stands a moment and charges back. Each rider strikes every one
  of the dead it rides through for 3 (up to 2 a pass); at the gallop half the blows at it miss
  (not a giant's). With no open ground beyond (hemmed in) they fight with the sword where they
  stand. On HOLD they do not charge. Riders join only riders and do not go up on walls or man
  towers; let go, a raider hands in the bow and the horse armour and the horse goes back to the
  garrison.
- **Measured** (`swords` scenario, `AF_ARM=raider`, 30 against 200 skeletons on attack): kitted and
  drilled (mail, horse armour) 25 stand, all the dead slain (30 swordsmen: all fall, 65 slain);
  raw (no armour, no horse armour, no drill) all fall, 74 slain (swordsmen: all fall, 19 slain).
  Hemmed in against water (`tests/raiders.rs`), 20 kitted fell 192 of 200 and 4 stood.

**One garrison since 2026-11-26** (the owner's): the bowmen's and the swordsmen's garrisons are
one, the GARRISON (the swordsmen's look and picture). Its panel has one company size and a row
for each troop, as a smith's recipe (since 2026-11-26, the owner: "have paths for the soldiers
like smiths, show all possible versions"): the kit a recruit takes, with how much of it its
recruits can have - in its store, an armory, another store or on a smith's shelf, less what is
claimed (since 2026-12-05; its own store only before) - red short of the company being hired - `>` the troop, and its own `HIRE`; each company is of the arm it was hired as
(`Company::arm`), up to 60 strong, as many companies as the player likes. It keeps every arm's kit.
Where the text below speaks of a bowmen's or a swordsmen's garrison, it is this one.

The village's defence against the dead. The garrisons, the fortifications - walls, gates,
ballistas and the greater engines - and the arrow supplies are **built only by the player**. On
their own the villagers raise:
- a fletcher's from the 4th of the first summer, a woodwright's from the 6th, and a weaponsmith's
  once what it needs stands;
- a leatherworker's once a garrison wants armour and there are hides;
- an armory from 100 people, once there is a garrison;
- from the first winter, an arrow tower for every 12 houses.

(Guard posts were dropped on 2026-11-17.)

Status: design, agreed piece by piece in conversation on 2026-11-16. Built in the phases at the end.

## Buildings

| Building | Makes or holds |
|---|---|
| Woodwright | Since 2026-11-26 (the owner): the militia's wooden spears (1 wood) and wooden shields (2 wood), a spear and a shield for each of the militia hired and waiting for them, and kept over for one company more (10) while the town hall has places free (a garrison till 2026-12-04; since 2026-11-30, the owner: a smaller reserve - for every free place in the garrisons that day, which drained a young town's wood; the militia halls' places till then). Open with a forester; the weaponsmith waits for one |
| Weaponsmith | Shields (2 wood + 1 iron), swords (2 iron + 1 coal), iron armour (2 iron + 1 coal + 2 leather), each 4 hours of work (since 2026-12-02, the owner's: mail's leather new, a shield 1.6 hours and a sword or mail 3 before; a shield's leather that day was taken off again) - the iron arms only since 2026-11-26 (the wooden spears and shields went to the woodwright). Needs a woodwright and a brick kiln, and 30 bricks (`ARMS_BRICKS` 20, +30%, up to the next 5). Open as soon as what it needs stands - a smelter built, since 2026-11-29 (the iron step by step); no day waited for since 2026-12-01 (gameplay.md, *No building waits for a day*; from the first wave's day 2026-11-27 till then); mail from the start since 2026-12-01 (from the third wave's day till then) |
| Fletcher (the arrowsmith; by name since 2026-11-26) | Bows (2 wood), arrows in sheaves of 20 (1 iron + 1 wood) - with no iron, wooden arrows (1 wood), whose hits do harm only half the time, and which are given iron heads once there is iron (since 2026-12-03, the owner's: 1 iron a sheaf, no wood). Bowmen shoot the iron-headed ones first. The arrowsmiths keep three quivers' worth in store for every bowman and every free place in the garrisons, and bows for one company (10) at the town hall while it has places free (since 2026-12-07, as the woodwright's for the militia, so the villagers leave them be - not its arrows, whose wood put 110 on every young town's plan; an arrowsmith is founded once bowmen are called for at the hall, as without a garrison) (no more places than a tenth of the people, or 10; `QUIVERS_IN_STORE`; one until 2026-11-21, when a long game ran out of arrows in its second autumn of raids), and another arrowsmith is founded while the stores hold under half of that. In war (`Game::at_war`) the town plan fills the war workshops' places first and shares the other hands by the plan (2026-11-21: five arrowsmiths stood empty for days while quivers ran dry). Bolts for the ballistas (1 wood + 1 iron each), while there are ballistas: twice what their stores hold |
| Leatherworker | Leather armour (2 leather, tanned from hides at the tannery) |
| Armory | A large store for weapons, armour and arrows only; garrisons draw their kit from it first. Pulls arms and armour by default |
| Arrow supply | A small store, as big as a market stall, for arrows only; pulls arrows by default |
| Garrison | Raises companies of swordsmen (sword and shield) and of bowmen; the militia are hired at the town hall since 2026-12-04 (the owner's), here from 2026-11-30 till then (the owner: "add militia - takes wood spear and wood shield, + leather armor if available (but not needed)"), up to 60 each, as many companies as the player likes. The militia: a wooden spear and a wooden shield each (+1 wound), leather armour (+1) if there is any; a weaker front line, one blow a swing (`MILITIA_HIT`) at 6.5 px (`MILITIA_REACH`). Till then a militia hall of their own raised them, and the shield was only if there were any; the hall is gone, and one in a save from before is left out on loading, with its soldiers. Placed only once a weaponsmith or a fletcher is built (since 2026-12-01) |
| Training ground | Since 2026-11-27 (the owner): where by day the soldiers at home in the garrisons within a 20 s walk drill, 64 at once; 16 days of it for 50% more damage and defence, in step (10% trained, 5% more). 40 wood and 20 stone; see *Training* below and the building table in [gameplay](gameplay.md) |
| Stone wall | The only wall since 2026-11-23 (the owner took the wooden wall out, to keep it simple). 16 px across: battlements toward the dead, a flagstone walkway; 20 stone a section, no wood - laid along a smooth curve: press where it starts and drag (or click) to where its first length ends, then click on for more lengths, end to end (the next is drawn on to the cursor); drag the square on any point or the marker halfway along a length, which bends it through that point; its window above the build bar shows its length, stone and, in red, why it cannot be built; BUILD (or Enter) builds all of it, DROP (or Esc) drops it (since 2026-11-23). It may cross a river up to 60 px wide, standing in it. With a wall, gatehouse, tower or ballista in hand, each wall's inside is lined white and each stair foot and gatehouse inner door has a white bar: the safe side and the ways in. Each length is cut into sections about 32 px long, each owning its own pixels. Its ends join another wall within 12 px, or are carried into rock or water within 24 px so no gap is left. A gatehouse goes in by itself wherever a road crosses it. While it goes up each section is a trench with the wall rising along it; a skeleton beside what has risen strikes it, every blow knocking off a 32nd of the section's building (a quarter of a giant's), and the dead walk through what is still trench. Finished, it never burns (skeletons set it alight till 2026-11-23). Skeletons and the armoured climb it where they come to it: 400 ticks at its foot (`WALL_CLIMB_TICKS`: 20 s at speed 1), standing before it - out of reach of the swords up there, as the soldiers are of them; arrows reach them - then over it at their walking pace, some 46 ticks, striking a soldier up there who is within their reach as they cross (they do not turn along the walkway for one). So the first blow from one of the dead comes no sooner than 20 s after it came to the wall (the owner, 2026-11-29: "20s before the first blow, on the wall they will move normal speed again"; till then at a crawl all the way, 6% of their pace: some 760 ticks over it, in reach of the front rank after 143, of its swords after 95) (the owner, 2026-11-29: "yes they climb" - see *The tide* under The dead; till then they went by a gatehouse and struck that, and climbed only a wall with no way in for the living and no giant on the field - with one, they crowded the wall's face before it till it clubbed a section down). A gatehouse's passage they cannot climb: those who come to it strike it, as before. The builders raise a broken section again unless one of the dead is at its very gap. Pulling down a section (CLEAR) moves the wall's remembered end to the end of what is left; a wall with nothing left is forgotten - nothing joins it, nor is its inside lined (since 2026-11-23). See [walls-plan.md](walls-plan.md) |
| Moat | A ditch of water between muddy banks, 15 px across (10 until 2026-11-30, the owner: "50% thicker"; one dug before keeps its width), no wood - only digging. Click a wall with the moat tool and it is dug along the whole of that wall at once, on its outside, 2 px out from its face, with a gap before each gatehouse so the way out stays open - a gatehouse cut in later too cuts its gap in a moat or stakes already there (since 2026-12-05; before, they ran on across its way). Drawn like a wall, its ends are carried into rock or water the same way, and it leaves a gap where a road crosses. Everyone wades it, slowly (30% of their pace): the dead, and since 2026-11-30 villagers, their carts and every soldier (the owner: "make it so normal soldiers, and npcs can walk across moats slowly"), who take it only where the way round is some three times as long - it holds the dead up, not the town's own. Nothing burns it. **The dead do wade it since 2026-11-29** (the owner: "make sure that moat works, that they can traverse them"): its muddy banks, a pixel or two of earth each side of the water, were taken for something standing, and of 300 before a moated wall some 250 stood on the outer bank while a trickle got in where the bank left a gap. Now the whole wave goes through it, at 30% of its pace, a giant too, and up the wall beyond |
| Stakes, powder mine | The traps (2026-12-04; [traps-plan.md](traps-plan.md)): the dead do not see them. What they do: the building table in [gameplay.md](gameplay.md) |
| Gatehouse | Put into a wall by itself where a road crosses it, or cut in by hand: the living pass, even while it goes up (its passage open ground till it rises; since 2026-11-23); the dead stop at what has risen of it - a skeleton tears down one going up, and batters a finished one: it is stone, and does not burn (since 2026-11-26, the owner; it burned like a cottage till then, and the walled towns fell through their gates) - and since 2026-11-29 it looks it and is built of it (the owner: "the wall gate needs to be stone"): two stone towers either side of the passage, 30 stone and no wood (15 wood till then), and a skeleton climbs its towers as it does the wall. Since 2026-11-30 it is drawn as dressed stone, not as planks, with a corner stone standing out at each corner like a tower's bastions (the owner: "make the gate house in stone and not wood, visually"); all of it the stone wall's materials, so the dead take it for the wall as before. Knocked down, it is a gap, open, which the builders raise again like a broken section |
| Tower | A stone platform 22 px square, standing proud of the wall, with bastions at its corners and boxes mid-edge (of planks and logs till 2026-11-30); 80 wood, 40 stone and 10 iron ingots. It does not burn, and no skeleton harms it. Its own crew mans it, with those hiding in it and the guards on duty in the places left, or a company posted by it (*Tower crews* below) - 10 bows on top, shooting 1.95 times as far as from the ground (175 px; half as far again until 2026-11-24). Holds 5 times the arrows its archers carry (3,000; it pulls them by default), 10 bows, and two days' meals and ale for a crew of its own, who eat from it |
| Ballista | A bolt-thrower on an octagonal tower of stone, 25 px across (since 2026-11-30; a tower's square platform with its bastions from 2026-11-22; a low 13 px platform before), which does not burn, 40 wood and 40 stone, placed anywhere - by a wall it goes onto it as a tower does, built or still to be built. Soldiers work it, never the town guards: its own crew of two, hired from its panel (`STAFF BALLISTA`; they need no kit and are never called out), or, with no crew of its own, two of a company posted within 60 px of it - its bowmen, or its front-line men if it has none. One alone winds it at half pace. It looses a bolt at once at the nearest giant within three times a bow's reach (270 px; twice, 180 px, until 2026-11-24), else at the nearest of the dead, and is wound again in 8 seconds. A bolt does 10 where it comes down within 6 px of one (a giant takes 40, a skeleton 3). Holds 12 bolts and pulls them by default; with none it does not shoot. Its store keeps two days' meals for its crew. The bow turns to its aim; a bolt in its groove while it has one. See [giants-plan.md](giants-plan.md). Open from the start since 2026-12-01 (the owner: "i dont like artificial locks"; from the third wave's day, the first day of the second year, since 2026-11-27) |
| Cannon tower | Black powder (2026-11-30, `config::BLACK_POWDER`; [black-powder-plan.md](black-powder-plan.md)): a round stone tower with a cannon, crew of four, 324 px. A fire shell at the middle of the densest of the dead: 6 to the ten nearest within 10 px, then a wave of fire to 14 px, 2 to the first ten it reaches (12 and 20 px till the owner's change late on 2026-11-30, then 10 and 18; the fire 4 px smaller since, the owner's); every 12 s (16 till 2026-12-04). 7 or 8 felled a shell in the open, about 9 at a wall; only a giant can harm it (measured: towers stand against a thousand skeletons, and fall to giants). For masses - it never shoots at a giant alone. Built with a cannon, 10 iron ingots, 40 wood (39 till 2026-12-01), 40 stone. The building table in [gameplay.md](gameplay.md) has the rest |
| Mage tower | Magic (2026-12-01, `config::MAGIC`; [magic-plan.md](magic-plan.md)): a round stone tower with five rune stones round it, its own mage (STAFF MAGE TOWER; no posted company stands in for one), 300 px. Chain lightning every 12 s from its rune stones (5 bolts to a stone, 6 kept): a necromancer in reach first, then crows, then the nearest - never a giant alone - 4 to the first, then up to 5 jumps of 20 px, 3 to each, a giant or a crow too. Built with 5 rune stones, 10 iron ingots, 30 bricks, 50 stone, 30 wood. The building table in [gameplay.md](gameplay.md) has the rest |
| Thunder mortar | Magic, the top weapon (2026-12-01; [magic-plan.md](magic-plan.md)): a squat iron mortar in a round stone emplacement, set behind the wall - never on it - lobbing thunder shells over it, 324 px, every 30 s with its crew of six. A thunder shell: 8 to the 20 nearest within 16 px, the giants first and 40 to each; a wave of fire to 26 px; four forks of lightning from the burst. Built with 2 cannons and 5 rune stones, 20 iron ingots, 80 bricks, 60 stone, 40 wood. Its thunder shells come from the bomb forge. The building table in [gameplay.md](gameplay.md) has the rest |

A ballista's and a cannon tower's CREW panel (since 2026-11-30, the owner: "reload animation like
circles like the production buildings have, just to show it off, it also show the ammunition
count") has a row as a workshop's batch on its card: the bolt's or the fire shell's icon with how
many are in store of the most (`9/12`, red at none), and at the right a ring filling as its crew
winds the ballista or loads the cannon (`Building::winding`), its percent inside; its tip says
READY or how far along.

The smiths make whatever the garrisons are furthest short of, the way the carpenter does, and
keep a stock in hand so a garrison can be refilled when it is needed.

## Soldiers

**Training** (2026-11-27, the owner: "16 days of training for max efficiency, 50% more defence
and damage, gradual: if 10% training then 5% more bonus"). A training ground within a 20 s walk
of a garrison's door (`TRAIN_WALK_SECS`, `Game::find_grounds`) takes its
soldiers at home by day: out of the front door, along the way to it, into their place in its
rows (`train_slot`, by id, 64 places), drilling before the pells (`Duty::Train`). Every tick
there adds a day's drill's share of a day (`Soldier::trained`, up to `TRAIN_DAYS` = 16); the
bonus is `TRAIN_MOST` (0.5) x trained / 16 (`Soldier::drill`). They strike that much harder -
`Game::hit` with the ale's `TAVERN_FIGHT` added on (`Game::fights_harder`, `Arrow::more`) -
and a blow on them is turned aside with a chance of bonus / (1 + bonus) (`dead.rs` `strike`), so
it takes 1 + bonus times the blows to fell them. At evening, with the dead near the town, trained
up, or the ground gone, they walk home; called out, they go from the ground to their company.
Companies standing out at their post do not train, nor do tower and ballista crews. Kept for as
long as they are soldiers (lost when they fall or are let go).

**Ale** (since 2026-12-03, the owner's: `npc-bonuses-plan.md`). `Soldier::ale_day` is the day they
last had a mug; `had_ale` (`ALE_DAYS`, 3) makes them hit `TAVERN_FIGHT` harder and their arrows fly
`ALE_ARROW` faster (`Game::arrow_speed`). `keep_soldiers` gives a mug every third midnight from the
camp's kitchen tent or their own post's store (`POST_ALE`, `CAMP_ALE`: `store_room_plain`; never drawn
off to an alehouse, `plan_hauls`). Those at home in a garrison with an inn (`Building::inn`) walk
there of an evening, a third at a time (`Duty::Ale`, `set_out`), while none of the dead are near. An
engine's shots count the share of its crew with ale (`crew_ale`).

**A tower trains with its own crew** (since 2026-11-30, the owner: "if a tower is staffed, make it
train like the training yard, but over a year"): each of its crew (the `CREW` slider's bowmen)
holds a tenth of its training (`Building::drilled`, up to `TOWER_TRAIN_TICKS`, a year, for a full
crew of 10); every arrow shot from it hits `TRAIN_MOST` x drilled / a year harder
(`Game::tower_drill`): 50% after a year, as a soldier after 16 days' drill. A crew of 5 takes it
to half of that at most, of 1 to a tenth. **Crew let go take their share** (since 2026-12-01, the
owner: "if 1 stay max training will be 10% if it was 100% when fully staffed"): cut from 10 to 1,
a fully trained tower keeps 10%; raised to 10 again, the nine come untrained; let go, none is
left. Guards, villagers and bowmen of a company posted by it shoot with its training but add none
(till then anyone up on it trained it, and it kept it whoever left). A soldier on it shoots with
the better of their own and the tower's. Damage only. Its panel: the settings' gear and `40%`,
its tip `TRAINED 40% - +20% DAMAGE` and that each of its crew holds a tenth.

**A tower's panel** (its `CREW` tab; since 2026-11-30, the owner: "more icons and numbers, no
text"): pictures and figures, their words in tips - its own crew (people, `4/10`; the tip says
who takes the open places), what it shoots in its store (bows and arrows; a ballista's bolts, a
cannon tower's fire shells), and on a tower its training (a gear). Under them **its kills a
day**, a skull by a chart of seven bars as a workplace's goods (`card::draw_days`): the last six
days and today so far, today gold, the year's figure at the right, the day pointed at in its
tip (`KILLED YESTERDAY: 41`). Every arrow, bolt and fire shell carries the tower it was shot
from (`Arrow::from`, `Blast::from`): its crew's, the guards' and villagers' up on it, a posted
company's bowmen on it; a shell's blast and its wave of fire both. One of the dead felled by it
is a kill to that tower (`Game::strike_dead`: `Building::kills_today`, into `kills_days` at
dawn as `made_days`). The lines of words before (its crew, its store, who takes the open
places) are in the tips now.

Soldiers serve in **companies** (2026-11-18; the owner calls them garrisons or groups - in the
game they are companies, the garrison being the building). A company is raised in one garrison
building, lives there, and goes out and fights as one body. The idea of the feel is taken from
other castle-building games; the rules are our own.

- **Hiring a company:** in a garrison's own panel (click a garrison) set
  the company's size with `-` and `+`, five at a click (Shift ten, Ctrl 25, both all the way; on the town hall's ARMY tab one at a click, Ctrl five, Shift ten - since 2026-12-07, the owner's: "make town hall hire +- changes 1. ctr/shift do 5 or 10"), up to 60, and press the `HIRE` on the
  row of the troop wanted - swords and shields `> SWORDSMEN`, bows and arrows `> BOWMEN`; wooden spears and wooden shields `> MILITIA` and bows and arrows `> BOWMEN` (since 2026-12-07, the owner's) on the town hall's ARMY tab, from the town's stores - the hall's bowmen are enlisted while the stores hold a quiver of arrows and fill theirs there once out (since 2026-12-04; a
  garrison's row from 2026-11-30, a militia hall's before; one `HIRE` before 2026-11-26, then `HIRE SWORDSMEN` and `HIRE
  BOWMEN` buttons for a while that day). Since 2026-11-24 (the owner's: "49 of 60 max - I want to set 60") a company
  can be 60 however many soldiers the garrison has out already - before, no more than the room
  it had left of the 60 it housed, and `+` raised a figure hidden behind that. Any number of
  companies can be raised in one garrison; its panel says how many soldiers belong to it. A
  tower's and a ballista's crew are still no more than it holds.
  Each is named by its number and arm: `1ST SWORDSMEN`, `2ND BOWMEN`.
- **Recruits** are grown villagers. Every 20 ticks each garrison with a company short of
  soldiers enlists as many as it is short and there is kit for, all at once (since 2026-11-24,
  the owner's: "people should just join as soon as possible, drop their work"; one every 120
  ticks before). A company waiting for its kit holds no other back (since 2026-11-27: only the
  garrison's first short company was looked at, so swordsmen hired with no sword in the town
  kept the same garrison's bowmen from being raised):
  - those who can be spared go first: grown villagers without work, never a hall guard; then
    those in the trades last in the work order - whatever they were doing is dropped;
  - each recruit fetches their own kit (sword and shield, a bow, or wooden spear and shield) - since
    2026-11-22, the owner: "Soldiers can pick up their own weapons from any storage, and then run to
    the garrison". A garrison enlists one only while every piece lies somewhere in the town not
    already claimed by a recruit on the way: in any store but another garrison (the armory, its own
    store, the hall), or on the shelf of the smith that made it. The recruit leaves their job and home
    and goes for each piece in turn to the garrison's own store if it has it, else an armory (an arrow
    supply), else the nearest place that has it (`Duty::ToKit`; since 2026-11-24 - before, the nearest
    of any); someone else got there first, they try the next nearest. With none left anywhere they
    give up: out of the company, whose place opens again, back to the garrison to hand in what they
    fetched, and a villager again. They carry no weapon until they have it. A villager with a bow
    of their own is raised a bowman with it, and fetches none - even with no bow in any store; raised
    anything else, it goes into the garrison's store (since 2026-12-03, the owner's; before, it was
    gone). If people or kit are short, the company fills as they come free.
  - kit in hand, the recruit walks to the garrison for their arrows (a bowman needs a quiver's
    worth in its store to be enlisted) and armour, and from there joins the company.
  - A company that loses soldiers takes recruits again by itself till it is back to the size it
    was raised to - a replacement for each that falls, wherever the company is (since
    2026-11-24, the owner's; till then only when rehired, `REHIRE` on the war panel, gone
    now).
- **A garrison is a store** of its soldiers' kit, armour, arrows and food (20 of each piece of
  kit, 40 of each food), which it gathers from the other stores: haulers bring it. Soldiers eat
  and arm from it first.
- **Where they are:** a company's soldiers live in their garrison. Called out, they meet at the
  company's **post** - on hiring, the garrison's rally point, else the spawn point, else just out
  before its door - and stand there formed up together until they get an order.
  - **At home**, a company turns out against the dead that come within 500 px of
    its garrison, and goes back in when they are gone.
- **Orders** (click the company's soldiers, or its flag, for a small menu at the right, left of any card open there;
  the war panel lists every company. Not on a tower or ballista: a click there is the building's, its crew's and
  posted bowmen's too - since 2026-11-30, the owner's):
  - `HOLD` - stay where it stands, whatever comes; fight what comes into reach. Since 2026-12-04
    (the owner) its blades **keep the line**: each strikes only at the dead within 12 px of his
    place (`HOLD_REACH`), the ranks behind standing ready, and shield to shield they turn aside
    half the blows on them, but not a giant's club (`HOLD_GUARD`). It loses the fewest soldiers of
    the three orders, but goes after none of the dead that pass it by. (Till then HOLD was the worst
    of the three: 60 undrilled swordsmen lost to 90 skeletons that they beat on `ATTACK`.)
  - **Blades keep apart** (2026-12-04): those after the dead stand 4 px from one another
    (`BLADE_ROOM`, `Game::part_blades`) - they stood inside each other till then, the fight one
    heap - and none strikes at one of the dead already down. The man behind steps up into the place
    of one who falls (`close_up`); the whole line moved along one place till then. Swords swing
    every 31 ticks for it, the militia every 48 (36 and 54 till then): as strong in all as before.
  - **Blades fight loose** (since 2026-11-24, the owner's: the line kept its shape and wheeled
    about, striking): under any order but `HOLD` a swordsman or one of the militia breaks from his place for the
    nearest of the dead within 40 px of him (`ENGAGE_RANGE`) that he can walk straight to - not one in
    a river or over it (since 2026-11-29: he went round by the bridge after it) - fights it on his
    own, and walks back to his place once none is that near. A company with blades halts when the dead
    are 20 px from its middle and does not wheel about while they are within 40. Bowmen keep their
    places and shoot.
  - `GUARD` (a new company's order) - keep the ground round where it stands: the dead within
    500 px of it **as soldiers walk** (since 2026-11-29, the owner's: as the crow flies before -
    a company at a ford went round by a bridge far off after the dead on the far bank, and they
    crossed where it had stood). Ground over a river is as far as the way round by a bridge.
    **It waits for the dead on their way** (the owner, 2026-11-29: "they wait for enemies across
    rivvers and dont run stupidily away"; "can we calculate the enemies position based on when
    our soldiers will reach them"). Each of the dead coming is followed ahead along the way the
    dead go, timed at its pace (slower wading); the company goes to the point of that way inside
    its ground, on dry land, nearest its post, that it reaches before they do, and waits there
    facing them. **The lairs' dead out wandering, and the free bands, are not waited for** (since
    2026-12-06, the owner's: militia on guard in a new town went out to its edge, to the fields
    and the forest, after wanderers 800 px off that never come - "i want them to stay on the line
    i drew"): they keep to their own ground, never along the raids' way, so a guard meets one only
    where it is, inside its ground. **A company of bowmen alone keeps its ground its own way** (since 2026-11-30, the
    owner: "If bowmen garison is on gueard behind our wall, they will not path threw the gate ...
    they can move inside the wall, but should not move if it is not realy needed, if the enemy is
    pathing into there range then just hold where they stand"): its ground stops at the
    gatehouses - it never goes out through one, and behind a wall keeps inside it; with any of the
    dead within its bows' reach (90 px) it stands where it is and shoots, no step toward them
    (off its post only 40 px clear of the other companies, else it goes on to its place first);
    with one whose way comes within 76 px of it (`BOW_STAND`), it stands and lets them come; else
    it goes along its ground to the nearest place that has the nearest of the dead within 76 px,
    never within 40 px of another company, where it stands or is going (`COMPANY_ROOM`), nor
    one its way there passes another by within 40 px (since 2026-12-01) - so behind a wall it stays put while
    the dead are at the wall before it, and goes inside to those who come over. Its night watch's
    posts are kept on the camp's side of a wall, as a formation's places are. With swordsmen in
    it, a company keeps its ground as follows. **A way that runs through its post** (within 32
    px): it stands there and lets
    them come, its bows shooting all the way in. **A way that passes by** (say 250 px to the
    side): it goes to where that way comes nearest and cuts them off, then comes back. **The dead
    over a river** are met where they come out of the water on its side; **a way that never comes
    into its ground** is left alone. The dead already in the town, or at work on a building or
    one of the living in its ground, are gone to where they are. Close by - within a bow's reach
    - it fights those it can walk to about straight, not those in the water or over it (its bows
    shoot those). It does not go after the dead in the air: they outfly it, and its bows shoot
    them as they come. A company at home in its garrison turns out by the same rules round the
    garrison's door. Then back. Picked, a company on guard shows that reach as a gold
    ring round its post (since 2026-11-24; at a close zoom it lies beyond the screen). **A picked
    company's reach is shown in full** (since 2026-11-24, the owner: "the attack range and engage
    range of bowmen, just to have all the information"): a red ring round its bowmen for how far they
    shoot - 90 px from the ground, 112 up on a wall, 175 on a tower; round its formation when it
    stands formed up out of doors, else round its median bowman (since 2026-11-26, the owner; round
    their average before, which a straggler dragged off the company) - and the gold ring for the
    ground it goes out over against the dead: 500 px round its post on guard, 500 px round its
    garrison while it is in; none on hold (it fights only what comes within its own reach) or on
    attack (it goes after the dead anywhere). Its order menu says both in the rings' colours, as
    figures beside pictures on one line with its soldiers (since 2026-11-28: the people's picture and
    `10/10`, a bow and `90`, a sword and `500`; a line of words each before, now their tips): `SHOOTS
    90 PX`, and `ENGAGES 500 PX ROUND ITS POST`, `... ROUND ITS GARRISON`, `ENGAGES ONLY WHAT COMES IN
    REACH` or `ENGAGES ANYWHERE`.
  - `ATTACK` - out after the nearest of the dead anywhere on the map, then the next; while none
    are about it stands where it is, still on attack, and goes out after the next to come
    (since 2026-11-21, the owner's: before, with none left it was put on `HOLD` - so `ATTACK`
    pressed with none of the dead on the map turned to `HOLD` at once).
  - **Moving** (no button): with the company picked, right-click the map - it marches there and
    keeps its order there (an attack is called off: it holds there), facing the way it came.
    On the way it turns aside for none of the dead (since 2026-11-26, the owner's: raiders on
    guard rode on after flyers over a lake): its blades keep their places, striking only what
    comes within reach, its bows shoot in passing - stopping to (below); once there, its order
    again (`Company::marching`).
    **Bowmen stop to shoot** (since 2026-12-07, the owner's: "run stop shot, run stop shoot and so
    on"), in every order: a company of bowmen that would walk on with the dead within a bow's reach
    of its middle stands `BOW_HALT_TICKS` (20) for its bows to loose, then walks the rest of
    `SHOOT_TICKS` (30), reloading on the way, and stands again (`Game::halts_to_shoot`). A bowman on
    the ground walking - more than half a step that tick - does not shoot; shuffling in his place
    as the line turns is standing (`fight`). Up on a wall or a tower as before. Chasing a giant
    walking away, 15 bowmen loosed 447 arrows in 1,500 ticks against 450 shooting on the move.
    **With Ctrl held** (click or line; since 2026-12-04, the owner's) it fights what it meets on
    the way - the dead within a bow's reach (90 px) that it can walk straight to - and then goes on
    (`Company::sweeping`, `Command::Sweep`); onto a wall it only marches.
    **With Shift held** (a click; since 2026-12-04, the owner's) the point is added after where it is
    already sent: it passes each stop in turn (`Company::stops`, `Command::Then`). The way is drawn
    dotted, a flag on each stop, while it is picked. With Ctrl too it fights on the way; any other
    order drops the stops.
    **PATROL** in its order menu (since 2026-12-05) makes that way a round, back by where it
    stood when pressed, again and again, fighting what it meets (`Company::patrol`,
    `Command::Patrol`); a company not on its way is told to send it first. Any other order ends it.
    Shift held at the press or the let-go makes a stop, however the mouse moved (since 2026-12-05:
    before, a click that slid 6 world px was a line drawn, a new order, the stops dropped - as
    every Shift + right click did while WASD moved the view, the owner's find). A line is drawn
    out only by the mouse moving 6 world px across the screen, not by the view moving under it:
    a right click while the view pans is a click (since 2026-12-05; until then a short line).
    **Into the dark** (since 2026-12-05, the owner's: "never ever fail in the dark"): a point not
    yet explored is never refused, mountain or not (`Game::may_stand`). The company knows only the
    land explored: its way is found over it with the land unseen taken as open grass
    (`Game::wade_known`), and found anew as it sees more. A stop seen to be on ground no one stands
    on moves to the nearest that will do, up to `SCOUT_SNAP` (400 px) off - its flag stays where it
    was set till then (`keep_to_ground`). When no way is left that anyone knows of - a valley shut
    in by mountains, a stop deep in a mountain with no ground near - it stops where its way failed,
    its stops dropped, for the player to send it on (`halt_short`); while the land unseen may hold
    a way, it goes looking. Beyond a field's reach (`COMPANY_FIELD_MAX`, 2,400 px) its way is still
    found over the whole map, as before.
    **On the march it fights back** (since 2026-12-05): it turns aside for none of the dead and its
    blades keep their places, until one of its own is struck; then for `FIGHT_BACK_TICKS` (5 s)
    after each blow it fights as one sent with Ctrl, and goes on after (`Company::struck`). Its
    bows still shoot in passing. Only on a march ahead or aside: a move back never stops (below).
    **On its way at once** (since 2026-12-16, the owner: "When I move, I want it to move"): a
    move makes the company's way the same tick (it waited up to 10 ticks for it before), and its
    soldiers drop the ways they were on (they walked on along them up to a second).
    **A move back** (since 2026-12-16, the owner's: the fall back "feels stuttery"): sent more than
    120 degrees off the way it faces (`BACK_ANGLE`), a company keeps its ranks as they stand and
    the way it faces, there too - before, it turned to face the way it went, every place in the
    formation swapped sides and the front rank walked through the back before anyone left.
    Within `STEP_BACK` (200 px) it **steps back**, still facing the dead, at `STEP_BACK_PACE`
    (0.8) of its pace; further, its soldiers turn and walk, and face the dead again there
    (`war::Back`). Moving back it never stops to fight back, its blades never break off, and its
    bows do not halt to shoot.
    **FALL BACK** (since 2026-12-16, the owner's; Company of Heroes' retreat): **Alt with the right
    click**, or the `FALL BACK` plank in the order menu and then a right click (Esc puts it
    away; a desktop that takes Alt with the mouse for its windows leaves the plank). The picked
    companies break off and run there as they stand, their ranks kept, at `FALL_BACK_PACE` (1.2)
    of their pace, every soldier hurrying, and a blow at one misses `FALL_BACK_DODGE` (half) of
    the time (`Back::Run`, `Command::FallBack`); there they stand facing the way they faced.
    **Facing in a fight** (since 2026-12-16): a company faces the middle of the dead near it -
    those no more than half a bow's reach further than the nearest - and turns only when they are
    more than about 35 degrees off (`FACE_TURN`). It faced the nearest one before: a flanker
    turned the whole line, at times 90 degrees from the mass of them, and as the line wheeled its
    bowmen walked to their new places instead of shooting. **Bowmen shoot out of formation**
    (the owner: "Just make them attack, make them shoot. don't keep formation"): a bowman on the
    ground with arrows and one of the dead within a bow's reach stands where he is and shoots,
    while he is within `BOW_LOOSE` (48 px) of his place and his company is not on the march
    (`stands_to_shoot`).
    **Notices** (since 2026-12-05): a company struck out of the view - "1ST MILITIA UNDER ATTACK",
    again only after 30 s unstruck (a lair found was told of too, "A LAIR FOUND", till 2026-12-08:
    taken out, the owner's - "to low level"); a click on one takes the
    view there, and while it is up a red ring marks the place on the minimap, as for the dead's
    raid notice (`Session::war_notes`). As Age of Empires and StarCraft: told when attacked, not
    for every one of the dead seen.
    Or hold the right button and drag, Total War style: the line drawn is its new front. It
    marches to the line's middle and stands there as many across as the line is long (one
    every 5 px; bowmen rows a quarter wider), facing to the line's left - drawn left to right
    on the screen, it faces up. While a company is picked the right button draws lines rather
    than dragging the view (the middle button and the keys still move it).
  - **Several companies at once** (since 2026-11-26, the owner): hold the left button on the map
    and drag a box - every company with a soldier in it is picked (tower and ballista crews
    left out); Shift and a box, or Shift and a click on a company, adds to those picked; Ctrl
    and a click on a picked company drops it; a click on open ground lets them all go. The
    order menu then says how many companies and soldiers, and `HOLD`, `GUARD`, `ATTACK` and
    `DISBAND` go to all of them (an order pressed in when all are under it); `JOIN` and a click
    on a company puts all of them into that one. A right click moves them **as they stand**:
    each keeps where it was from the middle of them all, round the click (one whose own spot
    is water or a wall's face goes to the click itself). A right drag draws them out **along
    one line**: a place every 5 px, shared out by their sizes, each company on the stretch
    nearest where it is now so none crosses another, all facing the line's left. While the
    line is drawn **each soldier's spot shows** as a dot - white and gold company by company -
    where it will stand, pulled back onto its own side of a house or water as the soldiers
    will be (`Session::line_out`, `Game::spot_in_line`). They stand on those dots to the
    pixel, and close up a dot is two pixels, the middle of a soldier (since 2026-12-03; up to 2 px off
    before).
  - **Against an enemy army** (since 2026-12-02, the owner: "right click an enemy army and get
    the selected soldiers to attack that group"): with one company or several picked, a right
    click on one of the dead sends all of them against its army - the dead linked to the one
    clicked by gaps of 16 px or less (`ARMY_LINK`; 10 px on the first day; a raid's front stands
    8 px apart), not those further off (`Game::army_of`). Each company's flag stands on the one
    clicked and goes with it; when it falls, the flag moves to the nearest of the army within
    16 px of where it fell (a company without bows: the nearest not in the air). With none that
    near - the army down, or the rest drawn apart - the attack is over. On the way they fight whatever of the dead they meet within a
    bow's reach (90 px), then go on after the army, whatever their order - a company on hold or
    on a wall goes out too, down its stair. Once the attack is over they hold where they stand,
    their flag there, under their order (an attack is called off, as by a move). A move, a line drawn
    or an order pressed calls the attack off (`Company::hunt`, `Game::keep_hunt`). A right drag that
    starts on one of the dead still draws a line.
  - A move onto a built wall puts the company **up on the wall**. It marches to the foot of the
    nearest stairs to where the wall was clicked (on the same unbroken stretch of wall), and its
    soldiers climb them one after another, at half their pace - along the wall, from the flight's
    foot to its head - and walk along the walkway to their places. They stand in files 4 px apart along the walkway, centred on the clicked
    point: on the walkway behind the battlements, the front line in the two rows nearest them, bowmen
    in the two behind (a company of only swordsmen or only bowmen stands four deep). They hold there
    whatever the order: they never climb down to chase. `ATTACK` or a move elsewhere brings them down
    the nearest stair first. Refused on a length still going up, and where no stair reaches that
    stretch.
    - **Out of reach:** the dead below cannot strike a soldier up on the wall; one that has climbed it
      (*Stone wall*, above) strikes those within its reach as it crosses.
    - **Further:** a bowman up on a wall shoots 1.25 times as far (112 px).
    - **Out of arrows** they come down for more to a store close behind the wall while the way
      is clear, and go back up (*Refilling*, since 2026-12-02; before, they stood empty).
    - **Wall stairs** (`. 1`, 5 stone) are the way up, and the player sets every one (the
      owner, 2026-12-07: "let all stairs be placed by the player to give him max freedom"): a
      wall is laid with none. A flight of stone steps 14 px long lying along the wall's inner
      face, where the wall is clicked; `F` turns it to rise the other way. A gatehouse or a
      tower set over a flight takes it out. A wall with no stairs on a stretch cannot be manned
      there ([gameplay.md](gameplay.md), the building table). (Till 2026-12-07 a wall was laid
      with timber stairs of its own - one each side of a gatehouse, near each end, none 96 px
      from the next - and ramparts, 10 wood, added one where it had none; an older save keeps
      them, and they are climbed as they were.)
    - **Broken walkway:** only standing wall is walked - a gatehouse counts, a length going up or
      a broken section does not. A soldier whose place is beyond a gap comes down and goes up again
      by the company's stair. A soldier on a section that falls or is pulled down is on the ground
      where they stand. A company whose stretch of wall loses its last stair holds where it stands.
    - Each length of wall has its own stairs: soldiers do not walk from one length to a joined one
      along the top.
  - `DISBAND` - its soldiers go home and are villagers again, all their gear handed in (see
    *Dismissal*).
  - `JOIN` - then click another company: that company's soldiers join this one, which keeps its
    name, post and order and is raised to both sizes. Each soldier still lives in, and is armed
    from, their own garrison.
  - A company at home given `HOLD`, `GUARD` or `ATTACK` is called out to its garrison's rally
    point first; an attack sets out once they have met there.
- **The rally point** of a garrison is a flag the player puts on the map from its panel - or, with
  its card open, by a right click on the map (since 2026-11-26, the owner's; a right drag still moves
  the view, and with a building in hand a right click only puts it away): where its new companies
  meet, and where one at home is called out to.
  - **Camp** (`sim::camp`, [camps-plan.md](camps-plan.md)): soldiers never leave their company
    on their own; out at its post, the company makes camp at night.
    - **When:** from the evening (and through the night, for a company that gets there late), at
      its post, with none of the dead within 500 px of it - on `ATTACK`, none on the map at all.
    - **Where:** behind its line, 40 to 90 px back and up to 45 degrees to either side (on a wall,
      on its inside), never across a wall from its post; with nowhere there, the other ways round
      (since 2026-12-01: a company left facing into a walled town after a fight there pitched its
      camp beyond the wall, and walked out by the gatehouse to sleep among the dead). Of the places where it fits - off buildings, water, rock and old roads - the
      one with the fewest trees on and round it wins, then the nearest: a clearing near by beats
      the middle of a wood. Never in an animal farm's pen (since
      2026-11-21): no tent or fire inside a sheep or pig farm's pen, and its fence ring clear of every
      one, the farm built or still a site.
    - **What:** a tent for every 2 soldiers (every 4 before 2026-11-21). The fires stand in a
      honeycomb 54 px apart, a ring of up to 6 tents round each, 19 px out and facing it (far
      enough that no tent's door lies on the fire), and in each hollow amid three rings a tent
      more, looking out between two of them (the owner, 2026-11-21; before, the fires in a row).
      As few fires as hold the tents: the hollows are filled first and the rest shared out evenly
      over the rings. Beyond the fires the kitchen tent, and the wood pile beside it.
      The kitchen tent and wood pile go up first, the tents and fires after (since 2026-11-21: a
      tent pitched first in front of the kitchen tent's door left no room for one).
      One brought down - by the dead, or burnt - is pitched again (since 2026-12-05; till then the
      camp kept its number, and the next building put up anywhere was taken for it).
      - The **kitchen tent** is the camp's store: 60 of each food, 30 sheaves of arrows, 30 ale and 30
        hay, gathered from the other stores by carts and horse carts. Since 2026-11-20 it (and every
        garrison) keeps any kind of food soldiers eat - potatoes, grain and flour too - and is filled
        by its food altogether: under half full, it is brought a load of whatever kind the town's
        stores hold most of, from any store with some (before, a store had to hold three loads of one
        kind before it gave any, and companies starved beside a town's thinly spread food). Soldiers
        out there live on it - a meal a day (with no meal there, one from their own garrison's store,
        else from the nearest store in town that has one, else a market's stall, else a house's
        pantry: soldiers eat before households, 2026-11-21 - since 2026-11-19, after a raider company
        whose tent and stable the haulers left without food starved beside full stores; no drink since
        2026-11-20, when water starved whole companies beside full kitchen tents while villagers
        needed none), or they go hungry, and starve after four days. A bowman out, with a camp or
        without, runs for arrows once their quiver is empty to the nearest store holding some - the
        kitchen tent one among them (see *Refilling*; until 2026-12-02 the kitchen tent was the only
        place a bowman with a camp refilled, and one without went to their own garrison first, however
        far; on 2026-11-21, with nowhere to refill, half the bowmen on guard in a long game stood with
        empty quivers beside a town holding 160 arrows). A garrison's, a tower's or a camp's kit is
        its own soldiers' and is never hauled off to another soldiers' store but a camp's kitchen
        tent; the armory and arrow supply give to them all.
      - The **wood pile** keeps 10 wood (a hauler's load). Each fire burns one a night, lit when
        the soldiers turn in.
    - **Growing:** a company that has grown past its camp's tents (recruits still coming in)
      strikes it the next evening and pitches a bigger one.
    - **Pitching:** the soldiers pitch it themselves, piece by piece, the kitchen tent and wood
      pile first: a soldier walks to a piece, fells the trees on its ground first (40 ticks a
      tree), then pitches it (40 ticks), and carries the wood felled to the pile. No villager
      builders come and it costs nothing. While the pile is short of a night's wood, the first two
      of the roll fell trees near by and stack them on it.
    - **Night:** soldiers keep a longer day than villagers: they turn in 0.06 of a day after the
      villagers' evening, and are up 0.03 before their morning; and not before the camp is up.
      Then all but the watch sleep in the tents, out of sight. The watch: in a company of more
      than 16, one for each 8 soldiers (at least 4) in a ring round the camp, facing out - a post
      across a wall, a house or water from the camp at the last open ground before it (since
      2026-11-30: a watch behind the wall went out by the gatehouse to its post); in a
      smaller one, 2 by the fire. They are the last of the roll. When the dead come within 500
      px of the camp the sleepers wake.
    - **Striking:** a company does not move off its post while its tents stand. Moved, ordered
      to `ATTACK` or going out against the dead, its soldiers first strike the
      tents and put out the fires (20 ticks a piece). One who cannot get to a tent's spot (built
      over, say) strikes it from as near as they get, within 16 px (since 2026-11-19: one such
      tent kept a raider company from moving off its post for days while the dead stood just out
      of bow shot). The kitchen tent and wood pile are left standing with what they
      hold (since 2026-11-23, the owner's; before, emptied at once and taken down): for 6 days,
      while the camp rots, any company posted within 90 px of it moves back in - its tents and
      fires pitched again where they stood, the kitchen tent's food and arrows, the fence and
      watchtowers its own again - instead of pitching a new camp (only if the old camp has tents
      enough for it). While another company's camp stands, the haulers carry what the old one
      holds to that camp's kitchen tent or wood pile first (to the stores if none wants it)
      and take the old pieces down once empty; after the 6 days it all goes to the stores, and
      what it still holds when it has rotted is set down in the stores, over their room if need be (since 2026-11-24, gameplay.md "The count": before, what no store had room for was lost two days on). While it is kept it holds what it held: nothing is brought to it and no barn or yard gathering a good draws it from there - an errand that takes from any store with some (a market's, a workshop's) may still fetch a load (since 2026-12-06: before, a barn drew the meals out of an old kitchen tent and the haulers brought them straight back, to and fro for good).
    - **A camp that stays grows**, only for the look (nobody is stopped by it): on its third day
      a fence of stakes round it, with a gap toward the company's post; on its fifth a little
      watchtower of four posts and a platform at each watch post, where the watch stands at
      night; and two crates or barrels a day among the tents, up to 12. Left behind, these rot
      away over 6 days, each piece in its own time, and then the camp is gone. Only round a
      company of 20 soldiers or more (since 2026-12-06, the owner's: "if <20 soldiers then never
      build a perimitor just do tents and fire"; `CAMP_SMALL`, counted each day): a smaller one's
      camp stays its tents round a fire, its kitchen tent and wood pile.
  - **Getting to their place:** soldiers coming out of their garrison walk to the company by the
    way the villagers would go. A soldier whose way to their place is blocked - a house, its
    garden, their own garrison, a wall, a river - finds a way round it, near or far (since
    2026-11-22 an A* search, which finds a bridge or a gatehouse well off the straight way; before,
    one further off than about 64 px past their place was never found, and they stood at the bank
    for good), even from a corner the ways do not reach (a garden, a gap between two houses). A
    place in the formation that falls on a building, a garden or water is taken up on the
    company's own side of it, where the straight way out from the company's middle meets it: a
    company halted on a riverbank stands along the bank, none sent round by the bridge to the far
    side. Soldiers keep to the
    ground the villagers' ways cross: not houses, their gardens, fences, walls or water - bridges
    and gatehouses are open; one standing where a building has been put up steps off it. (Until
    2026-11-18 soldiers could be stuck for good against a house or in its kitchen garden, and
    could wade water.) A stream (water no more than 6 px across) they wade, at 30% of their
    pace, and a company marches through it rather than round by a bridge (since 2026-11-26);
    no place in a formation is taken up in it. A company marches by a way that reaches as far as it has to go (up to
    2,400 px; beyond that it goes straight on till it is in reach). Where the way round is longer
    than that way reaches - a river crossed only by a bridge far off - it goes by the way a
    soldier's search finds, in order; with no way over at all it halts on its own bank, its march
    over there and its order (guard, hold, attack) taken up again (since
    2026-11-26: before, its middle went on over the water, its soldiers strung out round by the
    bridge or left on the bank out of their places). **A company marches the straight way, not
    by the roads** (since 2026-12-16, the owner: "troops should prefer to take a straightest
    route ... better to follow expectation than optimization"): a road, a trail or a bridge is
    no cheaper to it than grass - it marches no faster on one - so it never goes round by a road
    through a wood the player barely sees. It still goes a little round a wood (dearer than
    grass), and a trail in a wood that lies on its way draws it in. Lone soldiers walking
    in town keep to the roads as villagers do. A company goes at 90% of the pace of
    its slowest (`COMPANY_PACE`; 80% till 2026-12-02, the owner's) - and keeps together (since
    2026-11-26, the owner's): while any soldier in sight is more than 16 px from their place it
    eases to 95% of that pace (`STRAGGLE_PACE`; 90% till 2026-12-02), and that soldier goes 20%
    faster than they otherwise would until they are back in it (`march_pace`, `Soldier::hurry`).
  - **Drill:** by day, while no dead are near and their company is at home, the first 16 soldiers
    drill in their garrison's yard, eight to a row (`DRILL_PLACES`).
  - **Spawn point:** set once from the war panel; every garrison built after takes it as its
    rally point.
- **War panel** (once the chamber of war's list; the building dropped 2026-11-26, the owner's): opened by the "WAR"
  line on the town screen. It shows the soldiers and those who can be spared, the spawn point,
  and every company, a row each, six to a page (`MORE` turns the page): its name, how many it
  has of its size, and its order - or at home, or turned out. A click on a company's name takes
  the view to it (or to its garrison, if it is at home) and picks it out, for its order menu;
  `HIRING` on one short of its size, taking recruits by itself (a `REHIRE` button until
  2026-11-24); `DISBAND` asks, and a second click disbands it. The panel is not needed to hire or to
  give orders - only to find and keep the companies. A table, figures at the right; drag it by
  any part that is not a button.
- **War stats** at the top of the war panel: the next raid - its day, how many days off, and
  the side it comes from (the east, then the south or north, then any side) - or that one is
  due today; what is on the map (the dead, our soldiers out, companies out); the soldiers under
  arms by kind; and so far, on two rows: raids and the dead slain; soldiers fallen, villagers
  killed, buildings burnt, and buildings and wall sections giants smashed. Since 2026-11-23 they
  are lines of pictures with their figures, each picture's words in a tip on hover
  (`icon-cards-plan.md`): a sword (soldiers), people (who can be spared), a flag (ours out /
  companies out), a skull (the dead on the map); a horn with the days and the side short ("14D -
  E"), a skull (raids so far), a green cross (the dead slain); each arm's weapon with its count;
  a shield (fallen), people (killed), a flame (burnt), a broken roof (smashed).
- **War map:** on from the start of a game, new or loaded (since 2026-11-26, the owner's; off
  before). `T` (`M` until 2026-11-23), `MAP` on the war panel, or its button under the settings'
  gear at the top right - the crossed swords, darkened while it is off - turns it on and off.
  Over the picture as it is (until 2026-11-23 it was greyed toward a narrow middle band; the
  owner wanted only the colours over the map) our garrisons and towers are blue squares, our soldiers out of doors blue
  dots, and the dead red dots, each ringed dark (a crowd reads as one patch of colour). For
  following a fight zoomed out. Since 2026-11-19 it also marks what wants the commander's hand,
  each with a small sign ringed dark: a wall section or gatehouse knocked down and not yet raised
  again (an orange cross, on the wall); a garrison raising soldiers without the kit for the next one
  anywhere its recruits fetch it - its own store, an armory or another store, a smith's shelf, less
  what recruits on their way have claimed (`Game::kit_to_hand`; till 2026-12-05 its own store only,
  and the hire panel the same: both red beside a full armory) - (a yellow shield); a garrison with soldiers and no food in store (a yellow bowl); a tower under half
  its arrows, or a ballista or another engine under half of what it shoots (a yellow arrow). Several
  at one building stand side by side above it. The war panel counts them, each by the sign the war map
  draws (`render::war_alerts`): breaches, no kit, no food, low arrows. And since 2026-11-27 (the
  owner's) it marks where the next wave will rise with a skull on an amber plate (a loss's is red): on
  the spot on the map's edge while that is in view - out of view it is not shown (pinned to the view's
  edge, toward it, till later that day; the owner: "dont have it connected to the side of the screen
  if it is not visible") - and on the minimap. Pointed at, it tells the wave's day and side. One skull
  for each place the wave rises at (`Game::next_wave_spots`): one, or several from 200 strong, its
  crowd spread along the edge round each.
- **Dismissal:** only the player dismisses soldiers, by disbanding a company (`DISBAND`) - or with their
  garrison or tower gone, pulled down or lost to the dead: they are villagers again where they stand, their
  kit in the town's stores (since 2026-12-04; gone with the building before). A disbanded company's
  soldiers walk home and are let go there: villagers again, at the age they were, coming out of
  the door. From beyond the reach of their garrison's way-finding (some 576 px round it) they go
  by way of the town hall on its map-wide field, round mountains and water (since 2026-12-01, the
  owner: "disbanded troops walks over mountins to go hom"; before, straight to the door, over
  anything) - as do soldiers on their way to kit or to a store for arrows (`Game::route_to`). All their gear is handed in (since 2026-11-21, the owner's; before, only the weapons,
  and those lost when the store was full): the weapons, the armour worn and the arrows left in
  the quiver (by the sheaf of 20) - but a bowman keeps the bow, and 10 of the arrows, the
  iron-headed first (since 2026-12-03, the owner's). It goes into the garrison's store; what that has no room for
  into the nearest armory (arrows an arrow supply) with room; and what none has room for into the
  garrison all the same, over its room - an accepted overflow rather than gear lost.
- **How many:** a company is up to 60 strong (`GARRISON_SIZE`), and a garrison raises as many as the
  player likes. A tower's or an engine's crew is no more than its places (THE GARRISON IS FULL).
- **Upkeep:** soldiers eat like villagers, use up arrows and kit, and keep the haulers busy.
- **Kit:**
  - A bowman: a bow and up to 60 arrows, refilled at the garrison - and since 2026-11-26 (the
    owner) a sword, no shield, as soon as their garrison or a store has one: the
    garrison keeps swords too, each bowman is handed one a day at a time, and the weaponsmith
    counts a sword for every bowman without. With one of the dead within a sword's reach - one
    climbed up onto the wall beside them, or come up to them on the ground - a bowman with a
    sword holds his place and strikes it (three blows to put a skeleton down, as a swordsman's;
    two till 2026-12-01),
    shooting none; further off he shoots as before. He does not break from his place to chase.
  - A swordsman: a sword and a shield. One of the militia: a wooden spear and a wooden shield.
  - Armour if any is in store: bowmen prefer leather, swordsmen iron; the militia wear leather
    only. Iron protects more than leather.
  - **Bettering it** (since 2026-11-22): every 1,800 ticks each soldier - at home, out with a
    company, or a tower's or ballista's crew - looks for better kit within 240 px of where they
    stand: in their garrison, an armory, an arrow supply or their camp's kitchen tent (never
    another garrison's store). Better is armour for one with none, iron for the leather of a
    swordsman, a bowman's missing sword, and iron-headed arrows for the
    wooden ones in a quiver. They walk over, change, hand in what they changed (the leather, the
    wooden arrows) at that store, and go back to their place. Those inside their garrison take
    from its store at once. Nobody goes while any of the dead are within 500 px, and one already
    on the way turns back when they come. Soldiers up on a wall, at camp work, or at drill
    (till it is over) wait.
- **In formation:** a company's front line - swordsmen, militia - stands in ranks of
  10, 5 px apart; the bowmen in rows of 12 behind it.
  - Called out of its garrison, it musters before it sets out after the dead: till all are in their
    places, or 30 seconds - not waiting for those away for arrows or their kit. Out already, half of
    it at least within 40 px of their places, it does as it is told at once (both since 2026-12-04,
    the owner's; it mustered at every order, and one bowman off for arrows held it up for the 30
    seconds).
  - **Groups** (since 2026-12-04, the owner's): `5` to `9` pick the companies kept in a group, and
    pressed again take the view to them; with Ctrl (or Shift: a browser keeps Ctrl and a digit for
    its tabs) they keep those picked in it. A company is in one group at most (`Company::group`,
    saved).
  - **What a fight shows** (since 2026-12-04, the owner's): whoever is struck is knocked back a pixel
    with a spark on them for `HURT_TICKS` (5) - red on a soldier, gold on one of the dead. A bar over a
    company picked or fighting (within the last 5 seconds) says how much of its full strength it has
    (`Game::company_strength`): the blows its soldiers can still take, those fallen and not replaced
    counted in. It hangs over the middle of the company's body - those within 80 px of its middle soldier - whoever has gone off for a meal or arrows (since 2026-12-06: over the middle of them all before, it hung far off a company with a few away). It stays down after a fight till its wounds heal: a soldier fed at midnight and
    resting - in the garrison, or asleep in a camp tent; not on watch - loses a wound a night (since
    2026-12-05, [genre-comparison.md](genre-comparison.md), item 4; they never healed before).
  - In the field the front line of swords and shields holds; the bowmen stand behind it and
    shoot over it. It halts with the dead 20 px from its middle, or, all militia, at 10 px, or, all
    bowmen, at 63 px (on guard these stand where the dead come into reach).
- **Town guards** (the town hall's watch, 1 per 25 people) never join the companies. They carry
  swords. They man the towers and take up bows there.
- **Villagers with bows** (since 2026-11-23, the owner's):
  - Every grown villager of the town (not a traveller, not the town's guard) fetches a bow of their
    own - from a store that keeps arms (the armory) or straight off the arrowsmith's shelf, never
    from a garrison's - and keeps it; and 10 arrows, iron-headed while there are any. A sheaf is
    20: half of it is left at that store for the next. Arrows are fetched again once all are shot.
    One with ten wooden arrows changes them for iron-headed at any store they come by that has
    them, and leaves the wooden ones there (since 2026-12-03, the owner's).
  - **Soldiers first:** a villager takes a bow only while the town holds more than the garrisons'
    reserve of bows wants - and the town hall's, ten for a company of its bowmen while it has places
    free (since 2026-12-07) - (and those recruits are on their way to fetch). The arrowsmith makes bows
    for the villagers once the garrisons' bows are all there: every other batch while the
    garrisons still want arrows (a large aim, seldom met), and all its time once they want
    nothing; and arrows to refill each villager's quiver once, over what the garrisons want.
  - **Fighting:** one of the dead within bow range (90 px), a villager with arrows stands and
    shoots, an arrow every 50 ticks, as a bowman does, till it is down, out of range, or the arrows
    are gone - or till one of the dead comes within 24 px (`VILLAGER_RUN`, since 2026-11-23, the
    owner's: before, they shot on till struck down). Then they go on as any villager: with the dead
    near, a run for shelter; they do not stand to shoot again with one that close. Not from indoors or
    the bucket line.
  - Drawn with the bow in hand while walking or standing about, drawn back while shooting. The
    villager's note lists the bow and the arrows of each kind under CARRIES; shooting, "SHOOTING AT THE DEAD".
  - In a 40-day town of the villagers' own (`--scenario settle`), the garrisons' bows were met
    about day 28; 11 villagers had bows on day 30, 58 on day 40.

## The dead

- **Skeletons** come in raids, far out in the forest - from the east the first two raids,
  then from the south or the north for two more, and only then from any side. So the first
  defences can be planned toward the east. On a walled map (since 2026-11-23, *Map layouts* in
  [gameplay.md](gameplay.md)) they come by its ways in: in the valley from the east, every
  raid, and never from the west (a rule of the map, 2026-11-23: the town holds the valley for
  the safe land behind it); through the passes by the eastmost for the first two raids, the next for two more, then
  any of them. **Anywhere across a way, and a valley's gorges as its mouth** (since 2026-12-01,
  the owner: "make the spawn location random and not fixed on the east side, this will make
  the enemy attack different parts of the wall"): in the valley the first two raids come by the
  mouth and the next two by a side gorge, the whole wave; from the fifth each way in is as
  likely to lead as the others - a gorge carries a whole wave as often as the mouth - and
  a wave rises at a spot of its own anywhere across the way's opening, by the dice, not at one
  spot for every wave. On the owner's valley (the mouth's spot was the same for every wave, and
  every path from it went through his wall at one point): of the next 30 waves half through
  the wall, a quarter round the south of the rock island beside it, a quarter up the far south
  corridor. Since 2026-12-03 one gorge more comes in through the north or the south edge, at the
  map's east end. Where the war map's skull stands is still where it rises.
  **A stretch of the town of its own** (since 2026-12-01, the owner: "spread them out against
  the wall, pick parts that is not fastest to walk by, but are possible to attack. that the
  attack path does not make sense, makes it behave better"). On a walled map each body of a
  raid picks a spot on its halt's line by its dice - anywhere the dead can stand, out of
  bowshot, up to 800 px along the town from where its way meets that line (clear of the rock's
  and water's margin where there is such) - and walks along the town to it over the 320 px of
  ground outside that line, each at the distance out it is, then gathers there and storms from
  there at the horn: so it may strike the north end of a wall though the south end lies
  nearer. Only those come to its spot count as gathered. On the owner's valley the raids that
  had all halted at one of two places came to stretches up to 900 px apart; on a valley of
  4,096 px four raids of 120 picked spots 640 px apart and stood, 116 to 118 of each, within
  150 px of their own at the horn. On open land, where each raid comes from a side of its
  own, a raid stands before the town as one drop where its way meets it, as before. Come to
  its spot, a raid goes straight in to its line there, whatever way the land leads it (since
  2026-12-02: in the owner's save a raid whose spot lay by a spur of rock, where the dead's
  way runs along the line to keep off the rock, stood 80 px short of the line for good,
  stepping to and fro, and never stormed; now it halts and storms within 500 ticks).
- **They come spread out** (since 2026-11-23, the owner: so the player sees how many are
  coming). Each of the dead is pushed away from every other within 8 px (16 from a giant; 12 and 24 until
  2026-11-24, when the owner had them come a little closer together),
  the nearer the harder - on the move mostly aside, so a raid comes on as a wide crowd, not in
  single file, and round what it attacks they stand apart. (Since 2026-11-29 a giant gives way
  to giants alone; the others step aside out of a walking giant's way, not on before it; and
  none is pushed off its way onto ground with no way on.) They keep to no road and go round no
  wood: every open cell costs them alike, so they come the straight way, over fields and
  through forest - but clear of rock and water (since 2026-11-29): the ground within three
  cells (12 px) of a mountain and a cell (4 px) of a shore or a stream's bank costs them
  more, the nearer the more, so their way passes a crag some 20 px out and no longer runs
  along its face or down a river's bank; a stream is crossed straight over. A narrow pass
  is still taken. Their steps wear the ground twice as hard as a villager's: the way the raids
  come by widens, turns to dirt and, worn far enough, loses its trees; it fades as any path.
- The first raid comes in mid-autumn of the first year, then **the first five 6 days apart
  (Y1 Fall5, Y1 Winter3, Y2 Spring1, Spring7, Summer5), two more 4 days apart (Fall1, Fall5),
  and every other day after them** (since 2026-11-27, the owner: "the first 5 waves have 6 day
  between them", the rest 4 days later than before; `RAIDS_SLOW`, `RAIDS_FOUR`,
  `RAID_DAYS_MID2`. From 2026-11-26 the first three came 6 days apart, then every 4 days from
  Y2 and every other day from mid Y2: "from mid year 2 I want a wave every other day"). **A wave is never smaller than the last**, all kinds counted: what is short comes
  as skeletons (`Game::last_wave`, the owner, 2026-11-26). Before these, the first year's pace: (since
  2026-11-26, the owner: "make the first enemy appear as now, but make the rest of the game slow";
  `RAID_DAYS`, `RAID_DAYS_LATER`, `RAID_DAYS_YEAR2`. From 2026-11-25 the second came 3 days after the
  first, then one every 2 days, and from the second year one every day.) A raid rises at dawn, one a
  day at the most: a game saved before then, behind these days, has one each dawn till it has caught
  up.
- **The main army by a fixed table** (since 2026-12-02, the owner: "By the last wave of year 2
  we want 150 skeleton to attack. we dont need to scale army by population, a fixed wave size if
  preferable. first attack can be 20 skeletons"; [main-army-and-raids-plan.md](main-army-and-raids-plan.md)):
  a wave's plain skeletons go by its number alone, whatever the town - 20 at the first, 150 at
  the twelfth, the last of Y2, each about 20% more than the last (`MAIN_FIRST`, `MAIN_Y2_LAST`,
  `MAIN_Y2_WAVE`), and on at 20% a wave without end (some 2,700 by the end of Y3; the owner's
  choice): 20, 24, 29, 35, 42, 50, 60, 72, 87, 104, 125, 150, 180. The armoured come on top of
  them (a share *of* them before), and the other kinds on top as before.
- **Raiding parties** (since 2026-12-02, the owner: "smaller raiding parties, forcing the player
  to keep his army up more of the time, raids can start after the second wave, can occure while
  the current main army is attacking"): from the day after the main army's second wave, a party
  rises on about every other day (`PARTY_CHANCE` 0.5, by the day's dice, the same for a map every
  time), at an hour of its own, on a main army's day too. It is 15% of the last wave's plain
  skeletons and 15% more times a roll of 0 to 1 (`PARTY_SHARE`; 4 to 7 after the second wave, 23
  to 45 after Y2's last), with the armoured on top by the main army's share; no other kinds. **No
  warning** (the owner's): no horn, no mark, no countdown. It goes for **the least defended**
  building (`Game::least_defended`): of those that burn, the one farthest from every company (at
  its post, else at its garrison) and every tower of any kind, those outside the works first; it
  rises on the map's edge most in line with it (on a walled map by the way in nearest it) and
  comes in with no muster or halt, on the dead's way, then straight for it from 300 px
  (`PARTY_NEAR`). Once that is alight it goes for the next least defended from where it stands,
  the nearer the better (`PARTY_DRIFT`). It fights soldiers that come at it, as all the dead do.
- **The fog of war** (since 2026-12-04, the owner's; [fog-plan.md](fog-plan.md)): the dead are seen only
  near the town's own, and land nobody has seen is black and not built on. A red-plated skull marks the main army in it, nothing a raiding party, and a lair
  is known once seen.
- **Lairs** (since 2026-12-03, the owner: "make the world spawn with groups of enemies already on
  it, they will not move or attack unprovoked"; [lairs-plan.md](lairs-plan.md), pictures in
  [lairs/](lairs/README.md)): a new map has groups of the dead asleep on it, 800 px and more
  from the start, 200 px and more from an old road, none west of a valley's start. The ore's guards
  and the camps lie within 25% of the side from the edge on the smallest map, 28% on the normal and
  40% on the largest (`LAIR_BAND`).
  - **On ore:** 10 skeletons on stone and 15 on coal (every other node of each is free), 15 and a
    giant on iron, 20 and two giants on sulphur, 20 and three on crystal. One lair to 250 px.
  - **The home hills** (wherever they lie, near a road or west of a valley's start too): 20 and two
    giants on the sulphur, 20 and three on the crystal (the owner, the same day). The stone, coal
    and iron are free (the iron's 8 skeletons went on 2026-12-05: it lies in the safe circle).
  - **Camps** in clearings: a necromancer, 20 to 40 skeletons and 2 to 6 hounds, the more the
    nearer the edge; 3 on the smallest map, 5 on the normal, 21 on the largest.
  - **Summoner camps** (since 2026-12-07, the owner: "we want a marker for these summoner camps so
    that they can be detected, at leat in the first version. like 3 necomancers summons skeletons,
    maybe a giant, when a mass have spannwed they wave into toward town"; as recommended;
    [danger-plan.md](danger-plan.md)): one to ten squares of 1024 px of map, at least one - 1, 2 and
    6 on the three sizes (`SUMMONER_AREA`) - in clearings in the band as the camps, 250 px and more
    from the ore: three necromancers (`SUMMONERS`) and a guard of 10 skeletons (`SUMMON_GUARD`).
    **Known from the start**: on the minimap a skull on a green plate, and in the field a pulsing
    green ring round the camp and its necromancers' staff lights, over the fog. From the main army's
    first wave they **summon**: a mass of half the last wave's plain skeletons (`SUMMON_SHARE`; 10
    at the least, `SUMMON_LEAST`; 10 after the first wave, 75 after Y2's last), and from Y2 a giant
    with it, gathered in 3 days by all three (`SUMMON_DAYS`) - each fallen necromancer makes it a
    third slower - one at a time beside a necromancer, standing asleep with the camp. At its mass
    the mass **marches**, a raiding party (`Game::parties`) for the town's building nearest the
    camp that will burn: the dead's way, the same every time but for what the walls change, then
    straight for it from 300 px, and on to the least defended once it is alight. The guard and the
    necromancers stay home: a camp just emptied is the time to strike it. A camp wakes and fights
    as a lair does, but sends nobody wandering and hears no noise. **Cleared once its three
    necromancers have fallen**, whoever of it is left (those a free band from then on), its stack
    a camp's.
  - **Small groups all over the map** (`LAIR_SCATTER`, since 2026-12-04, the owner: "enemies
    scattered across the map in clusters, avoid around the player"): 2 to 15 skeletons (5 to 15 and
    1.5 to 1024 x 1024 px till 2026-12-05; 2.5 since), the more the farther from the start, in the
    woods too. As the others: none within 800 px of the start, by an old road or west of a valley's
    start; and none within 250 px of any ore.
  - **The safe circle** (since 2026-12-05, the owner: "in the resource circle the player starts in
    I want it safe. if they clean an area it stays safe"): no enemy of the map's own comes within
    700 px of the start (`SAFE_START`) - the home hills' stone, coal and iron - and none out
    wandering goes for anyone in it (`Game::safe_from`; a blank map has none). A lair the player's
    soldiers wake fights them wherever they stand. The raids still come.
  - **Wanderers** (the same day: "random stranglers across the map, enemies everywhere"): of each
    lair 15% by day and 40% by night are out (`ROAM_DAY`, `ROAM_NIGHT`; skeletons and hounds,
    rounded up), wandering within 400 px of it to a new spot each minute (`ROAM_RANGE`,
    `ROAM_TICKS`), never nearer the start than 850 px (`ROAM_MARGIN`). They go for the soldiers and
    villagers they see within 160 px - never a newcomer on the way in or a guest (the owner: "the
    imigrants should stay safe"; `Npc::newcomer`) - up to 300 px from where they make for, then go
    on; buildings they leave to the raids. Called in at dawn, the extra go home and sleep. They are
    no war (`Game::raiders`). Lairs still wake whole with a soldier near.
  - **Free bands** (the same day: "free floating enemies in between areas"): 3 to 1024 x 1024 px
    (`BANDS`), 1 to 3 skeletons each, 250 px and more from the lairs and the ore, off the old roads,
    850 px and more from the start, always out, wandering within 300 px of where they began
    (`BAND_RANGE`). No lair to the player: not marked, no notice, nothing left when they fall
    (`Lair::band`).
  - **Cleared when none are left at home** (the owner, 2026-12-06: an iron seam stayed held,
    nothing on it, by its lair's one wanderer 380 px off): a lair whose sleepers and those awake
    on its ground have all fallen is cleared at once - its goods left in a stack, its ground free
    to build on. **The haulers fetch the stack only once it is clear** (since 2026-12-08, the
    owner: "let the player clear before looting, always"): while any of the dead are within 220 px
    of it or of the way to it from the town hall (`STACK_SAFE`), or a lair's sleepers within 120
    (`LAIR_SHY`), it waits - a lair's wanderers still about, another lair by it or by the way
    home (`Game::stack_safe`, looked at every 20 ticks and at once for a new stack); any stack,
    a building's pulled down in town too - and those of it still out wandering are a free band from then on, round where
    it lay, till they fall. A lair never sends its last one out (one alone stays at home).
  - **None come anew:** a lair or band cleared, no more come of it, so cleared land stays clear
    (but for wanderers of a lair near it, and its own still out). The summoner camps' are the
    dead that do (since 2026-12-07).
  - **Noise** (since 2026-12-07, the owner: "do 1" of the dangers offered, as recommended - noise is
    provocation; [danger-plan.md](danger-plan.md)): within 300 px of a lair (`NOISE_REACH`), each
    villager felling, chopping up a felled tree or at a mine's or quarry's face adds 1 to its unrest
    every 20 ticks (`NOISE_WORK`), each shot heard there 5 (`NOISE_SHOT`: a cannon, a mortar, a shell
    or powder bursting, a crystal mine's blast); a quiet look cools it by a quarter (`NOISE_COOL`).
    At 60 (`NOISE_WAKE`: one woodcutter at it for four hours, a dozen shots) the whole lair wakes,
    **riled**: it goes for the building of the noise nearest it (for a shot, the building nearest
    where it was heard) - the living within 300 px of that, then the building, which it sets alight
    and tears at - and once that is alight or gone, goes home and sleeps. Noise made in the safe
    circle, or for a building in it, is not heard. Free bands hear nothing. A crowd is loud: twenty
    felling at once wake a lair within a minute. A lair is riled only onto a building that stands
    finished and is not alight (since 2026-12-16): riled at a site or at what burned already, it was
    called off at the next look and riled again, and went to and fro at the edge of the woods; till
    there is such a building, the unrest waits.
  - **A lair's giants hold their ground** (since 2026-12-16, the owner: "we don't want giants to
    move away from points that they are guarding like mines ... Not just a villager just shopping
    wood. Only the foot soldiers should attack those people"): noise wakes them with the rest, but
    they stay at the lair's middle while its skeletons, hounds and necromancer go; awake, a giant of
    a lair goes for soldiers alone, never a villager. Soldiers within 100 px bring it out as before.
  - **Asleep** they stand still, are no war, and let villagers by. Towers and bows do not shoot at
    them. A soldier within 100 px of any of them wakes the whole lair. It goes for anyone within 300
    px of it (its giants for soldiers alone, since 2026-12-16), then home to sleep; it never comes on to the town. Its necromancer raises the fallen
    where they lie.
  - **Nothing is built within 80 px** of a lair (THE DEAD HOLD THIS GROUND), by the player or the
    villagers, and no newcomers camp there. A free band holds no ground (since 2026-12-06: till
    then the 80 px round where one began were held, with nothing to show why).
  - **Hunters and foragers keep 120 px off** (`LAIR_SHY`, the owner, the same day), out and back: a
    spot in the woods whose way leads nearer is passed over. A hut that stands nearer itself works
    the woods no nearer than it stands. Other villagers walk by.
  - **Cleared, it is gone for good** and leaves a stack of food, wood and iron: two food and two
    wood for each of the dead, an ingot for every four and five for each giant - a camp's twice that.
  - A game saved before has none.
- **The giants and necromancers go by the year** (since 2026-11-25; from the spring of Y3 since
  2026-11-26, the owner: "spring year 3 is the point we want the war to start scaling"; twice the
  giants since 2026-11-30, the owner: "double the amount of giants in every wave"): the year says how
  many stand on the field, and each raid brings what is short of it (`Game::giants_wanted`,
  `Game::necros_in`). The years are the game's own: Y1 the year the town is founded.

  | | Y2's summer | Start of Y3 | Mid Y3 | Start of Y4 | Mid Y4 |
  |---|---|---|---|---|---|
  | Giants on the field (`GIANTS_MID_Y2`, `GIANTS_A_YEAR`) | 1 | 3 | 8 | 25 | 80 |
  | Necromancers on the field (`NECROS_YEAR`, `NECROS_A_YEAR`) | none | none | 2 | 4 | 6 |

  The kinds that come raid by raid - the armoured, hounds, crows, the bloated - are counted from Y2 on
  at a raid every six days (`Game::kinds_wave`), though more come: "the tenth raid" of the armoured
  below is so a raid in Y3's summer, the twelfth of the bloated one in its autumn.
- **The first wave later** (since 2026-11-28, the owner: "changing the grace period before the
  first attack by moving it back. default = 0, next is +6days and last is +12 days"): the new
  game page's FIRST WAVE, DEFAULT, +6 DAYS or +12 DAYS (`config::WAVE_LATER`, `Game::wave_later`).
  All the dead do comes that many days later - every wave's day (`first_raid`), and their growth
  by the years with them (`years_in` counts the dead's years that many days behind, so the
  giants, necromancers and crows come later too), and the villagers' towers (from 0.75
  of the dead's first year): the same game, the dead's clock started later. On +6 the first wave
  comes on Y1 winter 3, on +12 on Y2 spring 1. A save from before plays as DEFAULT.
- They walk slowly toward the town and turn on whatever they meet on the way:
  - One blow kills an ordinary villager.
  - Soldiers take several, fewer with armour.
  - A house they strike catches fire and burns slowly down.
- **The tide** (since 2026-11-29, the owner: "swarm the walls like a flow of water ... a
  stupid charge against the walls, like a mindless horde ... engage the entire defense system
  at the same time like a tidal wave"; [horde-plan.md](horde-plan.md)). Till then every one of
  the dead walked to one spot, the town hall's door, by the cheapest way - through a gatehouse
  if there was one: a raid of 300 met a sealed wall on a sixth of its face, and with a gate went
  through it in one file. Now the whole town is what they come for, and they come at it
  straight:
  - **The town** is the ground behind its walls, and before them the ground about its
    buildings' doors (within 48 px, neighbours no more than 128 px apart joined, so a row of
    houses has one even edge). Each of the dead goes straight for the nearest of it.
  - **A wall that shuts the town off is a dam**: before it each goes straight at the nearest
    of its face and climbs it there - the whole face at once, as broad as the raid is. The dead
    come to its foot count the wall as 256 px of walking: one **goes round to a hole** in it -
    a section down, or never built - that is no further out of its way than that, and the rest
    go over where they stand. A section knocked out in the middle of an assault so draws those
    near it, in a stream through the gap, while the wall is still climbed along its length.
  - **A gatehouse is one more stretch of the wall** (the owner): it draws nobody from afar.
    Those who come to its passage cannot climb it and strike it till it falls; then it is a hole.
  - **A wall that shuts nothing off** - one side of a town walled, the rest open - is climbed
    by those it lies before, where their straight way to the town crosses it, and passed by
    the rest (the owner: "if there is a straight line to town, enemies should not go out of
    their way to hit it, part of the horde yes, but not all"). Nobody walks round its end to
    get in behind it, nor along it to climb it: of a raid 630 px broad against 320 px of wall
    before a town 960 px broad, 109 went over the wall and 191 past it.
  - **Whom they go for** lies on their own side of the works: from before a wall one of the
    dead is not drawn to a villager or a house behind it, nor from behind it to one outside.
    (Up on the wall it fights the soldiers on it, as before. A hound runs at whom it scents
    all the same, and along the wall.) **A soldier in sight goes before a villager** (the
    owner: villagers and buildings "if no real threat to them are close"; till then the
    nearest of either).
  - **No skeleton harms a tower** (since 2026-11-30, the owner: "make sure that skeletons dont
    attack tower, make sure the only attack wals and climbns them"): a tower, a ballista or a
    cannon tower is not one of the town's doors the dead come for, and none tears at one,
    before a wall, on it or inside it - they go for the wall and climb it. Only a giant clubs
    it. (From 2026-11-29 a tower or a ballista was as good a prize as a house, the owner: "a
    wall and soldiers should not really differ, if a wall then that is a good target" - gone
    for and set alight, then torn at once of stone; earlier on 2026-11-30 not from before a
    wall.)
  - **A slight pull toward the soldiers** (the owner: "aim for large concentrations of
    military might", but "just a slight pull"): on its charge each of the dead bends a little
    toward where the town's soldiers stand thickest within some 250 px - those out of doors or
    up on the works, and the villagers up on the towers - by up to a seventh of its step
    (`DEAD_DRAWN`). With forty swordsmen up on one stretch of a wall, 113 of 300 came to that
    stretch and 92 to the one as far the other side of the middle, the whole face still taken.
    (With bowmen there, fewer reach it: they walk into the arrows.)
  - **Giants** come up with the wave, each to its own stretch of the wall - spread along the
    whole front - and club that: several breaches along a wall, not one. The skeletons step out
    of a walking giant's way, and no longer crowd before it.
  - Measured (the `assault` scenario, [horde-plan.md](horde-plan.md)): 300 against a sealed
    wall 640 px long cover all of it (15% before), nine in ten at the wall within 93 ticks of
    the first (483); with a gatehouse 1,000 cover all of it, 141 of them before the gate (a
    third to half of those at the wall before).
- **Hounds** (since 2026-11-19, [enemies-plan.md](enemies-plan.md)) come with every raid from
  the second on: 2 of them, one more every second raid, up to 8. Since 2026-12-01 (the owner's:
  "make the enemy hounds follow the skeletons, make them hunt around the army it follows"; till
  then they ran on ahead of it) they keep with the raid they rose with - its body, where a wave
  comes in several - hunting about it: each runs to a spot 40 to 100 px from the middle of the
  raid's walkers, another every 90 ticks, and stands there scenting outward; the living it scents
  it runs down only within 120 px of that middle (`HOUND_RING`, `HOUND_SNIFF`, `HOUND_LEASH`).
  They keep with it on the march, halted before the town and once it has stormed in, wherever
  its walkers are. A hound more than 360 px from its raid (`HOUND_LOST`: held at a wall) goes on
  by the dead's way, and once every walker of its raid has fallen it runs free, as below. They run at 1.6 px a tick -
  faster than a villager on open ground or in the woods, slower than one on a worn path - and
  scent the living out in the open from 120 px (a skeleton sees 48). A bite every 40 ticks kills
  a villager or wounds a soldier once; one blow or arrow fells a hound. They burn nothing and
  cannot climb a wall: at one they run along it, one way for a while and then the other, nosing
  for a way in, so bowmen on the wall deal with them. In the town with nobody in sight a hound roams:
  on to another building within 400 px every 600 ticks (since 2026-11-24; before, it went to the
  nearest building that would burn, burnt nothing and stood there - nine days on a fire brigade in one
  game, the eight hiding inside starving).
- **Carrion crows** (since 2026-11-19) come with every raid from the fifth on: a flock of 6, one
  more every second raid, up to 20 - but none before the third year (since 2026-11-27, the
  owner: "we also dont want any crows until year 3"; the summer of the second year from
  2026-11-26; the first flock is as big as the raids so far make it). They fly straight over anything - walls, ditches, water,
  buildings - at 1.2 px a tick, a few pixels up (their shadows on the ground), and peck at the
  living out of doors they see within 100 px, soldiers up on the walls too: a peck every 90
  ticks kills a villager or wounds a soldier once. **They gravitate to grouped soldiers**
  (since 2026-11-27, the owner: "to make them feel fair" - they fly into the bows): in sight, a
  soldier counts as near as its distance over 1 + the soldiers about it (in the 32 px cells
  round its own, `CROW_GROUP`), so a company 60 px off goes before a lone villager 20 px off;
  with no one in sight they fly to the biggest group of soldiers out anywhere on the map, walls
  too (`Game::crow_prey`). Only with no soldier out at all do they wheel round the town 90 px
  out (before, always when no one was in sight). Swords cannot reach them aloft: arrows and bolts bring them down
  (one does) - and **for 3 seconds after a crow pecks a soldier** it is down low among them, where
  any blade within its reach - a swordsman's, the militia's spear, a bowman's sword - may strike it
  (`CROW_LOW`; since 2026-12-01, the owner: "after a bird attacks a swordsmen they are attackable
  for 3s by swordsmen"; drawn low, as while pecking, for those 3 seconds). Till then only shots
  reached a crow, and only a company with bowmen in it goes after them. While crows are about, a
  villager running to hide passes by a nearer shelter for one under a manned tower's bows (within
  175 px of it), if its door is no more than 100 px off (`COVER_RUN`, 2026-11-24): the crows after them
  fly into the tower's arrows, so a tower among the workshops is the town's standing guard against
  them. Point at a tower or ballista, or open its card, and every one's reach is ringed (its own in
  gold), so the ground no bow covers shows. They burn nothing.
- **Necromancers** (since 2026-11-19) walk at the back of the raids from Y3's summer on: one on the
  field, one more each season (above). A necromancer walks at a skeleton's pace toward the fallen
  lying within 400 px - the villagers and soldiers the dead have cut down, and the dead's own fallen,
  who all lie where they fell for a day - and from within 120 px raises one as a skeleton every 300
  ticks, its staff's green light flaring (and lighting the dark). The body is gone from where it lay,
  and the skeleton rises **on the map's edge**, by where the raid came in, and walks in from there
  (since 2026-11-25, the owner: every enemy rises on the border, the necromancer's too; before, it
  stood up where the body lay - 13 to 18 a game in three games measured, up to 300 px into the map and
  in the town itself). It steps away from any soldier within 70 px, fights no one and burns nothing,
  and takes 10 blows.
- **The bitten turn** (since 2026-12-07, the owner: "do 1 and 2" of the dangers offered, as
  recommended; [danger-plan.md](danger-plan.md)): a villager the dead cut down rises as a skeleton
  where they lie an hour later (`BITE_TICKS`, 300 ticks) - an exception to "every enemy rises on the
  border" - unless a soldier is within 100 px of the body then (`BITE_GUARD`), when it is laid to
  rest for good. The risen goes for the living near, then on to the hall as any straggler. Fallen
  soldiers do not rise; a necromancer may still raise a body first, on the edge as before. **Not
  those killed by a lair's dead** - asleep, out wandering, a free band, riled by noise
  (`strike`'s `wild`): built first for all, on a 2048 map a wanderer's six kills out past the
  safe circle on day 5 rose, walked into the town and took 67 more by day 7, a town of 72 down to
  16 - the safe circle (2026-12-05) broken. Those of the raids, the parties, the summoner camps'
  marches and the risen themselves do rise.
- **The armoured dead** (since 2026-11-19): from the tenth raid (counted as above) skeletons in rusted
  iron come on top of the plain ones - a tenth as many, a fiftieth more each raid, up to half. Wooden
  arrows glance off them; an iron arrow bites one time in three; swords and bolts harm them as any
  skeleton. They take 6 blows and walk at a skeleton's pace (0.5 since 2026-12-02, the owner's, 0.35
  before; a little slower, 0.3, till 2026-11-30, the owner: "no enemy is slower than the base
  skeleton"). The answer is the front line.
- **The bloated dead** (since 2026-11-19) come with every raid from the twelfth on (counted as above):
  two, two more every third raid, up to 16 (since 2026-11-30, the owner: "double the enemy that
  explodes on the wall"; one, one more, up to 8 before: `BLOATED_BASE`, `BLOATED_GROW`,
  `BLOATED_MOST`). Swollen, at a skeleton's pace (0.5 px a tick since 2026-12-02, the owner's; 0.35
  from 2026-11-30; 0.25 before), 2 blows, they go for no one: they make their way to the first wall or
  building in their way - they do not climb walls - and burst there, or wherever they fall. A burst
  sets every building within 20 px alight, knocks a quarter off any wall's section there (two of a
  giant's blows), kills the villagers there and wounds the soldiers. So they are best shot down before
  they arrive, and not cut down in the midst of the line.
- **Giants** walk with the raids from Y2's summer on, as many as the year wants on the field (above).
  See [giants-plan.md](giants-plan.md).
  - A giant takes 40 blows (a skeleton 3): every weapon hurts it as it hurts a skeleton.
  - It walks at a skeleton's pace (since 2026-11-30, the owner: "make the giant move the same
    speed as the base skeleton"; half of it before - so it now comes to the wall with the wave, and
    breaks it there with the skeletons) and does not climb a wall: where its way leads into a wall
    or a gatehouse it stops and clubs it, every 5 seconds, each blow knocking an eighth of the
    section's building off. A section with nothing left falls to its trench all at once; the
    giant walks through the gap, and so do the dead behind it. A building that is no wall, no
    tower of any kind, no garrison and not the town hall **it fells with one blow** (since 2026-11-29,
    the play tester: "giants hamaering any building non army or town hall, will be insta destroyed");
    those take its eight, the town hall no faster than its two hours. **A site too** (since
    2026-12-16, the owner: "the giants can't destroy a building that is during construction"): it
    stood stuck before one for good; now one blow fells a house's site (a garrison's or a tower's its
    eight), which leaves no shell and is marked out again once the dead are gone. **The blow lands
    as the club comes down** (since 2026-12-16; the owner: "looks more like a speed attack, like
    flash"): the giant stands while it swings, a third of its 5 seconds, and what it struck falls
    then - till then it fell at the swing's start, on the move, before the club came down.
  - It tramples every tree in its way (since 2026-11-23, the owner's): a tree whose crown comes
    within 4 px of its feet goes down, the trunk left lying the way it went (a forester chops it
    up for wood), and no leaves are left under its feet - so a giant leaves a cut through a wood.
  - It smashes the buildings it passes till they fall to ruins; the armory, of stone, it cannot break.
    Its blow kills a villager and wounds a soldier twice over.
  - A broken section is a site again and goes up before any other. No one works on a site with
    one of the dead within 64 px of it: the builders wait till they are gone - but a breach in a
    wall (a section or a gatehouse knocked down) is mended with the dead near, unless one is at
    its very gap, within 16 px (since 2026-11-26, the owner: "breaches repaired at once"; behind
    the wall they are safe). Those sent to mend it, and those carrying to it, do not run from the
    dead outside either.

## Phases

1. Weaponsmith, arrowsmith, armory, arrow supply, the garrison buildings, and six arms goods (bows, arrows, spears, shields, leather and iron armour), all player-only. Guard posts become player-only. *Done.*
2. Garrisons: recruiting, upkeep, kit. *Done:* every 1800 ticks a garrison with room enlisted the most
   easily spared grown villager (the jobless, then the trades last in the work order), while its kit
   was in store, and never past one in three of the grown people (now: *Recruits*, under Soldiers).
   Soldiers eat a meal a day from the stores, and by day the first 16 drill in the yard (`sim::war`).
3. Skeletons: waves, walking in, striking people and buildings, houses burning. *Done*
   (`sim::dead`):
   - **Raids:** (since 2026-11-19 growing, see The dead) come from one place at the edge of the map
     (since 2026-11-21; before, 1500 px out from the town hall) - out of sight and beyond 1500 px of
     the town hall and of every other building (since 2026-11-25: of the hall alone before, and in a
     town grown 1,960 px from its hall a raid hurried up to its outer houses) they hurry, at three
     times their pace (`DEAD_FAR_PACE`, since 2026-11-30, the owner: "a gentler speed-up";
     `DEAD_FAR_CELLS` cells a tick, some ninety times their pace, till then, so they arrived about as
     when they rose 1500 px out - they now come in later on a large map, on the owner's 8,192 px
     valley half a day later) - rising on the morning of mid-autumn in the first year (day 20), and
     then on the days told under The dead (`Game::raid_day`).
   - **Walking in:** they follow the town hall's map-wide flow field at a third of a walker's
     pace - and, round the town, the tide (since 2026-11-29: The dead, *The tide*). Once in
     the town they go from building to building, sliding along walls.
   - **Arrayed, gathering, storming** (since 2026-11-25, the owner: "spread out, hold toghter,
     and try to engage together"; before, a raid came in a file by one road and was shot down a
     few at a time). All of a raid but its hounds and crows comes on together, **bunched on
     the march and opening like a drop before the town** (since later on 2026-11-29, the
     owner, of 99 dead in one rank 1,552 px long, laid across a stream and up against a
     mountain: "when they run over a bridge they should all continue straight toward the wall
     and then spread out, still bunched and not individuals on a long line. more like a shape
     of a drop that expands toward the wall, maybe some groupings"):
     - *The front it has before the town* is at most as broad as the town (the owner, earlier
       that day: "match up to the wall"; till then in bands of 25, five abreast, side by side),
       but **deep before it is broad**: its skeletons rank behind rank, 8 px apart, five ranks
       at the least - so 99 are a bunch 184 px broad before a part of a long wall, 300 take
       some 540 px of it, and it takes a thousand to fill a town 1,500 px broad; no fewer
       abreast than twice the square root of their number, however small the town; in groups,
       a gap of 16 px after every so many files. Behind them its giants, its bloated and its
       necromancers, each a rank spread along the whole front. (For a few hours on 2026-11-29
       the front was as broad as the town whatever the raid's size, one every 16 px at the
       thinnest.)
     - *On the march it is a column*: as many abreast as the square root of its number (99:
       ten; a thousand: 42, no deeper than 24 ranks) - a body about as deep as it is broad.
     - *It opens over the last stretch before it halts* - 2 px of the way for each px the
       outermost has to step aside, 480 px at the most - each walker by how far it has to go
       itself: the head of the column before its tail.
     - *No broader than the open ground where it halts*: the stretch of the halt's line that
       water and rock do not break. Before a wall between a mountain and a lake a large raid
       stands deeper, not out on the rock, and moves aside as it opens as far as it needs to
       stand clear of what is close on one side.
     - *Halted, it stands in its ranks*, each its own depth further out than the one before
       (all on the one line, till then); a giant on the first rank's line.
     - *It keeps to its slowest* (since 2026-11-29): a raid with giants marches at their pace,
       the giants four ranks behind its head, so all of it comes before the town together and
       the horn blows a few hundred ticks after the first halts. (Till then the skeletons were
       there 1,500 ticks before a giant, waited out their time, stormed without it, and the
       giant came on alone.)
     - *Stragglers catch up* (since 2026-12-02, the owner: "give the slower skeleton a speed
       boost to catch up"): one more than two ranks behind its place walks at 1.2 times its
       pace till it is back (`DEAD_CATCH_UP`), and those ahead still hold for it - a tail left
       at a ford or a bridge closes up, and a raid gathers before the town sooner.
     - *The skeletons go in first* (since 2026-11-29, the owner: "high end units should not
       go first ... make the base skeleton hit the meat grinder first"): in the ranks the
       skeletons stand before the armoured, the giants, the bloated and the necromancers
       behind those. Till then the slowest set off first so that all came up at once, and a
       giant walked the 300 px before everyone.
     - *After the horn it comes on as one, at the pace of its slowest* (since 2026-11-29, the
       owner: "the skeletons can keep the same speed as the giants stay with them while
       getting closer"): the skeletons go no faster than the raid's giants (with none, its
       bloated; else its armoured), a short way ahead of the rest - some 100 ticks' walk
       more than their ranks give them (200 till 2026-12-02) - so they are at the wall first
       and the giants right behind them, not a thousand ticks later. With every kind at a
       skeleton's pace (since 2026-11-30) none is slower, so since 2026-12-02 the rest set off
       those 100 ticks after the skeletons at the horn: some 50 px behind them, where a giant
       had come to the wall with the first skeleton. One fallen behind runs to come up; if the
       slowest are held up far behind (200 px and more), nobody waits for them.
     - *It wades the rivers* (since 2026-11-29, the owner): no longer in a file over a
       bridge, but through the water as broad as it is, at 30% of its pace - a river is a
       place to shoot them in, not a wall; a giant strides through at 78% of its own. A lake
       still stops them. **A town's wall has to go over its rivers now** (it may: a wall
       crosses water up to 60 px).
     Each walker is kept to its place across it, and none runs ahead of its rank - but none
     waits for one stuck behind (since 2026-11-26: two skeletons cut off in a lake's corner, and a
     giant pushed back into its lane as it went round the water, held a whole raid a day in the
     owner's town). A raid split round a lake or a mountain - half by each end - keeps no front
     while the middle of it lies where none of it can go: each walker goes its own way till the
     halves come together again (since 2026-11-26: kept to a front out on the lake, both halves
     stood at its ends more than a day). A walker is never pushed across into its lane over a cell
     whose way leads elsewhere (since 2026-11-27: at a water's edge where the way turned, one was
     pushed into the cell below, whose way led it straight back, every tick, and its rank waited
     on it for good). It **halts
     354 px short of the town** - of the nearest of its walls, gatehouses, towers (a thunder mortar too, since 2026-12-05:
     till then the dead walked by one as if it were not there) and ballistas and
     its buildings' doors, to the pixel, so the halted line has the wall's own shape: 30 px beyond a
     cannon tower's or a thunder mortar's reach (`RAID_MUSTER`; a ballista's, 300 px, from 2026-11-29,
     the owner; till then 256 px, by squares of 64 px, of the works alone: out of a tower's bowshot,
     175 px, but inside a ballista's 270) - and waits there till four in five of it and every giant
     are up, or 1,500 ticks (five hours) have gone by since the first halted, or a tenth of it has
     been shot down where it stands. Once the first has halted the rest close up to where they halt
     themselves, no longer held to their ranks. Then the **horn**, and it **storms together**: all of
     it sets off at once and comes on at the pace of its slowest, the skeletons before the rest (till
     2026-11-29 each was given its own time to set off, a giant first, so that all came to the town at
     once). **After the horn no rank is kept**: each charges straight at what is before it. With 120
     skeletons that is several points of a wall struck at once, not one after another. A raid in a
     game saved before then comes as it did.
   - **By several ways from 200 strong** (since 2026-11-29, the owner: "select one way, but
     split first when the wave are 200+ in size"; [siege-plan.md](siege-plan.md), R2). A wave
     under 200 comes by one way, as above. From 200 it may come by two, from 600 by three, from
     2,000 by four at the most, each body rising at its own spot on the map's edge 600 px and
     more from the others - on a walled map by its ways in. How the numbers are shared out is
     the dice's: each way's size (a walled map's mouth by its breadth; on open land every side
     alike) times a roll of nought to four, the same for a map and a wave every time - so the
     smaller way may take most of a wave one time and nothing the next (a body of fewer than
     twelve walks with the largest). The war map marks every spot with its skull, and the horn
     plaque says FROM SEVERAL SIDES. **One horn for the wave:** each body halts before its own
     side of the town and waits for the others; the horn blows for all of them when every
     body is gathered (four in five and its giants, each), or one has lost a tenth, or 1,500
     ticks after the last of them came to its halt - 3,000 after the first at the most, a
     body still on its way then storming as it comes. Each body sets off as one, timed against
     the body with the longest walk, so that they come to the works together: 300 before a
     walled town by two ways were at their two sides of the wall 20 ticks apart.
   - **Ragged, not drilled** (since 2026-11-29, siege-plan.md, F). Each of a raid stands up
     to 3 px off its place in the front, its own way, and sways 2 px across it and back in its
     own time: ranks still, but a mob's, not a parade's.
   - **In packs from the fourth raid** (the owner, 2026-11-29: "if it is the same valley
     spreading them out when the pathts are close would look realy good, from wave 4"; the play
     tester: "many many atack paths maybe 20-30px apart"; siege-plan.md, R3). A raid of 60 and
     more on foot stands in packs before the town: one to every 40 and six at the most, of
     uneven breadth, with 24 to 72 px of ground between two of them (less where the ground is
     narrow). It is one raid still - it marches and storms together - but it strikes the
     wall in several places with gaps between, over more of it than the front of before (300:
     698 px against 544), and which stretch its broadest pack stands before is the dice's,
     another one another wave.
   - **Small ways rest** (the owner, 2026-11-29: "on small paths, dont send thing there every
     time having 2-4 wave holds on small paths is logical"). On a map of passes a pass is a
     small way - under a fifth of the ways' breadths together. A raid that came by one leaves
     it out of the next two to four raids (by the dice) and takes the next way round; then it
     may come by it again. The first four raids keep to their ways in turn, resting or not.
     A way rests by its opening: a wave that rose anywhere in it (since 2026-12-01).
   - **Fighting:** they turn on anyone within 48 px and strike every 3 seconds. A blow kills a
     villager; a soldier falls to 3.
   - **Tearing down** (since 2026-11-29, a play tester's list and the owner's rulings:
     [siege-plan.md](siege-plan.md), B). A skeleton or an armoured one at a finished building
     stands at it and tears at it with its hands, a blow every 3 seconds, each a
     thirty-second of the building - and sets it alight as it does. Ten of them have a house
     down in some 45 game minutes (224 ticks, measured), one alone in six and a half hours. A
     garrison stands four times as long. **Ten at one building at the most** (twenty at the town
     hall); one more goes on. And **they turn to what is near**: one within 50 px of a building it can
     tear at, with room there, goes straight for it - at the raid's pace, and not out of its rank
     before the horn - so a knot of them peels off to a farmhouse by the way while the rest go on.
     What they tear down is marked out again once they are gone, as what burnt down is. **A building's
     health** is on its card (HEALTH, in hundredths), and while it is damaged it has the damaged sign
     over it on its red badge, **always** - not only with the status overlay held (since
     2026-12-16, the owner: "We need a clearer indication if a building has been damaged") - with a
     bar under it of how much is left; pointed at, DAMAGED: N% LEFT - WAITING TO BE MENDED (or BEING
     MENDED) - the town hall too, which has no card. A damaged building gives off **no smoke** -
     no chimney, no workshop fire, no steam from a sulphur mine's pit - for smoke means a building
     at work (the owner, the same day), and **a damaged workplace stops**: its people mend it, or do
     what free hands do, till it is whole (a mason's yard excepted: its masons are the menders).
     **Anyone mends it** (since 2026-12-16, the owner: "We want it to be repaired by anyone. It
     should be a high priority" - a sulphur mine lay damaged two days and more; till then only a
     mason mended, and with none the building mended itself alone): what it is mended with is
     carried from the stores urgently by any free hand, before a stack or a site, and any free hand
     mends it before every site but a forester's hut - after a wall a giant broke, while one is open
     to build. A mason still goes to it first and mends faster with tools. **By itself** it still
     mends too, all of it in 12 days (four till 2026-12-03), while none of the dead are within 64 px
     and it is not on fire.
   - **The town hall can fall, and the town with it** (the owner, 2026-11-29). The dead tear
     at it as at any building (it does not burn). However many are at it, it stands **two
     game hours** from the first blow - 600 ticks, 30 s at the game's own pace - and **four
     while a soldier stands within 96 px of it**. When nothing of it is left the game is
     over: THE TOWN HALL FELL ([gameplay.md](gameplay.md), *The end of a town*).
   - **Fire:** every building they tear at is set alight, except the town hall, which is
     stone. A fire burns for 14 game hours (a day till 2026-11-29), charring the roof, and the
     building is gone - and once the dead have gone from the town (none within 900 px of the
     town hall), the villagers mark it out again as it stood, first of all their sites, the
     player's buildings too, past their locks, paid for as when new; its ruin is cleared away
     (since 2026-11-26, the owner's; `Game::rebuilds`). A wall's section or a gatehouse is
     raised again as before.
   - **Fleeing:** villagers who see the dead within 64 px run for the nearest building with a way
     in that is not burning, and hide there till the dead are gone. One who has gone a day
     without food slips out to eat, at any hour, unless the dead are within 24 px, and hides
     again after (since 2026-11-24: with the dead standing near for days, a hundred starved in
     hiding beside full stores; at first only from supper time on, and in a raided valley town
     three more starved waiting for the evening).
   - **Drawn to the garrisons** (since 2026-11-26, the owner's: "a magnetic pull", so the
     soldiers meet them however slow they are; **only once in the town** since 2026-11-29 -
     on their way in the garrison's own way is the living's, through the gatehouses, and the
     whole raid went that way in one file - and only to a garrison on their own side of the
     works): each of the dead goes for the building that pulls
     hardest, its weight over its distance - a garrison 50
     (`GARRISON_PULL`), a home 1 for each living in it (`HOME_PULL`) - looking again every 40 ticks.
     A garrison it makes for along the garrison's own way from wherever that reaches; walls and
     gatehouses stop it as ever. Out of sight far off it still hurries on toward the town. Hounds and
     necromancers are not drawn.
   - **In the town** (since 2026-11-24): one of the dead that has reached the town goes for what
     pulls hardest (above; since 2026-11-26), with neither a garrison nor a home lived in, for the
     nearest building that will burn by a way round what is between - the way the living walk
     to that building, or for a house a way of its own over the same ground - and one there is
     a way to before a nearer one beyond water. (Till then it walked straight at it and stood
     for good behind a pond, a mountain's spur or a building already alight: four stood so in
     one town for 25 days, and the town hid and starved.)
   - **Not in tests:** `Game::raids` is on for real games only.
4. Lances: forming up, hunting, the front line and the bowmen behind it, arrows in flight. *Done*
   (`sim::war`):
   - **Forming up:** while any of the dead are within 900 px of the town hall, the soldiers at
     their garrisons form lances: up to 5 spearmen and bowmen up to 20 in all.
   - **Mustering:** each lance musters at a garrison door - till all are in place, or 30 seconds.
   - **Marching:** then it marches by its own flow field on the nearest of the dead:
     - The spearmen side by side across the front, the bowmen in rows of eight behind.
     - It halts with its front at spear's reach, or, all bowmen, at 63 px.
   - **Spearmen** strike within 7 px for two blows every 2 seconds.
   - **Bowmen** loose an arrow every 2.5 seconds at the dead within 90 px. It flies at 6 px a
     tick, lands up to 3 px off, and strikes what is within 4 px of where it lands - a hound within
     5.5 px (since 2026-11-30, the owner: "make arrows move faster, too many misses! even some
     larger leniency": 4 px a tick and 3 and 4.5 px before - of the arrows loosed in the tide's
     tests, 63% now come down within reach of one of the dead, 49% before; the hound's since
     2026-11-26, a little better at hitting dogs; `HOUND_ARROW_HIT`).
     Since 2026-11-19 every shot - a bowman's, a tower's, a ballista's - is aimed where its
     target will be when it comes down, going on as it went the tick before: before, a running
     hound was all but never hit (six raiders spent some 40 arrows each on one).
     **A tower's ten loose a stream, not a volley** (since 2026-11-29, the owner: "fire in a
     stream of arrows, staggered ... if they shoot at 10 different targets thats the best"): each
     bowman on it once in 50 ticks as before, but one after another, an arrow every 5 ticks,
     each from where they stand and each at one of the dead of their own - the ten nearest the
     tower; with fewer of the dead in reach than bowmen they share them out evenly. As many
     arrows as before, but no longer all at the nearest: the foremost of a wave is shot at by
     one bow, not ten. The bowmen of a company posted by a tower with no crew shoot so too
     while they are up on it (on guard, the default order, the company leaves the tower to
     meet the dead within its guard reach; told to hold, it stays up).
   - **Refilling** (since 2026-12-02, the owner: "1.5 bow ranges, closest win. Any bowmen will
     run for arrows if in that range, and enemy is not in the way"): a bowman out with an empty
     quiver - up on a wall or on the ground, with a camp or without, in the middle of a fight
     too - runs for more to the nearest store holding arrows (an arrow supply, an armory, a
     kitchen tent, a garrison, a warehouse; never a tower's or a ballista's) whose door is within
     1.5 bow ranges (`ARROW_RUN`, 135 px), so long as none of the dead is within 24 px
     (`ARROW_RUN_CLEAR`) of the straight way there or of its door - those behind them, beyond
     the wall they come down from, do not count. The nearest blocked, the next nearest with
     the way clear. With none of the dead within 500 px (`GUARD_REACH`) they go to the nearest
     store anywhere, the way clear. One of the dead coming into the way on the run, they turn
     back to their place, and go again once it is clear. From a wall they go down the nearest
     stair, and back up to their place with a full quiver. With nowhere to go they hold their
     place, a bowman with a sword fighting with it. They refill at the garrison too on getting
     back. (Before: the nearest store anywhere, their own garrison first; never from a wall;
     with a camp, only at its kitchen tent.)
   - **Supply carts** (since 2026-12-16, the owner: "horse cart to actually restocks armies in
     the field if they can access them without too much danger ... one cart max per team ...
     completely automatic. Any arrows is better than no arrows"; `sim::supply`): a company of
     bowmen out and formed up whose quivers hold half their arrows or less (all its bowmen
     together), with no store holding arrows within its run (`ARROW_RUN`, as above, from the
     middle of its front line), is sent a horse cart of arrows - looked at every 50 ticks, one
     cart to a company at a time. A hauler of a hauler's (`Kind::Logistics`: none built, no
     carts) with nothing in hand drives it: to their hauler's for a horse cart if they have
     none, a fed horse free to draw it; then to the store with arrows nearest where the cart
     will stand - an arrow supply, an armory, the town's stores or the company's own garrison,
     never another company's kit - where they load as many sheaves as fill every quiver, each
     bowman's by the whole sheaf, up to the cart's 60: iron-headed if the store has any, else
     wooden. Out, the cart stands 40 px behind the middle of the line (`SUPPLY_BEHIND`, or
     nearer, on open ground). It goes only with none of the dead within two bow ranges (180 px,
     `SUPPLY_CLEAR`) of that spot, the straight way there from the store clear of them (24 px,
     as a bowman's run) and none within 64 px of the road it takes. Standing there, an empty
     quiver goes to it - and, with none of the dead within 500 px, any that is not full - so
     long as the way is clear (not from a wall, nor from camp work); there the quiver is filled
     from the cart. It turns back once one of the dead comes within a bow's range (90 px) of
     it, the company goes in, is disbanded or moves more than its run away from it, every
     quiver is full, the cart is empty, or after a day out; what is left on it is carried into
     the store it loaded at (else the nearest), and the hauler goes back to their work; a hauler
     who runs from the dead takes the arrows along and carries them in once it is safe. A cart
     that turned back before it got there (the dead by the road) is not sent to that company
     again for a quarter of a day (`SUPPLY_REST`: else a hauler loaded and unloaded thirty
     times a day). As at a store, a quiver takes whole sheaves: the odd arrows are lost. A
     company of bowmen fighting the dead at bow's range is therefore not sent one till they
     draw back or are gone (the spot behind it is within 180 px of them).
   - **Standing down:** when the dead are gone, the lances go back to their garrisons.
5. Armour: leatherworker, iron armour. *Done:*
   - **Iron armour:** the weaponsmith makes it from 2 iron and 1 coal drawn from the stores (and 2 leather since 2026-12-02).
   - **Leather armour:** the leatherworker makes it from 2 leather (since 2026-11-18;
     before, from 2 hides). The leather comes from the tannery: 3 hides and 1 wood make 3.
   - **Putting it on:** soldiers at their garrisons without armour put some on - bowmen leather
     first, spearmen iron first; since 2026-11-22 they also fetch it, and iron in place of
     leather, from stores close by (see *Kit* above).
   - **Protection:** a soldier falls to 3 blows, 4 in leather, 6 in iron.

6. Walls and towers; the town guards on them; swords and the swordsmen's garrison.
   - *Walls and gates done;* reworked 2026-11-17 as lines with gatehouses ([walls-plan.md](walls-plan.md)). Soldiers no
     longer step over walls: they go by the gatehouses.
   - *Walkway done* (2026-11-18): a company moved onto a wall goes up its stairs and holds on the
     walkway, out of reach of the dead below; bowmen there shoot further (see Orders).
   - *Towers done:* the town guards on duty, by day and by night, man the towers rather than walk
     their rounds. The first 10 at a tower go up and shoot the dead with the tower's own bows and
     arrows. Elsewhere the guards carry swords. They do not join the companies, and do not run from the
     dead while up a tower.
   - *Tower crews done* (2026-11-18, [camps-plan.md](camps-plan.md) phase 4). Who mans a tower,
     first to last:
     - **Its own crew:** a click on a tower opens its panel. Its `CREW` slider (since 2026-11-26, the
       owner's; `STAFF TOWER`, all 10, before) sets how many of its 10 places its own bowmen take,
       0 to 10 (`Command::Crew`): raised if it has none, cut to size (the last to join go home), or
       let go at 0. Bowmen (4 places until 2026-11-25, the owner's) are enlisted from the villagers like any
       company, each taking a bow from the tower's store (which now keeps 10 bows besides its
       arrows, gathered by the haulers). They live in the tower and stand on it - the
       platform's corners, then the bastions and boxes round it, none by the door
       (`TOWER_PLACES`) - shooting 1.95 times as far as from the ground (175 px; half as far again until 2026-11-24)
       with arrows from its store. They take no orders ("A CREW STAYS AT ITS POST").
     - **Those hiding in it:** the places its crew leaves open go first to the grown villagers who
       took refuge in the tower from the dead - they climb up to them and shoot with its bows and
       arrows while they hide there (since 2026-11-26, the owner's: "part of the staff while they
       are refuge"); children stay inside. Who flees where is unchanged: the nearest shelter.
     - **Bowmen posted by it:** (by the nearest, where two are in reach) with no crew, the first 10 bowmen of a company standing at its
       post within 60 px of the tower go in by its door and up to those places, shooting from
       there as far as a crew. They come down when the company moves on.
     - **The town guards** on duty take what places are still open - all of them, at any
       hour, while the town is attacked (2026-11-26).
     - **Villagers near by**, a flyer within its bowshot: those nearest its door, within
       120 px, fill the places still open, from indoors too, and come down once no flyer is near
       (2026-11-26).
   - *Towers founded by the villagers* (2026-11-26): from the first winter, one for every 12
     houses where they stand thickest, 150 px apart.
   - *Towers on walls done* (2026-11-18): a tower set down within its own size of a wall goes onto
     it - over the wall's middle where it is nearest, its door on the inside. The wall under it
     is cut away (and a stair there with it), as for a gatehouse; the way through stays shut, and
     the walkway runs on through the tower, so soldiers walk the wall past it - and stand on
     it beside the tower, over the stone at its side (since 2026-11-29: till then those whose
     places lay there fell off, went back to the stair and climbed it again without end).
   - *Swords done:*
     - The weaponsmith makes swords from 2 iron and 1 coal.
     - Swordsmen stand in the front line with the spearmen.
     - They strike within 5 px for a blow every 1.55 seconds (1.8 till 2026-12-04).
7. Companies (2026-11-18): the levies and the garrison-wide modes gave way to companies hired
   in the garrison's own panel, called out to a post, ordered (hold, guard, attack, move, join), and
   listed on the war panel with disband (see Soldiers above). Soldiers no longer get stuck on houses:
   they keep to the ground the way-finding knows, find a way round from anywhere, and a place in the
   formation on a building is taken up beside it.

### The dead stuck on their way in (2026-11-26)

The owner saw raids standing still in the mountains. A test (`tests/dead_stuck.rs`) follows a
valley's first raid and reports any of the dead standing still far from the town. It found every
raid on seeds 1 to 3 stuck for good, 870 to 1,420 px out: the valley's way in crosses water,
which the dead wade, and one pushed a step off its way at the water's edge (keeping its rank)
stood where the way does not lead. Off its way it made straight for the town; the water barred
that, so it stood - and the rest of the raid, keeping rank with it, stood too. Now one off its
way goes back onto it first - the nearest cell within four that the way leads on from - and only
with none makes straight for the town (`Game::way_back`); every raid of those seeds now reaches
the town on its third day. `SEED=n DAYS=d cargo test --release --test dead_stuck -- --ignored
--nocapture` prints, for any found stuck, where, what it stands on, what lies straight on to the
town and its last steps.

