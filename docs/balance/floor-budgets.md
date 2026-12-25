# Floor and guardian budgets (current: v0.4.8)

The budgets in `FLOOR_BUDGETS` and `GUARDIAN_BUDGETS` came from these runs.
Replace this file when the budgets are re-tuned.

## Floors 2 and 3 easier, v0.4.8 (2026-12-21)

Chig asked for floor 2 about 25% easier and floor 3 about 12% easier. As with floor 1 in 0.4.6, "easier" is read as: the sim player loses that much less often, here to every kind of encounter (0.75x and 0.88x of the losses in 0.4.6). The same version made the player's limbs hold on to -2x their max HP and took tier 3 creatures off floors 1 and 2; both were in for the search, as were the re-priced creatures of 0.4.7.

| floor | low / medium / loner | guardian (mutant / swarm) | was |
|---|---|---|---|
| 1 | 4 / 6.5 / 10.5 | 12.5 / 27 | unchanged |
| 2 | 6.5 / 10 / 13.75 | 16.5 / 38 | 7.5 / 10.5 / 16, 20.5 / 46 |
| 3 | 9 / 12.5 / 18 | 22.5 / 49 | 9.375 / 13.125 / 20, 25.625 / 57.5 |
| 4+ | 1 + 25% per floor past 2, x 7.5 / 10.5 / 16 | the same, x 20.5 / 46 | unchanged |

Floors 4 and deeper keep their budgets because they grow from `FLOOR_GROWTH_BASE` / `GUARDIAN_GROWTH_BASE`, floor 2's old rows. So the step from floor 3 to floor 4 is now steeper than it was (loner 18 to 24, was 20 to 24).

Floors 1 and 2 are deliberately above the shared bands (`BAND_*` in `src/sim.rs`), so `sim_floors` marks most of their rows "too easy", and `sim_floor_search` / `sim_guardian_search` would suggest harder budgets. Use `sim_easier_search` to aim at a share of earlier losses instead.

`sim_floors` (300 floors of types, 40 fights a type), loss % in 0.4.6 and 0.4.8:

| encounter | F1 before | F1 after | F2 before | F2 after | F2 target | F3 before | F3 after | F3 target |
|---|---|---|---|---|---|---|---|---|
| low type alone | 0.1 | 0.1 | 1.3 | 0.9 | 1.0 | 4.2 | 3.5 | 3.7 |
| medium type | 4.0 | 4.0 | 10.6 | 7.2 | 7.9 | 21.1 | 18.8 | 18.6 |
| loner | 15.1 | 15.4 | 31.9 | 23.4 | 23.9 | 51.2 | 43.1 | 45.1 |
| guardian | 26.5 | 25.8 | 60.3 | 45.9 | 45.2 | 73.3 | 64.2 | 64.5 |
| guardian: mutant | 28.0 | 28.3 | 59.2 | 45.0 | 44.4 | 77.6 | 69.6 | 68.3 |
| guardian: swarm | 25.1 | 23.4 | 61.6 | 46.9 | 46.2 | 69.0 | 58.8 | 60.7 |
| room, first low type | 0.2 | 0.3 | 5.5 | 1.9 | 4.1 | 12.1 | 10.2 | 10.6 |
| room, second low type | 0.3 | 0.3 | 6.5 | 4.6 | 4.9 | 24.7 | 21.2 | 21.7 |
| room, third low type | 0.6 | 0.5 | 10.2 | 5.9 | 7.7 | 22.3 | 17.2 | 19.6 |
| room, a medium type | 4.2 | 4.0 | 10.6 | 7.8 | 8.0 | 36.5 | 31.7 | 32.1 |

- Floor 1 did not move measurably, although the limb rule is in: its fights are probably decided before a limb would have been lost for good.
- Guardian rows move by a few points between runs, because a change of the loner budget changes which type the guardian is made from.
- The sim player neither heals nor swaps parts between fights, so what the limb rule is worth over a whole run is not measured here: see `whole-runs.md`.

Rooms cost 2.5x (floor 2) and 2.75x (floor 3) the low budget, which is what set floor 3's low at 9: at 8 its rooms were about 40% easier.

Search (`sim_easier_search`, 200 types x 20 fights per budget, loss %; the picks were then nudged on whole floors with `sim_floors`):

- floor 2 low: 6: 0.6, **6.5: 1.2**, 7: 2.0; medium: 9.5: 5.5, **10: 6.9**, 10.5: 8.1; loner: 13.5: 21.5, **13.75 (between)**, 14: 23.6
- floor 2 mutant guardian: 16: 41.3, **16.5 (between)**, 17: 47.5; swarm guardian: 37: 42.0, **38 (between)**, 40: 44.0, 43: 51.5
- floor 3 low: 8: 4.5, **9: 5.7**, 9.5: 5.3; medium: 12: 16.2, **12.5: 17.6**, 13: 17.2; loner: 17.5: 42.4, **18: 41.9**, 18.5: 44.7
- floor 3 mutant guardian: 22: 65.9, **22.5 (between)**, 23: 69.7; swarm guardian: 46: 58.0, **49: 61.1**, 52: 64.6

## Creature-side part prices, v0.3.4 (2026-12-20)

Chig chose to ship the section 6 re-price (handoff/notes/eval/creature-side-fit.md). `PartDef::computed_points` is now `round_half(1 + Σ w·(stat − human stat))`, at least `POINT_FLOOR` 0.25, with per-category weights fitted on creature-side duels (each part on its own species against the sim player). Torso: HP, redirect, size, armoured (slot count dropped). Body totals add in 0.25 steps. Category R² (same data): head 0.13 -> 0.67, torso -0.20 -> 0.42, hand 0.28 -> 0.68, leg -1.30 -> -0.75, foot -0.80 -> -0.20, arm about 0 either way.

### Floor search (`sim_floor_search`)

At the old budgets both loners slipped just above their band (F1 71.4 at 11.5, F2 75.9 at 13.5); low and medium stayed in band. Loners raised to 13 and 16 (the search's middle-of-band picks).

### Guardian search (`sim_guardian_search`, at the new loners)

| floor | mutant (v0.3.3 -> v0.3.4) | swarm (v0.3.3 -> v0.3.4) |
|---|---|---|
| 1 | 21 -> 17 (16.25: 35.9%, 17.9: 27.5%) | 46 -> 43.5 (42.25: 34.3%, 45.5: 29.8%) |
| 2 | 21.5 -> 20.5 (20: 33.4%, 22: 24.9%) | 49 -> 46 (40: 40.6%, 48: 30.1%) |

### Floors at the new budgets (`sim_floors`)

| floor | low | medium | loner | guardian |
|---|---|---|---|---|
| 1 (5 / 8.5 / 13 / 17 & 43.5) | 99.8 | 86.2 | 61.4 | 31.8 |
| 2 (7.5 / 10.5 / 16 / 20.5 & 46) | 98.3 | 85.8 | 59.6 | 32.3 |

Every role in band. Worth a playtest: heads are now worth much more than legs (mulch from a head kill rises, from legs falls), the crab totals 19.75 (was 14.5), and the gallimimus leg is 3.5 points.

### Element value (elemental conversion sim, table A method)

With the status chance, an element pick now costs the player something. A wolf with 2 points of elements (every part converted) is won 66-78% of the time against 89.5% plain (human, bump): 0.45-0.75 logit per point, against 0.26-0.65 for ordinary mutation. Bears move less (-0 to -6 win points). `ELEMENT_STATUS_CHANCE` 15% and the prices were kept.

The element value was measured at v0.3.3 (before the v0.3.4 re-price).
