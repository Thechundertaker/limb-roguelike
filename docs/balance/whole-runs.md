# Whole runs, floor by floor

A bot plays real runs through the public game API (`src/run_sim.rs`): it
explores every room, fights, gathers mulch and gear, heals between fights,
grafts, evolves, kills the guardian last and takes the stairs. The game today is
0.7.0. The trials below it are older and are compared with their own version.

    RUN_STYLES=1 RUN_FLOORS=10 RUN_N=160 cargo test --release sim_runs -- --ignored --nocapture

Each floor is played `RUN_N` times by bodies drawn from those that survived
the floor above. "Lost %" is the chance to die on a floor for someone who
reached it. Games that end stuck are left out (0 to 3% of a floor's games, up to
10% for the player who never changes the body).

## The game today (0.7.0, 160 games a floor)

Lost % on each floor, all unfed (`feeding.md` has fed floors). Floors 5 and 10
are boss floors:

| player | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 | reach floor 5 | get past floor 10 |
|---|---|---|---|---|---|---|---|---|---|---|---|---|
| builder: weighs every change to the body | 40.3 | 2.5 | 0.0 | 2.5 | 10.6 | 3.1 | 1.9 | 0.6 | 2.5 | 19.0 | 57 | 38 |
| casual: picks parts by points, spare mulch on limbs | 53.8 | 23.8 | 18.8 | 8.8 | 22.2 | 2.5 | 0.0 | 0.6 | 0.6 | 4.4 | 26 | 19 |
| never changes the body, uses gear and healing | 45.6 | 41.2 | 34.8 | 26.8 | 63.1 | 19.7 | 15.0 | 23.8 | 19.5 | 59.7 | 15 | 1.0 |

Strength going into each floor (1 = a plain human; the bot's own estimate from
damage and endurance):

| player | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|---|---|---|
| builder | 0.5 | 9.7 | 27 | 42 | 60 | 64 | 84 | 105 | 128 | 153 |
| casual | 0.5 | 3.9 | 9.8 | 22 | 44 | 54 | 71 | 90 | 114 | 132 |
| never changes the body | 0.5 | 1.2 | 2.5 | 4.2 | 6.2 | 8.8 | 9.8 | 13 | 18 | 20 |

- **The boss floors are the new hard spots.** Floor 5 costs the builder 11% and
  the casual player 22%, where the ordinary floor 5 cost 2 and 3%. The floors
  between two bosses stay as easy as they were: 0 to 3%.
- **A boss is a wall for someone who never changes the body**: 63% are lost on
  floor 5.
- **Floor 1 is still the hardest for a player who grows.** Most deaths there are
  to the loner and the medium types, few to the guardian. The casual player
  lost 54% here and 45, 49 and 47% on three other sets of seeds (400 games each).
- **Why the floors between stay easy:** budgets buy creatures health and
  numbers, hardly any accuracy or damage.
- **Mulch piles up.** The casual player gains about 900 on floor 1 and
  11,000 on floor 8. Healing costs 80 to 190 on an ordinary floor. The builder
  holds 43,000 unspent after floor 8.

## Creatures that hit harder from floor 4 (v0.5.11, 240 games a floor)

A trial rule, not in the game: creatures get the same amount more accuracy and
damage on every floor from floor 4 on, the first step on floor 4 itself. Floors
1 to 3 stay as they are. The steps add up: with +2 and +40%, a creature on floor
8 has +10 accuracy and three times its damage. Every row starts from the
unchanged game's survivors of floor 3. Lost % on each floor:

| player and trial | 4 | 5 | 6 | 7 | 8 | reach floor 8 |
|---|---|---|---|---|---|---|
| casual, no change | 8.5 | 3.4 | 0.4 | 1.7 | 0.8 | 29 |
| casual, +2 accuracy and +40% damage a floor | 16.3 | 8.0 | 3.4 | 3.0 | 5.1 | 24 |
| casual, +3 accuracy and +80% damage a floor | 16.8 | 10.9 | 5.4 | 5.1 | 5.1 | 22 |
| builder, no change | 1.2 | 1.7 | 1.7 | 0.4 | 2.5 | 65 |
| builder, +2 accuracy and +40% damage a floor | 5.4 | 2.1 | 4.2 | 6.3 | 6.7 | 57 |
| builder, +3 accuracy and +80% damage a floor | 5.0 | 6.3 | 9.6 | 11.3 | 10.8 | 49 |
| never changes the body, no change | 31.0 | 25.1 | 18.8 | 16.0 | 14.3 | 9 |
| never changes the body, +2 accuracy and +40% damage a floor | 48.1 | 55.8 | 63.4 | 66.5 | 76.6 | 0.7 |

- **+2 and +40% puts some risk back, but the deep floors stay easy for a body
  that grows**: 2 to 8% lost a floor on floors 5 to 8, up from 0 to 3%.
- **+3 and +80% makes the builder's floors get harder as they go**, from 5% on
  floor 4 to 11% on floors 7 and 8. The casual player levels off at 5%.
- For the casual player floor 4 becomes the hard one (8.5 to about 16%). After
  it the body grows faster than the creatures do.
- **Someone who never changes the body can't go deep any more**: about half die
  on floor 4 and three in four on floor 8.
- Starting at floor 4 does leave floors 2 and 3 alone, where the older trial
  below hit the casual player hardest.

## Other trials (v0.5.8, 160 games a floor, 6 floors)

Trial rules, not in the game. Lost % on each floor:

| player and trial | 1 | 2 | 3 | 4 | 5 | 6 | reach floor 6 |
|---|---|---|---|---|---|---|---|
| casual, no change (240 games) | 43.8 | 30.1 | 18.6 | 11.8 | 2.9 | 1.7 | 27 |
| casual, budgets grow 20% a floor from floor 3 (no 3 to 4 step) | 47.5 | 30.8 | 22.0 | 16.4 | 2.5 | 1.9 | 23 |
| casual, budgets grow 50% a floor from floor 3 | 47.5 | 30.8 | 22.0 | 15.6 | 3.8 | 1.3 | 23 |
| casual, 30% of the mulch | 53.8 | 49.7 | 30.2 | 17.1 | 3.8 | 3.1 | 13 |
| casual, each leg past two gives 0.6x the evasion of the one before | 45.6 | 33.8 | 23.4 | 17.2 | 5.8 | 2.5 | 22 |
| casual, creatures +1 accuracy and +15% damage per floor past 1 | 42.5 | 35.6 | 25.6 | 17.0 | 6.9 | 4.5 | 21 |
| casual, creatures +2 accuracy and +40% damage per floor past 1 | 42.5 | 38.8 | 40.0 | 20.4 | 8.9 | 5.1 | 15 |
| builder, no change (240 games) | 31.4 | 1.7 | 0.8 | 1.2 | 1.7 | 2.5 | 65 |
| builder, both the leg rule and +1 accuracy, +15% damage | 27.8 | 5.6 | 1.3 | 2.5 | 8.2 | 3.1 | 60 |
| builder, creatures +2 accuracy and +40% damage per floor past 1 | 25.5 | 3.8 | 6.2 | 6.2 | 8.8 | 13.1 | 58 |
| builder, rests to full health instead of moving on | 30.8 | 2.5 | 0.6 | 1.3 | 2.5 | 0.6 | 65 |
| builder, straight to the stairs | 34.8 | 7.7 | 3.2 | 2.5 | 2.5 | 1.9 | 55 |

The two growth rows only differ from the unchanged game from floor 4 on, so
their floors 1 to 3 are the same game on fewer seeds: that gap (up to 4
points) is the noise.

- Bigger budgets, less mulch and weaker leg evasion leave the deep floors
  easy: under 6% lost on floors 5 and 6.
- Only creature accuracy and damage that rise strongly with depth made the
  builder's floors get harder as they go. Applied from floor 2 it also hits
  the casual player hardest on floors 2 and 3, where they are already weak.

### The limb rule (limbs held to -2x max HP)

| player | rule | 1 | 2 | 3 | 4 | 5 | 6 | reach floor 6 |
|---|---|---|---|---|---|---|---|---|
| casual | on | 43.8 | 30.1 | 18.6 | 11.8 | 2.9 | 1.7 | 27 |
| casual | off | 50.6 | 35.6 | 22.4 | 7.0 | 7.5 | 0.6 | 21 |
| never changes the body | on | 47.3 | 31.8 | 26.7 | 25.4 | 33.3 | 29.6 | 13 |
| never changes the body | off | 56.0 | 54.7 | 55.5 | 49.0 | 45.8 | 45.5 | 2.5 |

It matters most to a player who doesn't replace lost limbs. A limb is out of
use on 1 to 3% of turns.

Without gear, the player who never changes the body loses 55.3, 42.7, 43.9,
44.7, 43.4 and 43.9% (4.5% reach floor 6).

## Suggested; Chig chose to playtest first (2026-12-23)

None of the trials is in the game. If the deep floors turn out too easy in play:

1. Raise creature accuracy and damage from floor 4 on: +2 and +40% a floor for
   some risk, toward +3 and +80% if a strong body should be in danger on floors
   7 and 8.
2. Leave the floor 3 to 4 step, the 25% budget growth and the limb rule as they
   are.
3. Decide on floor 1 from play: it is the hardest floor here, but how well a
   person retreats and picks fights counts most there.

## How far to trust it

- The bot is a guess at a player. It clears whole floors, never forgets to
  heal and knows every rule, but it does not use terrain, retreat well or
  plan a build. Compare rows with each other; don't read them as Chig's odds.
- Early floors are good to about 6 points at 240 games and 8 at 160, though two
  sets of seeds came out 11 apart on floor 1. Deep
  floors draw on fewer distinct survivors than the count suggests.
- The floor 4 trial raises strikes and shots only, not auras, thorns or statuses.
- The strength numbers are the bot's estimate, not a win chance.
