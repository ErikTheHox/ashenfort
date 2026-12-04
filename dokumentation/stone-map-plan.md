# Stone map plan

Plan, 2026-11-26. The owner asked for:

- a stone map, like the tree map;
- grey stones that can be mined for stone, like trees;
- a store of at least 20 stone always kept;
- some stones under trees;
- sites built on stones cleared of them first.

Answers given:

| Question | Choice |
|---|---|
| Who mines when under 20? | Idle villagers, with stone ahead of their other odd jobs. Workers keep their jobs. |
| Where does a site's stone go? | Toward the building's own stone cost first. Any extra is left on the site for the haulers. |
| Stones under trees? | Some, about a third as many as on open ground of the same kind. Hidden by the crowns until the trees go, but found and mined all the same. |
| How much does a stone give? | 1 to 5 units by its size: one load, one trip, then it is gone. |

## As it is (2026-11-26)

- **Loose stones are only pixels.** They are cover pixels (`C_STONES`) laid by `World::scatter_stones`: one stone at most to each `STONE_STEP` (14 px) square where a slow noise makes a field. Each stone is 3 to 9 px across, most of them on rock and gravel, fewer on poor ground, and rarely on lush grass.
- **No list of stones.** `chunk_stones`, `stones_left` and `stone_lists` only count pixels and list them for the search. Nothing knows one stone from another.
- **Gathering.** Idle villagers pick the stones up a pixel at a time (`pick_stones`): `STONE_TICKS` 38 a pixel, `STONE_PIXELS` 4 to a unit, up to `STONE_CARRY` 5. They do it only while stone is under `odd_job_aim`, which is twice the plan's aim, and only after wood, forage and hay.
- **Never under trees.** `put_stones` lays them only where there is no canopy.
- **Built over.** A building placed on stones paints over them. The stones are lost unmined, and the chunk counts are put right the next time the chunk is searched.
- **The tree map, for comparison:** a packed `u16` to each `TREE_CELL` (5 px) square. It is made again from the seed on loading, with only `tree_edits` saved. Builders fell a site's trees before building (`clear_site`, `site_tree`, `Building::trees`).

## The plan

### 1. The stone map (`world.rs`)

- **One stone to each `STONE_STEP` square at most** (the grid `scatter_stones` already uses), packed in a `u16`:
  - its place in the square (4 + 4 bits);
  - its size, 1 to 5, which is the units it gives;
  - whether it is still there.
- **Saved like the tree map.** `World::stones: Vec<u16>` is made from the seed (`#[serde(skip)]`). `stone_edits: BTreeMap<u32, u16>` is saved and laid back on loading.
- **Drawn as now.** The stone's pixels are still stamped as `C_STONES` cover from the map. A stone's radius follows its size, so the look stays as it is.
- **Under trees.** In forest a stone has a third of the chance it would have on the same ground in the open. Its pixels are stamped under the canopy, and the crowns are drawn over them.
- **A stone is gone** when it is mined, or when it is built over (its cover pixels taken by a building or a road).
- **The old helpers go.** `stones_left`, `chunk_stones` and `stone_lists` give way to counts kept per chunk of the stone map. The search (`find_stones`) then looks over stones, not pixels.
- **Old saves.** A save without `stone_edits` (the lenient reader gives an empty map) has a stone counted gone when its middle pixel is no longer `C_STONES` in the saved cover. Those pixels were picked up or built over before.
- **`MAP_TURN` 5.** The stones under trees are new to a seed's map.

### 2. Mining (`npc.rs`, `wild.rs`)

- **`pick_stones` becomes mining.** The villager walks to the stone's middle, works at it a while for each unit (`STONE_MINE_TICKS` a unit), takes them all up (1 to 5, one load) and carries them to a store.
- **The stone is then gone.** Its cover pixels are cleared and its square is marked in `stone_edits`.
- **Under a tree.** It is mined the same way: the villager walks in under the crowns, as foresters do.

### 3. Keep 20 in store (`npc.rs`)

- **`STONE_KEEP` 20 (config).** While the stores hold less stone than this, an idle villager's first odd job is to mine the nearest stone in reach of the hall or a forester's hut. That comes ahead of wood, forage and hay.
- **Above 20, as now.** Stone stays an odd job after the others while under `odd_job_aim`.

### 4. Building sites (`npc.rs` `clear_site`, `mod.rs`)

- **A site on stones is cleared of them.** Placing a building over stones no longer paints them over. The site notes that it has stones to clear (as `Building::trees`; a new `stones` flag, missing in old saves and so false).
- **(Since 2026-12-04 the stones are cut at once as the building is placed, `Game::clear_stones`; the rest of this section is as it was planned.)**
- **After the trees.** Once the trees are down, the builders mine the site's stones one by one (`site_stone`, beside `site_tree`).
- **Where the stone goes.** First toward the building's own stone cost:
  - into its store, for a building that keeps stock;
  - otherwise into its goods.
- **The rest** is left in a pile on the site for the haulers (`b.goods`, carried out as a workplace's yard is).
- **Roads, walls and moats.** These are drawn over loose stones as now. Their pixels take the stones away unmined, since a road is not a site that waits.

### 5. Tests

- **The map.** A map's stones are made the same from the seed every time. Mined ones stay gone through a save and load.
- **Mining.** An idle villager mines a stone of size *n*, carries *n* to the store, and the stone is gone.
- **The 20 floor.** With 10 stone in store and wood short too, idle villagers mine stone first. With 30, wood comes first.
- **Under trees.** Some stones lie under the canopy on a forest map, and they can be mined.
- **A site on stones.** It is not built until its stones are mined. Its stone cost is met from them, and the rest ends up in a store.
- **An old save.** A reference save from before (`tests/saves`) loads with its picked-up stones still gone.

### 6. Docs

- **`gameplay.md`:** loose stones, odd jobs, sites.
- **`architecture.md`:** the stone map next to the tree map.
- **`save-load-plan.md` / the save notes:** `stone_edits`.
