# Bonuses in place of happiness (plan)

Status: built 2026-12-03 - villagers' bonuses and flat house prices first, then soldiers' ale and
the company's summary. The owner's answers are at the end. The owner: happiness goes, also from the top bar; each
villager gets bonuses directly, shown in their window. The house designs he asked to see are a
page of their own (the game's renders of every layout at every tier).

## What happiness does today

Measured in three towns of their own (2,048 px, seeds 1, 3 and 7, no raids) up to day 32, the end
of the first winter:

- No household was unhappy on any day looked at, and nobody moved away. From day 12 on 87-100% of
  the houses were happy.
- So it works as a fixed bonus: about 9% faster work, 1.36 to 1.45 times the newcomers, and
  half again the children in the happy houses.
- An alehouse near the home gives 5% more, whether its people drink or not.
- 0-4% had a warm coat on day 32, 95-100% a plain one.
- Stores on day 32: 291-379 stone, 68-82 bricks.

**Taken out with no replacement the town would get about 30% fewer newcomers.** So the averages become
fixed: newcomers x1.4, children x1.5, and `BASE_PACE` 0.9 becomes 1.0.

## The owner's rules, and what each needs

| Rule | Needs |
|---|---|
| Winter walking: no coat -20%, coat -10%, warm coat 0% | No new goods: "clothes" is renamed coat, "coat" warm coat. Nearly everyone walks 10% slower the first winter (0% today) |
| A coat is changed for a warm one when there is a chance | The weaver makes warm coats only of leather the armour leaves, and nobody in a plain coat counts as wanting one. Both change. Those with no coat choose first |
| Soldiers lose nothing in winter | So already |
| Alehouse in the past 3 days: +5% work | Only a fixed third of the grown-ups ever goes. A different third each evening: everyone once in 3 days, as many seats as now |
| Soldier with ale in the past 3 days: +10% damage | Soldiers never drink today (the bonus is for an alehouse near the garrison). Ale is carried to the garrison and camp with the meals, a mug at supper |
| And bowmen's arrows 1 px/s faster | Arrows fly 120 px/s: 1 more cannot be seen. Proposed: 1 px a *tick*, 120 to 140 px/s |
| All of it in the window | Villagers have one. Soldiers do not (a click picks the company): the same window for the soldier clicked, beside the company's panel |

The old ale bonuses (the town's share of drinkers, the alehouse near a home or garrison) go.

## Houses

A tier is a new roof and nothing else. Proposed: a flat price and no other condition.

| | Today | Cottage | Town house |
|---|---|---|---|
| To shingles | 10 wood, after 8 happy days | 10 stone | 20 stone |
| To tiles | 10 bricks, after 8 happy days | 10 bricks | 20 bricks |

The villagers upgrade on their own while the stores hold more than the sites need. The tier's work
bonus stays (5% and 10%), shown in the window of everyone who lives there.

## More bonuses, from what is in the game

Food variety, the fire pit and safety count for nothing once happiness is gone.

1. **Hungry:** -10% work after a day without a meal.
2. **Varied food:** +5% work with three kinds of food in the house's pantry.
3. **Fire pit:** +5% walking the day after an evening by the fire.
4. **Grief:** -10% work for 3 days when the dead kill one of the household. Not recommended: it
   punishes a town already losing.

Other games: in Manor Lords a house's level asks for goods and services (clothing, ale, food of
several kinds); in Banished a warm coat takes both leather and wool and keeps its wearer out longer.

## Phases

1. Happiness out, the averages fixed; coats, ale and the villager's window.
2. Soldiers' ale and their company's summary.
3. Flat house prices.
4. The further bonuses the owner picks.

## The owner's answers (2026-12-03)

> 1: 20px/s 2: ale to towers and there kitchen tent, and they can go to ale house during the nights
> if safe 3: do a summary for the company 4: yes 5: do hungry, food varierity, firepit speed

1. Arrows of a bowman with ale fly 20 px/s faster (120 to 140).
2. Ale is carried to the towers and the camps' kitchen tents; soldiers at home go to the alehouse at
   night when it is safe.
3. A summary of the company in its panel, not a window for each soldier.
4. The flat prices above, seen to by the villagers.
5. Hunger, varied food and the fire pit; no grief.

Later the same day: tiles +5% work, shingles none; a house burns 15% less fuel under shingles and 30%
less under tiles; a lump of coal heats like two logs (three before).
