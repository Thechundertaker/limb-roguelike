# Boss fights

How the whole-run bot does against each type of boss, with its arena and
gimmick, on floors 5 and 10 (`src/run_sim/bosses.rs`, 2026-12-25). 96 fights a
row, all unfed, each with a body that got to that floor, so a share is good to about 8
points either way.

`BOSS_TYPES=all BOSS_FLOORS=5,10 RUN_STYLES=0,1 RUN_N=96 cargo test --release
sim_bosses -- --ignored --nocapture` (`BOSS_SHOW=3` names the longest fights)

Turns are those with the gate shut, in the fights that were won. A fight is
stuck after 5,000 turns; for these tables also after a minute of computing.

## Floor 5

| boss | builder: lost % | stuck % | median turns | 9 in 10 under | casual: lost % | stuck % | median turns | 9 in 10 under |
|---|---|---|---|---|---|---|---|---|
| Arthropods: eggs hatch | 26.0 | 2.1 | 19 | 76 | 34.4 | 3.1 | 42 | 263 |
| Mundane animals: rage | 20.8 | 2.1 | 22 | 53 | 29.2 | 1.0 | 32 | 112 |
| Dinosaurs: charge | 9.4 | 0.0 | 22 | 66 | 14.6 | 1.0 | 26 | 155 |
| Mythic beasts: springs | 13.5 | 0.0 | 22 | 52 | 21.9 | 0.0 | 36 | 136 |
| Humanoids: weapon racks | 10.4 | 0.0 | 25 | 46 | 14.6 | 0.0 | 36 | 86 |
| Oddities: element plates | 15.6 | 0.0 | 20 | 45 | 14.6 | 1.0 | 30 | 94 |
| Dragons and serpents: breath | 11.5 | 0.0 | 23 | 44 | 12.5 | 0.0 | 35 | 97 |
| Undead: rises, calls the dead | 17.7 | 0.0 | 30 | 91 | 19.8 | 1.0 | 41 | 147 |
| Celestials: falling stars | 12.5 | 0.0 | 22 | 44 | 16.7 | 0.0 | 42 | 113 |
| all nine | 15.3 | | | | 19.8 | | | |

## Floor 10

| boss | builder: lost % | stuck % | median turns | 9 in 10 under | casual: lost % | stuck % | median turns | 9 in 10 under |
|---|---|---|---|---|---|---|---|---|
| Arthropods: eggs hatch | 20.8 | 1.0 | 22 | 73 | 6.2 | 0.0 | 60 | 239 |
| Mundane animals: rage | 33.3 | 0.0 | 25 | 50 | 14.6 | 2.1 | 43 | 216 |
| Dinosaurs: charge | 5.2 | 0.0 | 21 | 78 | 2.1 | 0.0 | 46 | 214 |
| Mythic beasts: springs | 15.6 | 1.0 | 21 | 57 | 7.3 | 0.0 | 56 | 246 |
| Humanoids: weapon racks | 21.9 | 1.0 | 27 | 54 | 7.3 | 1.0 | 51 | 171 |
| Oddities: element plates | 10.4 | 2.1 | 23 | 44 | 1.0 | 2.1 | 39 | 175 |
| Dragons and serpents: breath | 10.4 | 0.0 | 24 | 47 | 4.2 | 0.0 | 48 | 240 |
| Undead: rises, calls the dead | 17.7 | 2.1 | 36 | 96 | 10.4 | 2.1 | 93 | 578 |
| Celestials: falling stars | 20.8 | 0.0 | 29 | 65 | 12.5 | 0.0 | 60 | 215 |
| all nine | 17.3 | | | | 7.3 | | | |

- **Mundane animals and arthropods are the hardest**, dinosaurs the easiest.
  The bot smashes no eggs, drains no springs and empties no racks; it does
  step off marked tiles. A player who uses the arena should do better.
- **What the gimmicks add on floor 5** (the same fights with the arenas
  alone, before the fix below): the builder loses 5 to 7 points more to mundane
  animals, oddities and undead, and the casual player 10 more to mundane
  animals. The rest moved by 5 points or less, either way.
- **A mundane boss's rage was cut back for this.** At +8 speed and +1 damage a
  part, up to eight parts, it doubled the fights lost on floor 5 (builder 17
  to 34%, casual 20 to 44%). It is now +4 speed and +1 damage, up to four.
- **A boss that digs in never ended its fight.** Out of sight it lay in wait,
  came up next to the player, charged into the far wall and dug in again (5 of
  96 casual dinosaur fights on floor 10). It no longer digs in once the gate is
  shut.
- **No fight gets stuck any more.** The stuck ones above were armour stalemates.
  Since 0.7.4 armour gives way after 50 turns without progress
  (`src/game/drawn_out.rs`, 2026-12-26). In 1,728 fights on floor 5, with a bot
  that never gives up on the boss, 13 got stuck before and none after. The mist
  came in 71 of them (4%): 33 won, 38 lost. Fights lost went from 298 to 310.
- **Nearly every boss has many heads.** Of 600 bosses on floor 5, 7 had one
  head, 136 two, 272 three and 185 four or more: an extra head is the cheapest
  way to spend a big budget.
- **A boss floor is much harder than the floors around it.** An ordinary floor
  5 costs the builder 1.7% and the casual player 3.4% (v0.5.11).
