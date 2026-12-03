# A yard's and barn's card (2026-12-03)

The owner, 2026-12-02: "rework the inventory of the storage yard window ... a tighter design", with
a box a good; and 2026-12-03: "i want the inventory menu to be like the "statistics", but we can
have 2 columns", with a target a good in place of what the store gathers and sends away. Rules in
`gameplay.md`, *Ticked goods* and *Targets*. From the headless `ui` scenario (`--size 2048`).

| Picture | What it shows |
|---|---|
| `before.png` | Before 2026-12-02: the goods as a grid of large icons, a figure and a fill bar each (`card_held`). |
| `yard_and_barn.png` | Now (`card_held`): the storage yard's card, the barn's held beside it. Capacity and health, CHECK ALL (pressed in: every good ticked) and CLEAR, then the goods two side by side - a box, the icon, what is here, and the target between - and + (red: the barn holds less). |
| `barn_forbidden.png` | The barn with a good unticked (`card_store_forbidden`): forage's box empty and its icon dimmed, neither CHECK ALL nor CLEAR pressed in. |
| `soldiers_stores.png` | The armory, the arrow supply and the explosive storage (`card_armory`, `card_arrow_supply`, `card_explosive_storage`), the same since 2026-12-03. |
