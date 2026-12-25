# Feeding the floor

The whole-run bot on floors 5 to 10, unfed and fed to each level
(`src/run_sim/feeding.rs`, 2026-12-25). 96 games a floor. Every row starts from
the same bodies, those that got to the stairs of floor 4, and feeds floor 5
and floor 10 to its level. A body that can't pay is lent the mulch.
Played on 0.7.0, with every boss gimmick and the alien parts in. An alien
fight that is due counts toward the floor below it. A bug that let a few fed
bosses drop stars on the player before the gate was fixed after these runs.

`RUN_N=96 cargo test --release sim_feeding -- --ignored --nocapture`

Score is what is made from floor 5 on. The mean counts a game that ends on a
floor as scoring nothing there, so it is a little low.

| player | level | past floor 9 % | past floor 10 % | score of those who got past 10 | mean score, deaths counted | could pay at 5 % | could pay at 10 % |
|---|---|---|---|---|---|---|---|
| builder | unfed | 79 | 65 | 2728 | 2170 | - | - |
| builder | 1 | 59 | 45 | 3424 | 2050 | 100 | 100 |
| builder | 2 | 38 | 25 | 4137 | 1620 | 100 | 100 |
| builder | 3 | 25 | 15 | 5438 | 1420 | 100 | 100 |
| casual | unfed | 75 | 71 | 2688 | 2020 | - | - |
| casual | 1 | 51 | 45 | 3425 | 1780 | 77 | 88 |
| casual | 2 | 37 | 31 | 4061 | 1540 | 41 | 70 |
| casual | 3 | 21 | 16 | 5539 | 1240 | 9 | 47 |

Lost % on each floor:

| player | level | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|
| builder | unfed | 11.6 | 2.1 | 7.3 | 1.0 | 1.0 | 17.0 |
| builder | 1 | 32.3 | 6.2 | 1.0 | 4.2 | 2.1 | 24.2 |
| builder | 2 | 54.2 | 5.2 | 6.2 | 1.0 | 6.2 | 33.7 |
| builder | 3 | 66.7 | 9.4 | 7.4 | 7.3 | 4.2 | 38.5 |
| casual | unfed | 23.4 | 1.1 | 0.0 | 0.0 | 1.1 | 5.3 |
| casual | 1 | 42.7 | 5.2 | 2.1 | 2.2 | 1.1 | 12.8 |
| casual | 2 | 55.2 | 9.4 | 3.1 | 4.3 | 2.1 | 16.7 |
| casual | 3 | 70.8 | 13.7 | 8.4 | 2.1 | 6.4 | 24.5 |

Strength leaving each floor, of those who survived (1 = a plain human):

| player | level | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|
| builder | unfed | 72 | 88 | 109 | 145 | 173 | 173 |
| builder | 1 | 74 | 88 | 113 | 132 | 179 | 190 |
| builder | 2 | 74 | 97 | 116 | 140 | 179 | 199 |
| builder | 3 | 74 | 88 | 104 | 143 | 168 | 185 |
| casual | unfed | 51 | 67 | 86 | 106 | 127 | 129 |
| casual | 1 | 53 | 72 | 94 | 111 | 140 | 150 |
| casual | 2 | 59 | 71 | 90 | 108 | 128 | 131 |
| casual | 3 | 56 | 70 | 85 | 103 | 126 | 132 |

- **Better gear does not snowball.** Bodies on fed floors leave them about as
  strong as on unfed ones, up or down by a sixth at most, for both players,
  picks included. So gear stays part of the reward.
- **The boss is where feeding kills.** On floor 5, level 1 takes the losses
  from 12 to 32% (builder) and from 23 to 43% (casual), level 3 to about 70%.
  On floor 10 they go from 17 to 39% and from 5 to 25%.
- **The four floors after it stay mild.** Those who beat a fed boss lose 1 to 14%
  a floor, most of it on floor 6.
- **The price holds back the casual player only.** Three in four can pay for
  level 1 on floor 5, two in five for level 2 and one in eleven for level 3. The
  builder can always pay for all three and still holds nearly 10,000.
- **It is a gamble, not a gain.** Whoever gets through scores about twice as much
  at level 3, but so many die on floor 5 that the mean score up to floor 10 is
  lower at every level than unfed.
- **The alien parts and the later gimmicks changed little.** Played before them,
  every number of the losses came out within 8 points of these.

How far to trust it: about 10 points either way on a floor's losses, 5 where few
die. Strength counts damage and endurance, so an affix that only causes a
status or gives mulch doesn't show in it. The bot doesn't flee, doesn't choose
the easier of the two bosses and doesn't decide by its strength whether to feed,
as a player would. It seldom takes an alien part, which works badly on a body
that isn't clever.

## Playing for the ending

The shortest way to win: feed floors 5 and 10 to level 3, pick all six alien
parts, wear them, and beat both alien fights. A bot that does nothing else
differently (`RUN_STYLES=8,9`), 96 games a floor, lost %:

`FEED_LEVELS=3 FEED_TO=11 RUN_STYLES=8,9 RUN_N=96 cargo test --release
sim_feeding -- --ignored --nocapture`

| player | boss on 5 | The proof | rest of the way to floor 10 | boss on 10 | Freedom | wins, of those who get to floor 5 |
|---|---|---|---|---|---|---|
| builder | 66.7 | 13.5 | 33 | 36.5 | 14.6 | about 10 |
| casual | 70.8 | 32.5 | 35 | 24.0 | 18.3 | about 8 |

- **It can be won, and it is a long shot.** The two fed bosses are the hard part,
  not the aliens. The casual player is lent most of the mulch here: 9% could pay
  for floor 5.
- **There is a slower, safer way.** One level a boss floor gives an alien part
  every five floors, and the parts wait: only the most worn at once counts.

## Alien parts on the boss

The fight on floor 5 alone, with every boss gimmick in, for the same bodies
with and without the boss's alien parts (`BOSS_FED=1 RUN_STYLES=0,1 RUN_N=288
cargo test --release sim_bosses -- --ignored --nocapture`, 2026-12-25).
288 fights a number, so each is good to about 5 or 6 points.

| player | level | lost % without them | lost % with them | median turns, without and with |
|---|---|---|---|---|
| builder | 1 | 29.9 | 31.6 | 26, 27 |
| casual | 1 | 36.5 | 42.0 | 34, 33 |
| builder | 3 | 55.6 | 68.8 | 24, 24 |
| casual | 3 | 60.8 | 72.2 | 33, 35 |

- **One part changes little, three make a hard fight harder**: about 12 points
  more fights lost at level 3.
- **The fights don't get longer**, and none got stuck on a part that can't be
  destroyed.
