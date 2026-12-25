# Dragons and serpents: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/serpents` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets (basic
human win %: t1 95-100, t2 75-92, t3 70-90, t4 45-70, t5 20-45;
`TIER_BANDS` and `sim_bands` in `src/sim.rs`, current results in
`docs/balance/tier-bands.md`).

## Roster batch 3, group D2 (`serpents_d2.rs`)

The snake (in `mundane_animals/mundane_d2.rs`), basilisk, naga, cerberus
and chimera (in `mythic_beasts/beasts_d2.rs`) and hydra. The many heads
make size 4 and 5 bodies hit hard, so cerberus and hydra bites are cut to
2-3 from the draft's 3-5. The serpent mane's 1 sharp thorn damage was cut
(poison only) after bump attacks began triggering thorns. Structural point
values don't count speed, so snake and basilisk bodies carry +0.5 points
and the naga tail +1.

The basilisk's petrifying gaze is a stun (2 turns, 35%, 4 tiles, every 8
turns): Chig's draft says "can't move 3 turns", and a stun is the nearest
status there is.

## Creature batch 3 (`serpents_b3.rs`)

Sixty-one more dragons and serpents (`src/creatures/serpents/serpents_b3.rs`, group
Serpent, which now holds 70), from the asp to the yinglong. No rules of
their own. Serpents are a head on a chain of segments (no new slithering
torso): cutting a segment severs everything behind it, and the belly
scales extra gives a legless serpent its speed (lost when cut off). The
shared batch 3 rules sit on a few parts as data: **sticky hide**
(sisiutl), **snatch** (snallygaster), **rise again** (apep) and
**element-fed** (ember drakeling, uraeus, storm drake, inkanyamba,
yinglong). Elemental statuses come only from parts of that element, so a
water serpent's muddying bite is an Earth extra and a bleeding bite a
Metal one. Current sim win % in `docs/balance/tier-bands.md`.

- Belly scales +20 speed (great belly scales +40 and +2 evasion); lashing
  tails 2-4 (heavy 3-5); coils at the cheapest price their tier band
  allows.
- The azhdaha and sea serpent are size 4: a tier 4 torso caps at size 4.

## Creature batch 4 (`serpents_b4.rs`)

Five more dragons and serpents (`src/creatures/serpents/serpents_b4.rs`,
group Serpent, which now holds 75; Chig 2026-12-21). No rules of their
own: every effect is an existing extra. Fafnir, Ryujin and Nidhogg are
**tier 3 intelligence** (a talking dragon's head, intelligence 12), so
they only come as loners and guardians. The glass serpent is the joint
snake's bigger cousin: it carries the same rejoining sinews (bone knit:
its cut pieces crawl back). Current sim win % in `docs/balance/tier-bands.md`.

- Fafnir's venom breath is poison 2 for 4 turns (plain, not elemental);
  its helm of awe is a 2-tile fear aura.

## Re-price pass (2026-12-21)

Two serpents sat above their tier's band. Win % is the basic-human bump
sim, 500 seeds, before -> after:

- Amphisbaena (t2): both bites 2-5 -> 3-5, body 14 -> 15 HP. 93.2 -> 87.6.
- Basilisk (t4): head 12 -> 24 HP and an armoured (scaly) body (hits on it
  deal 1 less; it keeps 40 HP, as more HP priced it past the tier 4 torso
  band). 90.4 -> 58.8, near the middle of the 45-70 band. Its gear chance
  is unchanged; its gaze's stun chance made no difference in the bump sim
  and stays 35%.

## Second re-price to the tier bands (2026-12-23)

Basic human bump win %, 500 seeds, before -> after.

- Tsuchinoko (t2) 92.2 -> 91.4: `TSUCHINOKO_HEAD` 8 -> 9 HP (its body is
  at the tier 2 torso price limit).

## Swimming and flying (themed floors)

- The dragon, bakunawa and yinglong are size 5 and fly: their own wings
  carry up to 5 on any body (approved by Chig). "Dragon wings" (in
  `shared/effects_d3.rs`, with the dragon) are the great leather wings but
  for that; the manticore keeps the great leather ones, up to size 4.
- Winged serpents keep their wing leaps: a short burst on top of flying.
- The drac's and makara's webbed feet, the makara's and amaru's fish tails,
  the sea serpent's fluke and the bakunawa's gilled body swim. The ryujin
  has no fin or web, so its sea heart carries "swims".
