# Mythic beasts: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/mythic_beasts` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets (basic
human win %: t1 95-100, t2 75-92, t3 70-90, t4 45-70, t5 20-45;
`TIER_BANDS` and `sim_bands` in `src/sim.rs`, current results in
`docs/balance/tier-bands.md`).

## Roster batches 1-3

The fantastic creatures of roster batches 1-3 (`beasts_b1.rs`,
`beasts_d2.rs` for the cerberus and chimera, `beasts_ranged.rs`) and
batch 2 (`beasts_b2.rs`). Cross-group notes are in
`src/creatures/shared/NOTES.md`.

## Creature batch 3 (`beasts_b3.rs`)

Fifty-two more mythic beasts (`src/creatures/mythic_beasts/beasts_b3.rs`, group mythic
beasts): the tanuki, baku, hellhound, raiju, kelpie, nue, ammit and roc of
the fantastic first 13 and 44 more, so the group holds 70. No rules of
their own: the kelpie's **sticky hide** and the **snatch** of the roc,
kasha and ziz are shared batch 3 rules (`ExtraEffect::StickyHide`,
`Snatch`), as is the **element-fed** of the impundulu and bulgasari. The
rest are existing extras. Bleed comes only from Metal parts, so bleeding
claws, blades, feathers, horns and fangs are Metal (also on beasts listed
with another element or none). Every number is a GUESS tuned in the bump
sim (see `docs/balance/`).

- Read from the design snapshot: evasion +10/+30 as 1/3, "Speed +1" as +10
  speed, "bite with Grip" as a grabbing bite.
- Armour cut where the snapshot's made a beast unbeatable for its tier:
  bulgasari, lamassu and calydonian boar armoured torso 1, behemoth +1
  armour over an armoured head.
- Deaths that burst (leontophone, squonk) burst on a timer instead.

## Creature batch 4 (`beasts_b4.rs`)

Five more mythic beasts (`src/creatures/mythic_beasts/beasts_b4.rs`, group
mythic beasts), so the group holds 75. All five are **tier 3
intelligence** (a head of intelligence 12): they come only alone or as
guardians and use the tier 3 behaviours (called shots at your weak spot,
retreat to heal, rally, picking their fights). No new rules: the pooka
wears the rakshasa's disguise (`Shapeshifter`; the giveaway limb a
disguise shows is now the shapeshifter's own first limb, a horse leg on
the pooka, still the tiger leg on the rakshasa), the gamayun sings the
witch's **hex**; the rest are existing extras. Every number is a GUESS
tuned in the bump sim (see `docs/balance/`).

## Reprice to the tier bands (2026-12-21)

Basic human bump win %, 500 seeds, before -> after. Each change is to a
part only that species uses.

- Kitsune (t3) 94.8 -> 86.0: `KITSUNE_HEAD` bite 1-3 -> 2-4 (undoing
  half of the 5-tile sim nerf), `KITSUNE_TORSO` 10 -> 16 HP. Torso HP
  alone barely moved it: it is evasive and dies to its weak bites.
- Manticore (t5) 45.6 -> 41.4: `MANTICORE_TORSO` 30 -> 32 HP.
- Thunderbird (t4) 73.4 -> 65.4: `THUNDERBIRD_TORSO` 25 -> 29 HP.
- Peryton (t2) 70.0 -> 79.0: `PERYTON_ANTLERS` gore 2-4 -> 1-3,
  `PERYTON_TORSO` 12 -> 11 HP.
- Sharabha (t5) 46.0 -> 42.2: `SHARABHA_TORSO` 56 -> 66 HP.

## Second re-price to the tier bands (2026-12-23)

Basic human bump win %, 500 seeds, before -> after.

- Ammit (t4) 70.8 -> 65.2: `AMMIT_TORSO` 40 -> 44 HP.
- Lamassu (t4) 71.8 -> 63.4: `LAMASSU_TORSO` 38 -> 41 HP.
- Cait sith (t2) 92.2 -> 90.4: `CAIT_SITH_TORSO` 16 -> 20 HP.

## Swimming and flying (themed floors)

- The roc, simurgh and ziz are size 5 and fly: their own wings carry up
  to 5 on any body (Chig). "Roc wings" are the great feathered wings but
  for that, so the great ones other beasts share stay at size 4.
- The kelpie's legs and the ahuizotl's paws carry "swims", as neither has
  a fin or web (Chig: on a limb they already have).
