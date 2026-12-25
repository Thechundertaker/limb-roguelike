# Dinosaurs and prehistoric animals: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/dinosaurs` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets (basic
human win %: t1 95-100, t2 75-92, t3 70-90, t4 45-70, t5 20-45;
`TIER_BANDS` and `sim_bands` in `src/sim.rs`, current results in
`docs/balance/tier-bands.md`).

## Creature batch 2 (`dinos_a.rs`, `dinos_b.rs`)

Dinosaurs, tiers 1 to 3 (`src/creatures/dinosaurs/dinos_a.rs`). Tails on most of
them are extras that join every bump; pterosaurs and sea reptiles leap
with the wings, flippers or tail that do it (see also "Swimming and
flying"). Long-necked dinosaurs have a neck part
between head and torso. Every walking leg ends in a foot.

Dinosaurs, tiers 4 and 5 (`src/creatures/dinosaurs/dinos_b.rs`). Their bodies are
big, so limb damage stays low and the weight is in HP and the head.

- Limb damage is kept low on tiers 4 and 5 because every limb of a size
  4-5 body joins a bump.

## Creature batch 3 (`dinos_b3.rs`)

Creature batch 3, dinosaurs and prehistoric animals
(`src/creatures/dinosaurs/dinos_b3.rs`, group Dinosaur). No new rules. Bleeding
bites are small Metal tooth extras (only Metal inflicts Bleed). The
part rules' torso size bands keep the corythosaurus at size 3 and the
sarcosuchus and shantungosaurus at size 4 (the list has 4, 5 and 5).

- The tanystropheus's darting neck bites 1-3 from 2 tiles every turn: a
  natural ranged bite, since there is no melee reach rule.

## Creature batch 4 (`dinos_b4.rs`)

Five thinking dinosaurs (`src/creatures/dinosaurs/dinos_b4.rs`, group
Dinosaur; 75 in the group). Every one has a tier 3 mind (a head with
intelligence 12), so it only comes as a floor's loner or guardian and uses
the tier 3 behaviours on its own: it picks its fights, calls its shots,
rallies its room and breaks off to heal when hurt. No new rules.

## Re-price to the tier bands (2026-12-21)

Several dinosaurs drifted out of their basic-human win band when
non-metal claws and teeth lost Bleed (Bleed comes only from Metal). They
were moved back with their own parts' stats, no Bleed returned. Win % is
the basic human's, bump attacks, 500 seeds.

| species | before | after | change |
|---|---|---|---|
| velociraptor (t2, 75-92) | 94.6 | 89.2 | torso hp 16 -> 21 |
| troodon (t2, 75-92) | 93.0 | 88.4 | torso hp 18 -> 23 |
| allosaurus (t4, 45-70) | 79.6 | 58.6 | head bite 3-5 -> 3-6, torso hp 38 -> 42, claw 1-1 -> 1-2 |
| therizinosaurus (t4, 45-70) | 82.4 | 62.4 | scythe claw 2-3 -> 2-4, torso hp 42 -> 46 |
| ceratosaurus (t4, 45-70) | 74.6 | 60.8 | head bite 4-6 -> 4-7, torso hp 41 -> 46 |
| ankylosaurus (t5, 20-45) | 10.4 | 26.2 | club tail 3-6 -> 2-4, torso hp 60 -> 54 |
| argentinosaurus (t5, 20-45) | 18.4 | 31.6 | pillar foot stomp 2-3 -> 1-3 |

Torso hp alone barely moved argentinosaurus (110 -> 100 changed nothing),
so its four stomps were softened instead.

## Swimming and flying (themed floors)

- Pterosaurs fly on their wing limbs, each up to about its owner's size
  (quetzalcoatlus and hatzegopteryx 4, pteranodon 3, the small ones 2).
- Sea reptiles, the dunkleosteus and the tanystropheus swim with their
  flippers, fins, webbed feet and tails.
- Both keep the leaps they had when floors had no water or chasms: they
  are how these bodies lunge on land.
