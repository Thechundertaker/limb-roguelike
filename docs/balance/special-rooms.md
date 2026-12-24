# Losses in special rooms (current: v0.5.1)

`sim_special_rooms`: % of fights the sim player loses, fought from the
corridor. 120 floors of types a floor number (each floor's three low types)
and 200 guards, 15 fights each. Replace this file when budgets, the nest's
size or the guard's budget change.

| floor | normal room of a low type | nest | creatures in a nest | vault guard | a creature on the loner's budget |
|---|---|---|---|---|---|
| 1 | 0.3 | 0.8 | 3.9 | 7.7 | 17.8 |
| 2 | 4.9 | 9.8 | 3.7 | 16.4 | 23.1 |
| 3 | 16.7 | 29.8 | 4.7 | 31.0 | 44.9 |
| 4 | 43.9 | 55.7 | 5.2 | 55.4 | 71.5 |

- The guard's budget is halfway between the medium one and the loner's
  (Chig). It is clearly easier than the loner on every floor.
- A nest is up to twice as dangerous as a normal room on floors 1 to 3.
- The sim player only bumps. It doesn't lure a guard out, use a door or
  walk away, all of which a player can.

Run it with `cargo test --release sim_special_rooms -- --ignored
--nocapture` (about 2 minutes; `SIM_FLOORS=1,2` for some floors only).
