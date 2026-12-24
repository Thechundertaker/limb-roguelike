# Shared creature notes: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/shared` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

This folder holds the human (`first_animals.rs`), parts and builders
several groups use, the shared extras and effect parts, point values
(`points.rs`, `points_el.rs`) and the brood young (`young.rs`). This file
keeps the notes on the early roster batches, which mixed groups, and on
decisions that cover several groups.

## Win rates and points

Older notes quoted the balance sim's (a) row: a human bumping an enemy
that starts adjacent, so charges and leaps never come up and goats, bulls,
fleas and grasshoppers play harder than their numbers. Win rates measured
before v0.2.1 (the consistency audit, 2026-12-16) no longer hold; current
numbers are in `docs/balance/`.

Points come from stats, so status and ranged extras are under-counted: the
sim's bump fights barely use them, and several tier 2 creatures (porcupine,
salamander, cicada, mosquito, skunk, bombardier beetle) won few fights on
bumps alone until the batch 3 balance pass gave them tougher, harder-hitting
parts (see `docs/balance/`).

Parts that beat their stat-based value carry a `point_bonus` (GUESS per
part): armoured beetle, termite, flea, crocodile and scorpion parts +0.5,
two-effect wings +0.5, keen eyes and facial disc +1; group A extras with
an attack or a movement effect +0.5 to +2 (unicorn horn +2); the venom
stinger +0.5 and scorpion tail +1; the pistol claw +0.5 (other ranged
extras are priced by the point formula). The ash heart carries +2 for the
phoenix's second life, the head bowl +0.5.

## Roster batch 1 (2026-12-15)

19 more creatures from the roster draft, each with at least one
extra. Their parts live in `src/creatures/` (bugs, mundane, fantastic) and
the shared extras in `src/creatures/shared/extras.rs`. Tiers now run to 4.

## Roster batch 2, group A (2026-12-15)

Hoof and leg damage kept low (the unicorn kicks 1-3, not the draft's 3-5).

## Roster batch 3, groups D1-D3 (2026-12-15)

Group D1 (`effects_d1.rs`): the fire ant, wasp, hornet, scorpion, mole,
monkey and centaur. The mole has a tremor snout (it will later sense
creatures through walls), the monkey a prehensile tail that holds one size
1 item, like a small hand, and the centaur is a human front on a horse
body: the human torso holds the horse body in a structural slot, hooves
kept weak at 1-2.

Group D3 (`effects_d3.rs`): the crow, kappa, dragon and phoenix. The
dragon's claws are 1-3 and its bite accuracy 3, not the draft's claws 4-7,
to bring it into the tier 5 range. The phoenix's win rate counts both of
its lives.

## Ranged creatures (2026-12-15)

The spitting cobra, giant bolas spider, giant pistol shrimp, llama and
thunderbird (`*_ranged.rs`, shared helpers in `ranged_e.rs`), built around
a natural ranged part, with HP and bites tuned so a basic human wins
inside the tier targets. The giant tarantula (hair flick), porcupine
(quill volley) and kappa (water spout on a new shell extra slot) got shots
at the same time.

The sim starts both fighters adjacent, and an enemy fires a ready shot even
at 1 tile instead of bumping, so these win rates include the shots but not
the tiles you have to cross under fire. Against the old numbers: giant
tarantula 80.6 to 88.8 (a flick costs it a bite), porcupine 87.4 to 91.4,
kappa 86.8 to 81.2. All three are still inside their tier's target.

## Tier 3 batch (handoff/tier3-creatures-behaviours-handoff.md, part A)

The sphinx, lich, dullahan, rakshasa and three-headed ogre
(`humanoids/humanoids_t3.rs`, `undead/undead_t3.rs`), tuned in the sim to
the tier targets; types sphinx, dullahan and rakshasa predator, lich and
ogre neutral; lich intelligence 14. The dullahan's carried head is
modelled as the root (every creature's root is a head) rather than as a
part in the hand. A rakshasa never re-disguises.

## Creature batch 2 (2026-12-16)

110 species from the batch 2 list (handoff/notes/creature-batch2-list.md),
all animal minds (intelligence 1; only the nuckelavee's rider head is
smart, which makes it tier 2), so none of them reaches tier 3. Every one
has at least one extra, and many carry one of the 11 batch 2 rules
(docs/rules.md, "Creature rules"). What the code builds differs from the list
where the builders tuned it. All batch 2 numbers are guesses tuned in the
bump sim; the rules the bump sim doesn't exercise (grab, burrow, swallow,
brood and so on) make several of them play harder than their win rate. The
cyclops looks for floor rocks within 5 tiles (`ROCK_RANGE`).

## Brood young (`young.rs`)

The spiderling and hatchling are tier 1, size 1, and appear only from a
brood part; they are not counted in any group.

## Species types

Every species' type (prey, neutral or predator) is the builder's
judgement, set in its roster row (`Species::diet`): plant eaters and small
things that mostly get eaten are prey; omnivores, scavengers and big or
armoured grazers that stand their ground are neutral; hunters are
predators.

## Swimming and flying (themed floors)

- The kappa's webbed hands swim.
- Small wings carry up to size 2 and great wings up to 4 (Chig), ordinary
  feathered and leather wings up to 3 (guess).
