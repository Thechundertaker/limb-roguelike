# Tier bands: species outside their win band (v0.5.10)

Basic human (bump attacks, 500 seeds) against each species unmutated;
bands per tier are `TIER_BANDS` in `src/sim.rs` (t1 95-100, t2 75-92,
t3 70-90, t4 45-70, t5 20-45). Regenerate with
`cargo test --release sim_bands -- --ignored --nocapture` (about 4
minutes for all species; `SIM_GROUP` / `SIM_FILE` / `SIM_ONLY` narrow it)
and replace this file.

All 677 species are inside their band (the 75 celestials measured on
v0.6.4, the rest on v0.5.10). The 48 that were outside it at
v0.4.3 were re-tuned in v0.4.7 (Chig, 2026-12-21), and the 9 that later
rules moved up to 1.8 points outside in v0.5.10 (Chig, 2026-12-23), all
through HP; each change, with its win % before and after,
is in the group folder's `NOTES.md`.
