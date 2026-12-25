# Arthropods: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/arthropods` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets (basic
human win %: t1 95-100, t2 75-92, t3 70-90, t4 45-70, t5 20-45;
`TIER_BANDS` and `sim_bands` in `src/sim.rs`, current results in
`docs/balance/tier-bands.md`).

## First animals and roster batches 1-3

The giant beetle and crab (`arthropods_first.rs`) and the arthropods of
roster batches 1-3 (`bugs.rs`, `arthropods_ranged.rs`). Cross-group notes
on those batches are in `src/creatures/shared/NOTES.md`.

## Creature batch 2 (`arthropods_b2.rs`)

Glyphs follow the usual rule, so the giant stick insect shows `i` (the
batch 2 list said `t`).

## Creature batch 3 (`arthropods_b3.rs`)

Sixteen arthropods from the batch 3 list, tuned in the bump sim like batch
2.

The giant army ant has no group-spawning rule of its own (the list says
"spawns in groups"): like every low-budget type it comes several to a
floor.

- The giant orb weaver's web is lighter than the giant spider's (-40 speed
  for 2 turns, every 6) to fit the tier 3 extra price band.
- The giant rust mite's corroding bite is new in this batch (rule in the
  docs/rules.md, played in `src/game/corrosion.rs`); the mutation-only
  "corrosive fangs" carry it too, priced +0.5 like a bone-crusher's 1
  armour.

## Creature batch 4 (`arthropods_b4.rs`)

Five arthropods with a tier 3 mind (head intelligence 12), so each is a
loner or guardian only and uses the tier 3 behaviours (rally, retreat and
heal, called shots, pick its fights). No new rules
(`src/creatures/arthropods/arthropods_b4.rs`).

## Re-price pass (2026-12-21)

Nine arthropods sat above their tier's band (the basic human won too
often). Each got sturdier or harder-hitting parts of its own; win % is
the basic-human bump sim, 500 seeds, before -> after:

- Giant centipede (t2): trunk 18 -> 24 HP. 94.0 -> 87.8.
- Giant mosquito (t2): pierce 4-6 -> 4-7, thorax 11 -> 13 HP. 95.6 -> 88.8.
- Giant spider (t2): bite 3-6 -> 4-6, abdomen 12 -> 20 HP. 96.8 -> 88.2.
- Giant assassin bug (t2): torso 22 -> 30 HP. 93.4 -> 87.8.
- Giant vinegaroon (t2): head 8 -> 13 HP and bite 3-4 -> 4-5, legs
  2 -> 3 HP, pedipalps 6 -> 8 HP. 94.0 -> 88.8. Its torso and pincers
  stay under the giant scorpion's (audit finding 35).
- The four group D1 bugs are built in `shared/effects_d1.rs`; their
  builders in `bugs.rs` now swap one shared part for a copy of their own
  (`repriced`), so the shared parts are unchanged:
  - Giant fire ant (t2): `giant fire ant stout leg`, 2 -> 4 HP. 95.6 -> 89.4.
  - Giant wasp (t2): `giant wasp stout leg`, 1 -> 5 HP. 94.4 -> 89.0.
  - Giant hornet (t3): `giant hornet big thorax`, 22 -> 28 HP. 91.8 -> 87.0.
  - Giant scorpion (t3): `giant scorpion big head`, 5 -> 10 HP and bite
    1-2 -> 2-4. 92.0 -> 86.6.

## Second re-price to the tier bands (2026-12-23)

Basic human bump win %, 500 seeds, before -> after.

- Giant wolf spider (t3) 91.0 -> 85.4: `WOLF_SPIDER_ABDOMEN` 22 -> 27 HP.

## Swimming and flying (themed floors)

- Insect wings (gauzy, dragonfly, eyespot, dust, fluttering) carry up to
  size 2, so the size 3 giant mantis and tarantula hawk stay on the
  ground; the meganeura's own crackling wings carry its size 3. Beetle
  wings (Chig) and hopper wings (guess) don't fly.
- The water bug's and eurypterid's paddle legs and the lobster's fan tail
  swim. Crabs, the pistol shrimp and the mantis shrimp walk.
