# The alien fights

How the whole-run bot does against the run's aliens (`src/run_sim/aliens.rs`,
2026-12-25) in The proof and Freedom: a body that got to that floor, healed,
with the mulch it had, and random alien parts fitted (3 and 6). The two aliens
of The proof share twice the budget of the floor's mutant guardian, as much as
a boss has; the three of Freedom share 3.5 times that. 96 fights a row.

`RUN_STYLES=0,1 ALIEN_FLOORS=5,10 RUN_N=96 cargo test --release sim_aliens --
--ignored --nocapture`

| player | after floor | fight | lost % | stuck % | median turns if won | 9 in 10 under |
|---|---|---|---|---|---|---|
| builder | 5 | The proof | 8.3 | 2.1 | 39 | 91 |
| builder | 5 | Freedom | 26.0 | 1.0 | 53 | 108 |
| builder | 10 | The proof | 11.5 | 3.1 | 40 | 80 |
| builder | 10 | Freedom | 10.4 | 3.1 | 57 | 143 |
| casual | 5 | The proof | 26.0 | 7.3 | 59 | 164 |
| casual | 5 | Freedom | 35.4 | 2.1 | 80 | 355 |

- **The proof is about as hard as a boss, Freedom harder on floor 5**
  (`bosses.md`: over all nine types the builder loses 15.3% on floor 5 and
  17.3% on floor 10, the casual bot 19.8% on floor 5). On floor 10 the builder
  loses as few of either; a share is only good to about 8 points.
- **Freedom's number is steep.** At 3 guardians the saucer was no harder than
  The proof (the builder lost 7.3% on floor 5, the casual bot 28.1%), since its
  aliens arrive one after another. At 4 it was a wall (37.5% and 49.0%).
- **They take longer than a boss** (a median of 19 to 36 turns for the
  builder by type, 26 to 42 for the casual bot on floor 5): an alien's limbs
  are only knocked out, and mostly the core ends it.
- **No fight gets stuck any more.** Since 0.7.4 armour gives way after 50 turns
  without progress (`src/game/drawn_out.rs`, 2026-12-26). In 768 fights after
  floor 4, with a bot that never gives up on an alien, 18 got stuck before and
  none after. The mist came in 58 of them (8%): 48 won, 10 lost. Fights lost
  went from 138 to 131.
- The bot doesn't know what a core is, so it never aims at one. A player who
  watches for the shudder should do better.

## Final offer

The builder against the condemned prisoner, with six alien parts (0.7.10,
2026-12-27). Chig wants a strong player to lose about half of these fights.
96 fights a row, so a share is good to about 10 points.

`RUN_STYLES=0 ALIEN_FLOORS=10,13,15,18,20 ALIEN_FOES=prisoner RUN_N=96 cargo
test --release sim_aliens -- --ignored --nocapture` (an hour to play down to
floor 20 the first time, then a minute with `BOSS_POOL`)

| after floor | lost % | stuck % | median turns if won | 9 in 10 under |
|---|---|---|---|---|
| 10 | 53.1 | 0.0 | 53 | 123 |
| 13 | 44.8 | 0.0 | 46 | 69 |
| 15 | 46.9 | 0.0 | 44 | 81 |
| 18 | 49.0 | 1.0 | 47 | 118 |
| 20 | 56.2 | 1.0 | 44 | 77 |

- **A budget alone doesn't make it hard.** Worth three guardians and nothing
  more, the prisoner won 17.7% after floor 15 and 8.3% after floor 20. Four
  times that budget only made the fight longer (25.0%), since past its last
  part an alien gets nothing but HP.
- **Nor does more damage**: at three times the damage it won 18.8%. Its blows
  had the least chance there is to land (5%) on a body with this many legs,
  which also acted almost three times as often.
- **So its accuracy and speed grow with the floor** (`Conqueror::prowess`):
  accuracy by the floor's number, speed by 21 a floor past the seventh, and
  double damage. Nothing was measured
  past floor 20.
