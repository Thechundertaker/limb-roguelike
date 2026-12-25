# Feeding the floor

The whole-run bot on floors 5 to 10, unfed and fed to each level
(`src/run_sim/feeding.rs`, 2026-12-25). 96 games a floor. Every row starts from
the same bodies, those that got to the stairs of floor 4, and feeds floor 5
and floor 10 to its level. A body that can't pay is lent the mulch.
Played when arthropod, mundane and undead bosses had their gimmicks and the
other types had none yet, and before a fed boss wore alien parts.

`RUN_N=96 cargo test --release sim_feeding -- --ignored --nocapture`

Score is what is made from floor 5 on. The mean counts a game that ends on a
floor as scoring nothing there, so it is a little low.

| player | level | past floor 9 % | past floor 10 % | score of those who got past 10 | mean score, deaths counted | could pay at 5 % | could pay at 10 % |
|---|---|---|---|---|---|---|---|
| builder | unfed | 78 | 62 | 2681 | 2120 | - | - |
| builder | 1 | 55 | 38 | 3273 | 1870 | 100 | 100 |
| builder | 2 | 35 | 24 | 4159 | 1530 | 100 | 100 |
| builder | 3 | 25 | 17 | 5413 | 1450 | 100 | 100 |
| casual | unfed | 79 | 75 | 2714 | 2140 | - | - |
| casual | 1 | 56 | 47 | 3398 | 1930 | 77 | 95 |
| casual | 2 | 42 | 33 | 4164 | 1740 | 41 | 68 |
| casual | 3 | 31 | 26 | 5473 | 1760 | 9 | 49 |

Lost % on each floor:

| player | level | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|
| builder | unfed | 13.8 | 2.1 | 3.1 | 3.2 | 2.1 | 20.0 |
| builder | 1 | 33.3 | 2.1 | 6.2 | 7.4 | 3.1 | 31.2 |
| builder | 2 | 55.2 | 7.4 | 4.2 | 8.3 | 3.2 | 32.3 |
| builder | 3 | 63.5 | 15.6 | 8.4 | 5.3 | 5.2 | 33.3 |
| casual | unfed | 20.2 | 1.1 | 0.0 | 0.0 | 0.0 | 5.2 |
| casual | 1 | 37.5 | 5.3 | 2.1 | 0.0 | 3.2 | 15.8 |
| casual | 2 | 51.0 | 10.5 | 3.2 | 0.0 | 2.1 | 20.2 |
| casual | 3 | 63.2 | 6.2 | 5.4 | 1.1 | 4.3 | 16.7 |

Strength leaving each floor, of those who survived (1 = a plain human):

| player | level | 5 | 6 | 7 | 8 | 9 | 10 |
|---|---|---|---|---|---|---|---|
| builder | unfed | 72 | 95 | 117 | 153 | 172 | 181 |
| builder | 1 | 71 | 91 | 122 | 145 | 167 | 170 |
| builder | 2 | 78 | 88 | 111 | 136 | 159 | 175 |
| builder | 3 | 74 | 92 | 120 | 155 | 171 | 196 |
| casual | unfed | 51 | 71 | 90 | 110 | 133 | 138 |
| casual | 1 | 54 | 75 | 91 | 113 | 127 | 138 |
| casual | 2 | 59 | 71 | 96 | 114 | 136 | 147 |
| casual | 3 | 56 | 80 | 96 | 113 | 133 | 143 |

- **Better gear does not snowball.** Bodies on fed floors leave them as strong
  as on unfed ones: within a tenth on nearly every floor, up or down, for both
  players, picks included. So gear stays part of the reward.
- **The boss is where feeding kills.** Level 1 roughly doubles the losses on
  floor 5, level 3 brings them above 60%. On floor 10 a level costs the builder
  about 12 points more, whatever the level.
- **The four floors after it stay mild.** Those who beat a fed boss lose 0 to 16%
  a floor, most of it on floor 6, and are back near the unfed losses by floor 8.
- **The price holds back the casual player only.** Three in four can pay for
  level 1 on floor 5, two in five for level 2 and one in eleven for level 3. The
  builder can always pay for all three and still holds over 10,000.
- **It is a gamble, not a gain.** Whoever gets through scores about twice as much
  at level 3, but so many die on floor 5 that the mean score up to floor 10 is
  lower at every level than unfed.

How far to trust it: about 10 points either way on a floor's losses, 5 where few
die. Strength counts damage and endurance, so an affix that only causes a
status or gives mulch doesn't show in it. The bot doesn't flee, doesn't choose the easier of the two bosses and doesn't
decide by its strength whether to feed, as a player would.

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
