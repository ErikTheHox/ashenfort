# Ashenfort — documentation

A straight top-down, extremely pixelated, gritty end-of-the-world city builder. The last
community against the demon horde. Written in Rust.

**Status:** in development, playable: the town, its trades, the army, walls, raids, saves and sound.

You are the commander in chief: you place the defences, raise the army and mark what else you
want built; the villagers build it. Inside a town planner's area they also found the houses,
farms, workshops and stores they need themselves.

## Contents

Notes for Claude Code (working rules, build and test, code map) are in `../CLAUDE.md`; the
PixelLab art workflow in `../.claude/skills/pixellab/SKILL.md`.


| File | What it covers |
|---|---|
| [running.md](running.md) | Building, running, controls, headless scenarios, tests |
| [gameplay.md](gameplay.md) | The rules of the world: land, seasons, people, buildings - and, near its top, **the count**: what is made is counted until its user has it, and nothing is lost on the way |
| [architecture.md](architecture.md) | How the code works |
| [roadmap.md](roadmap.md) | Decisions taken and what comes next |
| [clothing-plan.md](clothing-plan.md) | Clothes and coats against the winter cold: the weaver, the sheep farm, wool, leather coats |
| [happiness-plan.md](happiness-plan.md) | Contentment and unrest (both taken out 2026-12-03: npc-bonuses-plan.md) and house tiers by roof (thatch, shingles, tiles), the tile kiln and pottery (pottery taken out 2026-12-02) |
| [npc-bonuses-plan.md](npc-bonuses-plan.md) | Happiness out, bonuses for each villager and soldier instead (coats, ale), flat prices for house tiers: what was measured, the owner's answers, and what is built |
| [military.md](military.md) | The military: arms, garrisons, soldiers, the dead (design and phases) |
| [mushroom-farm/](mushroom-farm/README.md) | Screenshots of the mushroom farm (2026-12-02): its shed, the racks of mushroom logs, the log stack and the baskets of forage |
| [bottom-bar/](bottom-bar/README.md) | Screenshots of the bottom bar (2026-12-04): the build menu's ten tabs, the food in two, and the minimap at 1920, 1600 and 1366 wide |
| [farm-borders/](farm-borders/README.md) | The lines between farms' land, and between a farm's two crops, bent (2026-12-06): three farms side by side before and after, and in both looks |
| [smoke-tail/](smoke-tail/README.md) | Smoke (2026-12-06): the shadow streaks under its fading tail in the painted world, before and after; its tail made paler, in both looks |
| [rock-roads/](rock-roads/README.md) | Roads and paths over bare rock drawn darker (2026-12-05), before and after, in both looks |
| [salvage/](salvage/README.md) | Screenshots of buildings pulled down (2026-12-01): the stacks they leave at their middles, and a site marked over one |
| [disable-building/](disable-building/README.md) | Screenshots of a workplace disabled (2026-11-30): its switch beside the star, and its sign on the status overlay |
| [stone-towers/](stone-towers/README.md) | The towers of stone (2026-11-30), and a fire shell's blast ringed on the dead coming on, at the wall, and at the burst |
| [black-powder-plan.md](black-powder-plan.md) | Black powder (2026-11-30, `config::BLACK_POWDER`): sulphur pits and mines, black powder, cannons, fire shells, the cannon tower - the chain, the balance and the phases; screenshots in [black-powder/](black-powder/README.md) |
| [magic-plan.md](magic-plan.md) | Magic (2026-12-01, `config::MAGIC`; built): crystal veins blasted with black powder, a stone circle making red rune stones of them and stone, the mage tower's lightning (necromancers and crows first), and the thunder mortar, the top weapon, behind the wall - the owner's answers, the chain, the balance and the phases; pictures in [magic/](magic/README.md) |
| [painted-plan.md](painted-plan.md) | The painted world (2026-12-05; the game's one look since 2026-12-10, its switch gone): the ground, the roads, the trees and the first buildings as PixelLab pictures under the pixel art, in the game's light; the whole world but the living to come, over two months - the owner's answers, the parts, the known limits; screenshots in [painted/](painted/README.md) |
| [painted-far-plan.md](painted-far-plan.md) | Plan (2026-12-06, the owner's: the painted world the game's one look, fast far out, fields and trees as single turned pictures with LOD levels): what a 4K frame costs per zoom step (all of it the processor's, per pixel or per tree), and the phases - nothing worked out beyond the map's edge, the standing world kept on the graphics card in pieces, the light by the card, what moves, fields as single plants. Built and measured on the owner's Windows 2026-12-07: the ground kept in tiles, the light by the card, the frame only what moves - a 4K frame at 1:1 from 101 ms to 13 |
| [grand-bridges-plan.md](grand-bridges-plan.md) | Bridges dragged bank to bank, 17 px wide (25 for an afternoon) with piers and lantern posts, upgraded from wood to stone for a faster walk (2026-12-06, the owner's); screenshots in [grand-bridges/](grand-bridges/README.md) |
| [sites/](sites/README.md) | A building site staked out: the cord round its footprint and the stakes at its corners (2026-12-06), with a picture |
| [cut-stone-road-plan.md](cut-stone-road-plan.md) | The stone road as cut stone - setts in rows - in the pixel art and the painted texture (2026-12-06, the owner's); then tight, slightly angular cobbles instead (built, the painted `tight` of three candidates, halved to 2.5 px stones on 2026-12-07) |
| [painted-carts-plan.md](painted-carts-plan.md) | Every cart painted - the horse carts, the settlers' and fire wagons, the hand and water carts - their loads a tinted heap of sacks and crates or logs (2026-12-06, the owner's) |
| [small-camps-plan.md](small-camps-plan.md) | A company of fewer than 20 soldiers camps in tents round a fire, its kitchen tent and wood pile: no fence, watchtowers or clutter grow round it (2026-12-06, the owner's; built) |
| [yard-edges-roofs-plan.md](yard-edges-roofs-plan.md) | The yards' edges in planks, the carpenter's and woodwright's work floor (a sawhorse, a box, a raised rail), the barn's and the forester's cutting line's shingled roofs (2026-12-06, the owner's; built); screenshots in [yard-edges-roofs/](yard-edges-roofs/README.md) |
| [site-card-plan.md](site-card-plan.md) | A building under construction opens its site's card (2026-12-06, the owner's, built): a paving yard's, a town planner's and a town hall's site had opened on their finished panels |
| [battle-music-fade-plan.md](battle-music-fade-plan.md) | The battle music is the fighting (2026-12-05, the owner's, built): it starts with the first blow between the dead and the town and fades out over 5 s, 5 s after the last - not on the dead's nearness |
| [npc-fidelity-plan.md](npc-fidelity-plan.md) | The people drawn finer (2026-12-05): how the figures are drawn now, four ways to give them more detail, the owner's choice (painted parts seen from straight above) and its prototype - villagers and plain skeletons, painted with the painting on (`F3`); screenshots in [painted-people/](painted-people/README.md) |
| [danger-plan.md](danger-plan.md) | Plan (2026-12-07, the owner's answers in): summoner camps whose summoned mass marches on the town, noise that wakes a lair onto the works, villagers cut down rising where they fell |
| [hall-bowmen-plan.md](hall-bowmen-plan.md) | Plan (2026-12-07, built): two militia and two bowmen at the start, bowmen hired at the town hall, the town's first arms; the hall's hire steps |
| [genre-comparison.md](genre-comparison.md) | Research (2026-12-04): what They Are Billions and games like it have that this one lacks, ranked; what is already here, and what the owner has ruled out |
| [fog-plan.md](fog-plan.md) | The fog of war (2026-12-04): who sees how far, how the main army is marked, what it costs |
| [traps-plan.md](traps-plan.md) | Traps before the walls (2026-12-04): stakes and powder mines, built and measured; pitch, not built |
| [lairs-plan.md](lairs-plan.md) | Plan (2026-12-03, built): groups of the dead asleep on the map from the start, guarding mines and quarries or camped on their own; fights measured |
| [lairs/](lairs/README.md) | Screenshots of lairs: the home iron's guard, a sulphur pit's with giants, a camp |
| [main-army-and-raids-plan.md](main-army-and-raids-plan.md) | Plan (2026-12-02; built: the main army's table and raiding parties): the waves as the main army by a fixed table (20 at the first, 150 at the last of Y2, not by the people), and raiding parties between and during its attacks, after They Are Billions; decisions left to the owner |
| [saltpetre-plan.md](saltpetre-plan.md) | Plan (2026-12-01, not built): saltpetre, black powder's main ingredient - the pig, sheep and horse farms heap manure, a saltpetre works boils it down, the powder maker takes 4 a barrel; decisions left to the owner |
| [prototype-x2/](prototype-x2/README.md) | Screenshots of the twice-the-scale prototype, before and after |
| [living-world/](living-world/README.md) | Screenshots of carts, ruts, weather, children at play, clutter and grit |
| [mountains/](mountains/README.md) | The mountains' own height map, for drawing only (2026-11-27): why the ranges looked bad, how they are made now, before and after; the lowland's light turned to the north-west |
| [world-types/](world-types/README.md) | Screenshots of the generated maps: the four kinds of map, fjords, peaks, trickles and fords |
| [roads/](roads/README.md) | Stone roads: tight, slightly angular cobbles, plain and painted, by day and under snow, and the setts, cobbles and rows they were before |
| [companies/](companies/README.md) | Screenshots of the army's companies: a garrison's panel, a company's order menu, a joined company |
| [store-card/](store-card/README.md) | Screenshots of a storage yard's and a barn's card: a list of goods, each with a box and a target (2026-12-03), and before |
| [camps/](camps/README.md) | Screenshots of a company's camp: pitching at dusk, asleep at night with its watch, the line in the morning |
| [art-todo.md](art-todo.md) | Images in the game that are stand-ins and still need generating with PixelLab - what each is, its command and how to check it, for whoever (or whatever AI) does it |
| [hunting/](hunting/README.md) | Screenshots of the hunter's lodge beside the forager's hut, the tannery's barrels at work, and the leatherworker's cutting table |
| [carts/](carts/README.md) | Screenshots of carts and horses: the logistics center's rail, a timber wagon |
| [readme/](readme/README.md) | The four pictures the repository's README shows, from the `promo` scenario |
| [top-bar/](top-bar/README.md) | Screenshots of the top bar (2026-11-29): the people's and the contentment's cards opened by a click, the arrows under the figures, the tighter goods tables, bolts first, the statistics scrolled |
| [town-hall/](town-hall/README.md) | Screenshots of the town hall (2026-11-29): its barn and yard, the town plan alone when it is clicked, the town screen shown by the house button |
| [town-plan/](town-plan/README.md) | Screenshots of the town plan panel: even shares and at war |
| [town-houses/](town-houses/README.md) | Town houses in a town of the villagers' own: the joined rows as they were, and a block with one turned across its end |
| [walls/](walls/README.md) | Screenshots of walls: a straight wall with its gatehouse and moat, a company going up a stair and standing on the walkway |
| [debug-tools/](debug-tools/README.md) | Screenshots of the debug tools (F8, 2026-11-29): COMMANDS and ENEMIES, a garrison, a wall and a company there at once, a wave spawned by hand |
| [yard-edges-roofs/](yard-edges-roofs/README.md) | Screenshots of the yards' plank edges, the work floor's sawhorse and box, the barn's and the forester's new roofs (2026-12-06), before and after |
| [painted-people/](painted-people/README.md) | Screenshots of the painted people's prototype (2026-12-05): the parts as planned and as painted, woodcutters and skeletons beside the pixel figures |
| [alehouse/](alehouse/README.md) | Screenshots of the alehouse, the town's inn: its three shapes, its tables on two sides, by day and at night |
| [carts-and-camps-plan.md](carts-and-camps-plan.md) | Plan (2026-11-18): a bigger logistics center, timber, harvest and traders' wagons; travellers camping in clearings they find or fell |
| [town-plan-plan.md](town-plan-plan.md) | Research and plan (2026-11-18, built): soft production targets per good, linked focus sliders with a forecast in the town hall, workers let go when no work is wanted, the nearer worker takes over |
| [town-layout-study.md](town-layout-study.md) | The owner's town studied (2026-12-01): gaps between buildings, roads, what stands by what, against the villagers' own; built from it, stores against what they serve and lodges in hamlets; pictures in [town-layout/](town-layout/README.md) |
| [valley-ways-plan.md](valley-ways-plan.md) | Plan (2026-11-30, built): side gorges beside the valley's east mouth, a fifth of a wave at the most (as likely as the mouth since 2026-12-01) - what the wall and way simulations found before and after, the owner's answers, what is open; pictures in [valley-ways/](valley-ways/README.md) |
| [feathers-plan.md](feathers-plan.md) | Plan (2026-11-30, not built): the henhouse gives feathers, an iron arrow takes a bundle, wooden arrows without; decisions left to the owner |
| [smiths-plan.md](smiths-plan.md) | Research and plan (2026-11-23, built): where smithies, weaponsmiths and arrowsmiths stand, why the smiths multiplied, and a reserve of arms by the people |
| [stone-map-plan.md](stone-map-plan.md) | Plan (2026-11-26, built the same day): a stone map like the tree map, stones of 1-5 units mined in one trip, 20 kept in store, some under trees, sites cleared of stones |
| [icons-everywhere-plan.md](icons-everywhere-plan.md) | Research and plan (2026-11-26): every tooltip, popup, toast, menu and hover table surveyed for text that can be icons; the toolkit (pips, signs, slashes, badges, key caps, compass, clock), the art needed, bugs seen |
| [icon-cards-plan.md](icon-cards-plan.md) | Plan (2026-11-23): cards and windows with much text (workplace, town overview, war, trade, statistics) turned to icons, pips, bars and day charts, the words moved to hover tips |
| [world-generation-plan.md](world-generation-plan.md) | Research and plan (built 2026-11-17): a height map first, real-looking mountains and rivers, a smaller sea |
| [camps-plan.md](camps-plan.md) | Plan (2026-11-18): companies' camps at night, camps that grow and rot, horse pens, towers on walls with their own crews |
| [ui-and-clearance-plan.md](ui-and-clearance-plan.md) | Plan (2026-11-18): start with 50, clearing sites as work, and a leaner interface - pictures and colours in place of text |
| [workplace-audit.md](workplace-audit.md) | The workplaces audited (2026-11-24): a town of its own asked hourly why each workplace is not working, each workplace on its own; what was wrong and fixed, what is the player's, the starvation still open |
| [testing-plan.md](testing-plan.md) | Testing small parts of the game: why things are not working, the save inspector, chain tests, a year of a town (2026-11-20) |
| [test-speed-plan.md](test-speed-plan.md) | A faster test run (2026-12-07): where the 9 minutes go, cargo-nextest, the heaviest tests made lighter |
| [audit-2026-11-24.md](audit-2026-11-24.md) | Audit (2026-11-24): the game gone through for bugs with `tests/audit.rs` - three proved (joined cottages' households left homeless in the books, the dead standing for good behind water, doors shut by a building's own barrels), smaller ones, and what was odd |
| [owner-backlog.md](owner-backlog.md) | The owner's asks not yet built (2026-11-19), for any agent to take |
| [performance-plan.md](performance-plan.md) | Research and plan (2026-11-18): 100,000 villagers on 16+ cores - measured costs, lies off screen and zoomed out, a parallel villager step; slow frames in a town of 500 and the steady cost of a frame (2026-11-24) |
| [rename-plan.md](rename-plan.md) | The game renamed (2026-11-28): Final Defense is Ashenfort - what was renamed (the program, the crate, the saves folder, `FD_` to `AF_`), what keeps the old name and why, and the owner's part (the repository's address, the folders) |
| [website-plan.md](website-plan.md) | Research and plan (2026-11-27): a promotion website (in a repository of its own, `ashenfort-site`) on GitHub Pages, pictures and a trailer made by the headless scenarios, the game as a one-thread demo in a browser (what breaks there, measured), going open source under MIT |
| [audio-plan.md](audio-plan.md) | Research and plan (2026-11-18): music and sound effects generated with AI, played with kira; since 2026-11-28 all of it Stability AI's Stable Audio, whose terms let the files be given away, each with its Content Credentials beside it (the last section) |
| [giants-plan.md](giants-plan.md) | Plan (2026-11-18): giants that break walls, ballistas and their bolts, repairs |
| [horde-plan.md](horde-plan.md) | The dead as a tide (2026-11-29): a front as wide as the wall, all of it arriving at once, a straight charge, a breach as a hole in a dam - the research, the plan, the owner's answers, what was built and what was measured before and after; still to come: the pull toward the soldiers, the speed, the balance |
| [horde/](horde/README.md) | Screenshots of a wave at a wall, before (one column against a sealed wall, one file through a gate) and as built (the whole face at once, a stream through a breach, a wall before part of a town) |
| [siege-plan.md](siege-plan.md) | Plan (2026-11-29, a play tester's list and the owner's rulings): the dead kept clear of rock and shores, the far way blind to walls, a wave in several bodies on one horn and by several ways from 200 strong, packs that lean to stretches of their own, buildings with health torn down by hand, the town lost with its hall, bones that fade and black ground, the mass grave gone; what makes them beasts |
| [enemies-plan.md](enemies-plan.md) | Plan (2026-11-19): more kinds of dead (hounds, carrion crows, the necromancer, armoured and bloated dead, demons in the trees) and raids that grow with the town |
| [save-load-plan.md](save-load-plan.md) | Plan (2026-11-18): save and load (one save, one autosave), the Esc menu with settings and key bindings, the title menu and the loading screen |
| [walls-plan.md](walls-plan.md) | Research and plan (2026-11-17): walls as curved lines, gatehouses where roads cross, sealing against rock and water, a walkway on top; section 10 (2026-12-07): the rework - one facing, corners and turrets, one continuous wall per drawn path, wall access - researched, its questions open |
| [buildings-life-plan.md](buildings-life-plan.md) | Research and plan (2026-11-17): workshops in several parts, outdoor work spots their people walk between, stock that shows |
| [early-pace-plan.md](early-pace-plan.md) | Measurements and plan (2026-11-27): a slower first year - felling at the forester's pace everywhere, iron arms opening with the waves, iron step by step; the levers not built |
| [enemies/](enemies/README.md) | Screenshots of the kinds of dead: hounds, crows, the armoured, the bloated |
| [farmyards/](farmyards/README.md) | Screenshots of the farms' yards |
| [fishery/](fishery/README.md) | Screenshots of fisheries by the water |
| [floors/](floors/README.md) | Screenshots of the storage yards' and the tannery's floors |
| [giants/](giants/README.md) | Screenshots of giants at a wall and a ballista |
| [home-hills/](home-hills/README.md) | Screenshots of the rock and ore near the start |
| [menus/](menus/README.md) | Screenshots of the menus |
| [tents/](tents/README.md) | Screenshots of the homeless' tent cities |
| [town-planner/](town-planner/README.md) | Screenshots of the town planner's build area and zones |
| [trader-plan.md](trader-plan.md) | Gold and the trader (both taken out 2026-11-26) |
| [trees/](trees/README.md) | Screenshots of a forest being cleared |
| [ui-art/](ui-art/README.md) | The interface's art: the owner's component library, the fonts |
| [workshops/](workshops/README.md) | Screenshots of the workshops |

## Source layout

```
src/main.rs            argument parsing: window or --headless
src/app.rs             the window (the only code that uses macroquad)
src/config.rs          every tunable number
src/world.rs           pixel layers, ground types, map generation, crop growth
src/terrain.rs         the land's height grid: erosion, drainage, river chains
src/peaks.rs           the mountains' own height map, for drawing only
src/time.rs            calendar, daylight
src/clock.rs           the time, wherever the game runs
src/rng.rs             deterministic random numbers and noise
src/save.rs            saves; src/lenient.rs reads those of other builds
src/settings.rs        settings and key bindings
src/audio.rs           what is heard; audio_kira.rs and audio_web.rs play it
src/browser.rs         what the page gives the browser build
src/scene.rs           the title screen's scene
src/headless.rs        scripted scenarios that write PNG screenshots
src/promo.rs           the promotion pictures for the website (`--scenario promo`)
src/trailer.rs         the trailer: the game filming itself (`--scenario trailer`, `tools/trailer.sh`)
src/film.rs            films and pictures of the painted world, drawn by the window (`--film NAME`); the war films' fortress and battles (`--scenario war`, `tools/film.sh`)

src/sim/mod.rs         game state, tick, placing buildings, stores
src/sim/building.rs    building kinds, footprints, costs, staged construction
src/sim/npc.rs         villagers: daily routine, jobs, walking, building
src/sim/homes.rs       the homes and what living in them is worth
src/sim/tents.rs       the homeless' tent cities
src/sim/settle.rs      what villagers found on their own
src/sim/plan.rs        the town plan: how much of each good, how many workers
src/sim/haul.rs        what is carried where
src/sim/sweep.rs       farm work, pixel by pixel: sowing and reaping
src/sim/herd.rs        what an animal farm's card shows of its work
src/sim/wild.rs        forest regrowth, game and forage
src/sim/land.rs        what a spot promises a farm, a hunter, a mine
src/sim/roads.rs       stone roads
src/sim/mason.rs       the mason's
src/sim/fire.rs        lightning, fires and the bucket lines
src/sim/remember.rs    the dead, bones and blood, burned buildings
src/sim/war.rs         soldiers, companies, garrisons
src/sim/archers.rs     villagers with bows
src/sim/camp.rs        a company's camp
src/sim/wall.rs        walls as lines: the geometry; walkway.rs the way along their tops
src/sim/dead.rs        the dead: raids, their fronts, each one's step
src/sim/tide.rs        the land's height to the dead round the town
src/sim/lair.rs        the dead asleep on the map
src/sim/nav.rs         cost grid, flow fields, path smoothing
src/sim/squares.rs     points by square
src/sim/noise.rs       the moments that make a sound
src/sim/why.rs         why a workplace or a site is not working; explain.rs why a villager does what they do
src/sim/score.rs       the end of a town and its score
src/sim/debug.rs       the debug tools' side of the game

src/ui.rs              camera, build tools, HUD
src/ui/                cards, the army's panels, menus, the status overlay, badges, scrollbars, debug tools
src/render/            the compositor and its passes: palettes, light, smoke, figures, bubbles, fonts, the UI's art
src/render/life.rs     clutter, animals and grit, only to look at
tests/                 the tests (listed in running.md)
```
