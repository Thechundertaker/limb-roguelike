# Choirs and menders in company (measured on v0.6.4)

Three of a kind against a human whose parts are all fully accepted, inside a
room, 300 fights a cell; then the same three with their singing or mending
parts cut off beforehand. The tier bands are one on one, where a choir is
silent and a mender has only itself to mend.

    cargo test --release sim_friends -- --ignored --nocapture

| species | tier | rule | human wins % | without | of the three killed | without |
|---|---|---|---|---|---|---|
| lac bird | 1 | choir | 100 | 100 | 3.00 | 3.00 |
| moon rabbit | 1 | mending | 93 | 96 | 2.88 | 2.93 |
| putto | 1 | choir | 98 | 100 | 2.95 | 2.99 |
| aralez | 2 | mending | 14 | 22 | 1.13 | 1.50 |
| hamsa | 2 | mending | 74 | 74 | 2.51 | 2.56 |
| kalavinka | 2 | choir | 5 | 10 | 0.53 | 0.94 |
| pleiad | 2 | choir | 3 | 4 | 0.23 | 0.63 |
| fravashi | 3 | mending | 8 | 11 | 0.76 | 1.03 |
| gandharva | 3 | choir | 13 | 29 | 0.81 | 1.41 |
| virtue | 3 | mending | 2 | 4 | 0.53 | 0.72 |
| seraph | 5 | choir | 0 | 0 | 0.02 | 0.04 |
| solar barque | 5 | mending | 0 | 0 | 0.10 | 0.26 |

- Either rule helps a trio without making a fair fight hopeless: the most it
  costs the human is 16 points (gandharva).
- A choir helps a little more than a mender, so the singing throat went from
  a bonus of 1.0 to 1.5, the same as a mending part.
