# Undead: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/undead` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets (basic
human win %: t1 95-100, t2 75-92, t3 70-90, t4 45-70, t5 20-45;
`TIER_BANDS` and `sim_bands` in `src/sim.rs`, current results in
`docs/balance/tier-bands.md`).

## Earlier undead

`undead_b1.rs`, `undead_b2.rs` and `undead_t3.rs` (the lich and dullahan
of the tier 3 batch; see `src/creatures/shared/NOTES.md`).

## Creature batch 3 (`undead_b3.rs`)

Sixty-four more undead (70 in the group with the first six), with three
new rules in `src/game/undead_rules.rs`: incorporeal, raise dead and limb
thief (docs/rules.md, "Creature rules").

Element-less risers carry a grave-dust bane (Metal affinity, Element-bane
3), so by the chart fire is what keeps them down; the jiangshi is Earth, so
its bane is wood (peach wood), and the mummies' curse makes wood theirs.
The death knight, barrow king, wild huntsman and koschei have intelligence
12 (tier 3 behaviours) and come only as loners or guardians. Rise again,
Telekinesis, Element-fed and Hollow are the shared batch 3 rules: the parts
carry them as data.

- The jiangshi is Earth, not Metal, so the chart makes wood its bane.
  Grave-dust bane is Metal affinity 2 and Element-bane 3; ghostly form is
  priced 1.5.
- The zombie mammoth is size 4: a tier 4 torso is at most size 4.
- The fetch and ankou falter attackers (hesitate 20) in place of a
  disguise and a seal.
- The plague corpse bursts every 6 turns rather than on death.

## Creature batch 4 (`undead_b4.rs`)

Five more undead (`src/creatures/undead/undead_b4.rs`; 75 in the group),
built from existing rules only. None has tier 3 intelligence.

## Tier re-price (2026-12-21)

The basic-human bump sim (500 seeds) put four undead outside their
tier's band. Each was moved inside it by its own parts (prices follow
from the stats). Win % before -> after:

- ghoul (t3): 90.8 -> 87.0. Ghoul torso HP 16 -> 20.
- wendigo (t4): 41.6 -> 53.2. Wendigo leg evasion 2.0 -> 1.25 (now inside
  the t4 leg band, so it left the part-rules allow list).
- vampire (t4): 42.4 -> 52.4. Vampire clawed hand claw 2-4 -> 2-3.
- baykok (t5): 13.8 -> 24.6. Baykok bony hand claw 3-5 -> 2-4, baykok
  flight evasion +3 -> +2.

## Second re-price to the tier bands (2026-12-23)

Basic human bump win %, 500 seeds, before -> after.

- Jikininki (t4) 70.6 -> 64.4: `JIKININKI_TORSO` 24 -> 27 HP.

## Swimming and flying (themed floors)

- The dracolich is size 5 and flies: its bone wings carry up to 5 on any
  body (approved by Chig). Sluagh wings carry 3, bone crow and chonchon
  wings 2.
- Ghosts and other incorporeal undead walk: "flies" is about wings.
