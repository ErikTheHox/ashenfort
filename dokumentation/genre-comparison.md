# What the game lacks beside its genre

Research (2026-12-04, the owner: "reserch game features that this game is missing in comparrison to
games like they are billions and similar games"). Nothing here was built then. Compared with They Are
Billions, Age of Darkness: Final Stand, Diplomacy is Not an Option, Cataclismo, Stronghold and
Frostpunk. What Ashenfort has was checked in the code, not only in these documents.

## 1. Missing, and it fits (best first)

| # | Feature | Who has it | Ashenfort today | How it could be here | Size |
|---|---|---|---|---|---|
| 1 | **A monument** | They Are Billions' six wonders: very dear, one of each, a special power and more score | Nothing to build for once the tree is done: a bot rushing it, raids off, finished about day 25, and the waves go on growing through year 3 | The owner asked for monuments and a solstice gathering early on; the roadmap has the festival as not built. The stone circle raised, over weeks of stone, bricks and rune stones, into a great ring; those who gather there at a solstice get a bonus for 8 days (the villagers' bonuses exist) | Medium |
| 2 | **Traps** | Stronghold: pitch ditches lit by archers, hidden pits with stakes | Stakes and powder mines since 2026-12-04 ([traps-plan.md](traps-plan.md)); till then nothing that hurt the dead by lying there | A ditch of stakes and a ditch of pitch, drawn as a moat is; bowmen light the pitch. Fire shells and burning buildings exist to build on | Medium |
| 3 | **A choice after each big wave** | Age of Darkness: one of three random blessings after a Death Night, and they add up | Every game unlocks the same things in the same order | After the main army is beaten, one of three: "towers shoot 10% farther", "walls mend faster", "20 newcomers". Makes each game its own | Small to medium |
| 4 | **Wounds that heal** | Common in strategy games | **Built 2026-12-05**: a fed soldier at rest - in the garrison or asleep in camp - loses a wound a night (`Game::keep_soldiers`). Before, a soldier's wounds only added up: without armour, one hit twice in spring fell to the next blow in autumn | A soldier fed and resting at the garrison or in camp loses a wound a day | Small |
| 5 | **Scouting** | They Are Billions has fog of war, and a wonder that lifts it | The fog of war since 2026-12-04 ([fog-plan.md](fog-plan.md)); till then the whole map was seen from the start, every lair with it | The land stays visible (the town is planned by it), but a lair shows only once someone has been near. Companies get a reason to go out | Medium |
| 6 | **A patrol order** (built 2026-12-05: PATROL, over a company's stops; numbered groups 2026-12-04, `5` to `9`) | Common in strategy games | Companies are picked by click, box or the war panel; orders are hold, guard and attack | Patrol suits raiding parties | Small |
| 7 | **The same map again, or a friend's** (built 2026-12-05: MAP NO. on the new game page, the map in the game menu) | Diplomacy is Not an Option has a challenge mode and a map editor | The score table shows the map's number, but only the command line (`--seed`) takes one | A field for the number on the new game page. The game is the same from the same number, so scores can be compared | Small |
| 8 | **A guided first game** | The campaigns of They Are Billions, Diplomacy is Not an Option and Cataclismo | A help page of 20 lines (`F1`) | Five or six goals in a corner ("build a forester", "hire a company before day 20"), each gone when done. Against the way things go now: the hint lines and the start window were just taken out (#272, #274) | Medium |
| 9 | **The bitten turn** | They Are Billions: a building overrun gives more infected, and a colony can fall in a chain | Only a necromancer raises the fallen | A villager cut down inside the walls rises within the hour unless a soldier is near. Makes a breach frightening, and the game harder | Small |
| 10 | **Noise** | They Are Billions: fighting and broken buildings draw the infected in | A lair wakes only with a soldier within 100 px | Cannon fire or blasting near a lair wakes it. An open question: the owner's lairs "will not move or attack unprovoked" - is noise provocation? | Small |

## 2. Already here

- Building and giving orders while paused.
- Camps of the dead on the map that guard something and pay out when cleared (lairs).
- Small attacks between the big ones (raiding parties), and several ways in at once.
- Kinds of dead that each need their own answer: giants, hounds, crows, necromancers, the armoured,
  the bloated.
- Better towers through a chain of industries, up to cannons and magic.
- A table of the longest-held towns.

## 3. Others have it, the owner has said no

| Feature | The ruling |
|---|---|
| A final wave and a victory | "by the end of year 3 no one should be alive" (2026-11-25); the score is the days held |
| Difficulty levels | Dropped 2026-11-25; the first wave can be put off instead |
| Gold, taxes, traders | Dropped 2026-11-26 |
| Laws and unrest, as Frostpunk's | Happiness dropped 2026-12-03 for bonuses |
| Heroes | The army is by company; no soldier is picked alone |
| Corpses that spread disease, as Diplomacy is Not an Option's | Graveyards and the mass grave were taken out |
| Buildings opened by the date | "i dont like artificial locks" |

## 4. Large, and not now

- **Playing together** (Age of Darkness). The game runs the same from the same orders, which is the
  hard half, but it needs a network and a pause everyone agrees on.
- **A campaign** (They Are Billions, Diplomacy is Not an Option, Cataclismo). Mostly maps and text.
- **A map editor** (Diplomacy is Not an Option).

## Sources

Store pages, press, wikis and forums, mostly read as search summaries. They Are Billions' own wiki
refused to be opened, so its exact figures are not used here.

- They Are Billions: [the six wonders](https://numantiangames.com/News/2018-05-04-big-update-the-six-wonders-of-they-are-billions/),
  [Wikipedia](https://en.wikipedia.org/wiki/They_Are_Billions), [noise](https://they-are-billions.fandom.com/wiki/Noise)
- Age of Darkness: [full release with multiplayer](https://www.gamedeveloper.com/press-release/age-of-darkness-final-stand-emerges-from-early-access-with-full-release-multiplayer),
  [Steam](https://store.steampowered.com/app/1426450)
- Diplomacy is Not an Option: [Steam](https://store.steampowered.com/app/1272320/Diplomacy_is_Not_an_Option/),
  [gravediggers](https://diplomacy-is-not-an-option.fandom.com/wiki/Gravediggers'_House_I)
- Cataclismo: [Steam](https://store.steampowered.com/app/1422440/Cataclismo)
- Stronghold: [castle defences](https://www.stronghold-nation.com/article/500)
- Frostpunk: [the book of laws](https://www.gamepressure.com/frostpunk/the-book-of-laws/zca19a)
