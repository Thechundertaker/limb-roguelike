# Boss fights

How the whole-run bot does against the bosses of floors 5 and 10
(`src/run_sim/bosses.rs`, 2026-12-25), with a budget of twice the mutant
guardian's and heads of at least 30 + 10 x floor max HP. 96 fights a row, each
with a body that got to that floor. Two bosses are on offer; the bot takes one
at random.

`BOSS_FLOORS=5,10 RUN_STYLES=0,1 RUN_N=96 cargo test --release sim_bosses --
--ignored --nocapture`

Turns are those with the gate shut, in the fights that were won.

| player | floor | lost % | stuck % | median turns | 9 in 10 under | longest |
|---|---|---|---|---|---|---|
| builder | 5 | 13.5 | 0 | 22 | 52 | 411 |
| casual | 5 | 22.9 | 1.0 | 30 | 75 | 671 |
| never changes the body | 5 | 54.2 | 3.1 | 49 | 260 | 1455 |
| builder | 10 | 10.4 | 0 | 24 | 55 | 3853 |
| casual | 10 | 5.2 | 0 | 44 | 226 | 3731 |

- **A boss floor is much harder than the floors around it.** An ordinary
  floor 5 costs the same three players 1.7, 3.4 and 25.1% (v0.5.11).
- **Many heads don't make a slog.** Median turns are the same with four or
  more heads as with two or three (builder, floor 10: 24 and 28; casual: 41
  and 56), and at floor 10 those bosses are lost to less often.
- **Nearly every boss has many heads.** Of 600 bosses on floor 5, 7 had one
  head, 136 two, 272 three and 185 four or more; on floor 10 most have three
  to five. An extra head is the cheapest way to spend a big budget. Their
  heads add up to 250 HP on floor 5 and 531 on floor 10.
- **The long fights are mostly the bot's.** Traced: a casual body lashing a
  regenerating head for 2 a turn from afar, and a builder chasing a flying
  boss that shoots round the pillars. A player would walk up, or throw.
- **One kind may be a real stalemate.** A boss that knocks you back every turn
  without getting through your armour keeps a player who only has blows
  away for good, with the gate shut (one of 96 casual fights on floor 5).
