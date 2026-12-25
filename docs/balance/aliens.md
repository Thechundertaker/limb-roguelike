# The alien fights

How the whole-run bot does against the run's aliens (`src/run_sim/aliens.rs`,
2026-12-25), before their arenas exist: one bare room with four pillars, a
body that got to that floor, healed, with the mulch it had, and random alien
parts fitted. Two aliens share twice the budget of the floor's mutant
guardian, as much as a boss has; three share three times that. 96 fights a
row.

`RUN_STYLES=0,1 ALIEN_FLOORS=5,10 RUN_N=96 cargo test --release sim_aliens --
--ignored --nocapture`

| player | after floor | fight | lost % | stuck % | median turns if won | 9 in 10 under |
|---|---|---|---|---|---|---|
| builder | 5 | two aliens, 3 parts worn | 14.6 | 0 | 35 | 72 |
| builder | 5 | three aliens, 6 parts worn | 20.8 | 3.1 | 44 | 91 |
| builder | 10 | two aliens, 3 parts worn | 10.4 | 1.0 | 39 | 89 |
| builder | 10 | three aliens, 6 parts worn | 22.9 | 5.2 | 45 | 106 |
| casual | 5 | two aliens, 3 parts worn | 20.8 | 3.1 | 61 | 162 |
| casual | 5 | three aliens, 6 parts worn | 29.2 | 4.2 | 76 | 232 |

- **The first fight is about as hard as a boss, the second harder** (`bosses.md`:
  over all nine types the builder loses 15.3% on floor 5 and 17.3% on floor
  10, the casual bot 19.8% on floor 5). So the budgets of
  2 and 3 guardians stand.
- **They take longer than a boss** (a median of 19 to 36 turns for the
  builder by type, 26 to 42 for the casual bot on floor 5): an
  alien's limbs are only knocked out, and mostly the core ends it.
- **The stuck fights are the bot's.** Two were traced: an armoured player and
  an armoured alien that hardly hurt each other, until the bot gives up on it
  and waits.
- The bot doesn't know what a core is, so it never aims at one. A player who
  watches for the shudder should do better.
