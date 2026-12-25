# Whole runs, floor by floor (measured on v0.5.11)

A bot plays real runs through the public game API (`src/run_sim.rs`): it
explores every room, fights, gathers mulch and gear, heals between fights,
grafts, evolves, kills the guardian last and takes the stairs. No balance was
changed for these runs. The last two sections were played on v0.5.8.

    RUN_STYLES=1 RUN_FLOORS=8 RUN_N=240 cargo test --release sim_runs -- --ignored --nocapture

Each floor is played `RUN_N` times by bodies drawn from those that survived
the floor above. "Lost %" is the chance to die on a floor for someone who
reached it. Games that end stuck are left out (0 to 3% of a floor's games, up to
6% for the player who never changes the body).

## The game today (240 games a floor)

Lost % on each floor. Floor 5 was still an ordinary floor then; now it is a
boss floor, and `bosses.md` has its losses. All of these runs are unfed;
`feeding.md` has floors 5 to 10 with and without feeding, on the current game:

| player | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | reach floor 4 | reach floor 8 |
|---|---|---|---|---|---|---|---|---|---|---|
| builder: weighs every change to the body | 29.7 | 2.5 | 0.8 | 1.2 | 1.7 | 1.7 | 0.4 | 2.5 | 68 | 65 |
| casual: picks parts by points, spare mulch on limbs | 40.8 | 30.5 | 18.3 | 8.5 | 3.4 | 0.4 | 1.7 | 0.8 | 34 | 29 |
| never changes the body, uses gear and healing | 43.7 | 34.3 | 30.9 | 31.0 | 25.1 | 18.8 | 16.0 | 14.3 | 26 | 9.0 |
| the same on other seeds | 54.6 | 26.3 | 26.9 | 25.0 | 25.8 | 23.8 | 18.9 | 15.0 | 24 | 8.4 |

The same bot on the same seeds in v0.5.8:

| player | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 | reach floor 4 | reach floor 8 |
|---|---|---|---|---|---|---|---|---|---|---|
| builder | 31.4 | 1.7 | 0.8 | 1.2 | 1.7 | 2.5 | 0.8 | 1.7 | 67 | 63 |
| casual | 43.8 | 30.1 | 18.6 | 11.8 | 2.9 | 1.7 | 1.3 | 1.3 | 32 | 27 |
| never changes the body | 47.3 | 31.8 | 26.7 | 25.4 | 33.3 | 29.6 | 18.8 | 25.2 | 26 | 7.5 |

- **Nothing changed for a player who grows**: every difference is inside the
  noise.
- The player who never changes the body loses less on floors 5, 6 and 8, on both
  sets of seeds. That player lives off gear, so the item changes in v0.5.11 may
  be why, but v0.5.8 was measured on one set only.

Strength going into each floor (1 = a plain human; the bot's own estimate from
damage and endurance):

| player | 1 | 2 | 3 | 4 | 5 | 6 | 7 | 8 |
|---|---|---|---|---|---|---|---|---|
| builder | 0.6 | 9.4 | 25 | 39 | 56 | 73 | 88 | 108 |
| casual | 0.6 | 3.2 | 11 | 26 | 43 | 61 | 80 | 102 |
| never changes the body | 0.6 | 1.3 | 2.5 | 4.1 | 7.2 | 11 | 15 | 19 |

- **Floor 1 is the hardest floor for every player.** Most deaths there are to
  the loner and the medium types, few to the guardian.
- **Later floors get easier for anyone who grows.** From floor 5 on both
  growing players lose under 4% a floor.
- **The step from floor 3 to 4 does not show.** Losses fall or stay level.
- **Why:** budgets buy creatures health and numbers, hardly any accuracy or
  damage. From floor 1 to 8 the mean health of a type goes 26 to 109, while
  its accuracy goes 5.0 to 5.8 and damage a blow 1.8 to 2.9. The casual body
  meanwhile goes from 2 blows a bump to 12, and from evasion 4 to 20.
- **Mulch piles up.** The casual player gains about 1,100 on floor 1 and
  11,000 on floor 8. Healing costs 90 to 150 a floor. The builder holds
  51,000 unspent after floor 8.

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
