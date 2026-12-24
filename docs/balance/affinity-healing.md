# Healing from elemental affinity (measured on v0.5.11)

A hit of an element heals the part it lands on once the body's score against
that element is 34 or more (`SCORE_STEP`, 3% a point; it was 20 before
2026-12-19). This is about that rule, not the Element-fed extras.

## Nobody gets there

From the whole runs in `whole-runs.md`, 240 games a floor:

- **Player.** The best score a body has against any of the five elements is 1
  to 3 (median) on every floor. The casual player, whose bodies get largest,
  has 20 or more in at most 1.7% of games on a floor. One body in all the runs
  reached 34, and no hit ever healed it. The bot doesn't collect one element on
  purpose; a person could.
- **Creatures.** None on floors 1 and 2 (0.00%), 0.2% on floor 4 and 0.7 to
  0.8% on floor 8 have 34 or more against some element. Under 2% of the
  player's hits heal a creature (Element-fed creatures included), for at most
  5 HP a floor. That doesn't make creatures unkillable.

## What it would be worth

The player who never changes the body, given affinity for one element for free
(each game a different one of the five), on the same survivors and seeds, 400
games a cell:

| affinity given | lost % on floor 4 | lost % on floor 7 | HP healed a floor (4, 7) | damage taken for each 100 aimed (4, 7) |
|---|---|---|---|---|
| 0 | 31.0 | 17.6 | 0, 0 | 102, 106 |
| 20 | 32.4 | 17.7 | 0, 0 | 106, 110 |
| 34 | 34.3 | 20.4 | 0.2, 0.8 | 104, 112 |
| 50 | 35.8 | 22.8 | 3.5, 1.6 | 112, 140 |

**Stacking one element doesn't help, and at 50 it probably hurts** (5 points on
both floors; a cell is good to about 5).

- Every element resists two others and is weak to two. At 34, two elements do
  nothing and two do double damage; a second element only moves which. The sum
  over the five is always zero.
- About half the damage aimed at the player carries no element.
- At 34 a hit heals 2% of its damage, at 50 half of it, and only what the
  struck part is missing. Healing as much as the hit would have hurt takes 67.

The rule is harmless as it stands. If affinity is meant to be a build worth
aiming for, the double damage from the other two elements is what stops it.

The code is not in the repo: the affinity was given by a temporary change
(`trial-rules-0.5.11.diff` in the project files, test `sim_affinity`).
