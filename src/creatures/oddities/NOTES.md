# Elementals, constructs and oddities: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/oddities` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets (basic
human win %: t1 95-100, t2 75-92, t3 70-90, t4 45-70, t5 20-45;
`TIER_BANDS` and `sim_bands` in `src/sim.rs`, current results in
`docs/balance/tier-bands.md`).

## Earlier oddities

`oddities_b1.rs` and `oddities_b2.rs` hold the oddities of the roster and
creature batch 2 (the golem's body is in `oddities_b2.rs`).

## Creature batch 3 (`oddities_b3.rs`)

Fifty-nine more oddities (`src/creatures/oddities/oddities_b3.rs`, group oddity),
and the stone golem reworked as the plain **golem** (`G`, tier 5, size
4: element-less, armoured all over, rune core +1 armour and sharp hits
deal 2 less, fists slam 1-3 and knock back, poison- and bleed-proof;
the species variant is still `StoneGolem`, its name and key are now
"golem"). Things with no head or no body (blobs, wisps, clouds, hollow
constructs) die by a core that counts as their head; size 1 species
above tier 1 are that core alone. The brazen head and the brain in a
jar are intelligent (12: tier 3 behaviours, loner or guardian only). Two new
rules sit in `src/game/splitting.rs`:

Sticky hide, snatch, telekinesis, element-fed and hollow (the shared
batch 3 rules) are on the parts below as data; the shared rules code
carries them out. The elemental is element-less here: its element (and
the status its halo gives, Slow until then) is picked when one is made.
"On death" bursts in the design are timed bursts (every N turns), and
sleep auras are timed bursts too (an aura of sleep would never wake).

- Most of the damage of small and bodiless ones is on striker extras,
  which the part bands leave open; size 1 species above tier 1 are a core
  and 2-3 extras of 5 HP.
- Elements as the design, but Metal on the parts that bleed (coffin
  spikes, obsidian shards) and Lightning on the flesh golem's galvanic
  heart (so element-fed has an element to read).
- The umibozu's tide slows (Slow 10 within 2) instead of the design's
  Muddy, which only Earth gives.
- The green man heals itself (2 every 3 turns) instead of the design's
  Flourishing aura on allies.
- The wax effigy has mimicry, not the rakshasa's loner-only shapeshift.
- The blight mother broods once (three puffballs below half HP) instead of
  every 8 turns.
- The golem (was stone golem): armour 2 (rune core +1 over armoured parts;
  the design said 3), fists slam 1-3 with knockback 1, torso 36 HP.

## Creature batch 4 (`oddities_b4.rs`)

Five more oddities (`src/creatures/oddities/oddities_b4.rs`, group
oddity, 75 in all). The living grimoire, the clockwork oracle and the
mycelial mind are intelligent (12: tier 3 behaviours, loner or guardian
only): the oracle's called shots and the mind's rally of the fungi in
its room are the ordinary tier 3 behaviours. No new rules.

- The paper crane is Wood on every part, so fire is its weakness by the
  chart.
- The chandelier's drop from the ceiling is a leap (3 tiles, every 6
  turns) with a +3 charge, not an ambush rule.
- The grimoire's curse page is the humanoids' hex (5 tiles).

## Re-price to the tier bands (2026-12-21)

Moved back into the basic-human win band (bump attacks, 500 seeds) with
their own parts' stats.

| species | before | after | change |
|---|---|---|---|
| gargoyle (t3, 70-90) | 97.0 | 83.6 | bite 1-3 -> 2-4, claw 1-4 -> 2-5, torso hp 14 -> 18 |
| mimic (t3, 70-90) | 61.0 | 80.2 | lid accuracy 8 -> 6, chomp 5-9 -> 4-8 (the lid is now inside the accuracy and bite caps; only its price is still allow-listed) |
| animated shield (t2, 75-92) | 92.2 | 88.4 | boss hp 8 -> 11, face hp 20 -> 21 (24 put the face over the t2 torso price band) |
| animated cauldron (t3, 70-90) | 68.4 | 74.2 | lid clang 3-6 -> 3-5 |
| quicksilver ooze (t3, 70-90) | 90.2 | 87.6 | body hp 24 -> 29 |

## Second re-price to the tier bands (2026-12-23)

Basic human bump win %, 500 seeds, before -> after.

- Tumbleweed horror (t3) 90.2 -> 84.4: `TUMBLEWEED_BALL` 26 -> 29 HP.

## Swimming and flying (themed floors)

- Stone wings (gargoyle) and folded paper wings (paper crane) fly, up to
  size 2. The shrieker's "shrieking gills" are a mushroom's and don't swim
  (Chig).
- The bog leech's latching sucker and the rock kraken's tentacles carry
  "swims", as neither has a fin or web.
- Things that float without wings (sky jelly, will-o'-wisp) don't fly: the
  rule is about wings.
