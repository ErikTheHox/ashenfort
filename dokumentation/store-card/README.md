# A yard's and barn's card (2026-12-02)

The owner: "rework the inventory of the storage yard window ... a tighter design more like the
top menus list of items, can use up to 2 columns ... a button to disable/allow all, then ability
to disable individual input ... the same thing to the barn". Rules in `gameplay.md`, *Forbidden
goods* and *What a store gathers and sends away*. From the headless `ui` scenario (`--size 2048`).

| Picture | What it shows |
|---|---|
| `before.png` | Before: the goods as a grid of large icons, a figure and a fill bar each (`card_held`). |
| `yard_and_barn.png` | After (`card_held`): the storage yard's card held, the barn's beside it. Capacity and health, then ALLOW ALL (pressed in: nothing forbidden) and FORBID ALL, then the goods under their groups as lines two side by side - a box, the top bar's icon, the name, what is here, the gather/send mark. |
| `barn_forbidden.png` | The barn with two goods forbidden (`card_store_forbidden`): forage's box empty and its line dimmed, no mark (it is sent away), and neither ALLOW ALL nor FORBID ALL pressed in. |
