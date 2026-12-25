# Mundane animals: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/mundane_animals` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets (basic
human win %: t1 95-100, t2 75-92, t3 70-90, t4 45-70, t5 20-45;
`TIER_BANDS` and `sim_bands` in `src/sim.rs`, current results in
`docs/balance/tier-bands.md`).

## First animals and roster batches 1-3

The rat, cat, small dog, hound and ape (`mundane_first.rs`) and the
animals of roster batches 1-3 (`mundane.rs`, `mundane_d2.rs`,
`mundane_ranged.rs`). Cross-group notes on those batches are in
`src/creatures/shared/NOTES.md`.

## Creature batch 3 (`mundane_b3.rs`)

Thirteen more real animals, with two new rules (tongue pull and fear-
proof, `src/game/tongue_pull.rs`; rules in docs/rules.md).

- Elements: chameleon Wood, magpie Metal, warthog and cape buffalo Earth,
  pelican and polar bear Water, and Metal on the parts that bleed (vampire
  bat fangs, anteater and honey badger claws).
- The peregrine falcon is size 2: a tier 2 torso can't be size 1.

## Creature batch 4 (`mundane_b4.rs`)

Five thinking animals (`src/creatures/mundane_animals/mundane_b4.rs`,
group mundane), all born at intelligence tier 3: each head has
intelligence 12, like the dragon's. So they spawn only as loners or
guardians and use every tier 3 behaviour (retreat and heal, called shots,
rally, picking their fights). No new rule: every extra is an existing
effect. There is no water on the map yet, so the orca heaves itself
along on its flippers and lunges with its flukes.

## Tier re-price (2026-12-21)

The basic-human bump sim (500 seeds) put nine mundane animals outside
their tier's band. Each was moved 2-4 points inside it by its own parts
(prices follow from the stats). Win % before -> after:

- boar (t2): 93.2 -> 87.6. Boar torso HP 24 -> 28.
- elephant (t4): 71.8 -> 67.4. Elephant torso HP 30 -> 33.
- goat (t2): 94.8 -> 89.0. Goat hoof kick 1-2 -> 1-3.
- bull (t3): 98.8 -> 87.0. It only kicked: its horns now gore. New part
  `BULL_GORING_HORNS` ("goring horns"): the minotaur's `BULL_HORNS`
  (shared, unchanged) plus a gore 2-4 with every bump.
- skunk (t2): 92.4 -> 88.2. Skunk head bite 3-5 -> 3-6.
- monkey (t2): 92.8 -> 86.4. New part `MONKEY_WIRY_TORSO` ("monkey wiry
  torso", 16 HP, was 12); `mundane::monkey` builds `effects_d1`'s monkey
  and swaps its torso, so the shared monkey parts stay as they are.
- spitting cobra (t2): 98.6 -> 88.6. Its body slithers faster: lower speed
  30 -> 50 (speed 88 -> 110, the python's 50). Slower than the human, it
  lost almost every exchange.
- komodo dragon (t3): 90.8 -> 87.4. Komodo torso HP 28 -> 32.
- cassowary (t3): 97.4 -> 85.8 (weak since its dagger claw lost Bleed).
  Dagger claw slash 2-3 -> 3-5, torso HP 20 -> 28.

## Second re-price to the tier bands (2026-12-23)

Basic human bump win %, 500 seeds, before -> after.

- Bear (t3) 90.4 -> 87.4: `BEAR_TORSO` 24 -> 27 HP.

## Swimming and flying (themed floors)

- Bat wing arms carry size 2, a pelican's or an eagle's feathered wings
  size 3. Stub wings (ostrich, cassowary) don't fly (Chig).
- The frog, toad and octopus have no fin or web, so their legs and arms
  carry "swims" (Chig: on a limb they already have). The crocodile's
  clawed feet do too (guess: it isn't tagged aquatic).
- The orca keeps the leap on its flukes: it is a lunge, on land and in
  water.
