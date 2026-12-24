# Rules for new parts

How to add a part (any category, extras included) so that it fits the
**current** catalogue and point values. Parts were re-priced on
2026-12-20 (creature-side prices: fitted per-category weights, see
section 1); the price bands below were re-derived from the re-priced
catalogue the same way as before. The other rules keep new parts out of
the corners the part-effectiveness evaluation (2026-12-19) found
mispriced.

`src/tests/part_rules_tests.rs` checks every part in `ALL_PARTS` against
the bands and caps below. Parts that were already outside them are named
in its `ALLOWED` list. A new part must pass without being added there.

## 1. Price: how points work today

- `PartDef::point_value()` = `computed_points()` + `point_bonus` +
  `pt_element_bonus()`. Status and ranged extras are priced by
  `creatures::points::formula_points` instead (plus `point_bonus` and the
  element bonus).
- `computed_points()` is `1 + Σ weight × (stat − human part's stat)`
  over the stats of its sort, with the fitted `POINT_WEIGHTS_*` in
  `body.rs`, rounded to 0.5, with a minimum of `POINT_FLOOR` (0.25). A
  human part is exactly 1. The stats per category:
  - head: hp, accuracy, vision, bite average
  - torso: hp, redirect, size, armoured (1 or 0); slot count is not
    priced
  - arm: hp, upper accuracy
  - leg: hp, lower damage, speed, evasion
  - hand or foot: hp, attack average, upper or lower efficiency, evasion
    modifier, grasping

  A body adds its parts in 0.25 steps; its element total is rounded up
  to 0.5 once.
- A plain extra is `EXTRA_POINT_VALUE` (1) + `point_bonus`.
- **The price must land inside the tier's price band** (table 2: the
  10th to 90th percentile, ±0.5). Aim for within 0.5 of the median.
- Points are mulch: 30 × points. A part worth 15 mulch or less is
  *basic*, so it can be grown at random. Prices of 0.25 or 0.5 (most legs
  and feet, many biteless heads) put a part into the growth pool.

**Tier** of a part is the lowest tier of any species built with it. A
part no species carries (mutation-only extras) is checked against the
widest band over all tiers.

## 2. Bands per category and tier (hard: the test enforces them)

Each cell is `low-high`, inclusive. Bands come from the 5th to 95th
percentile of the current parts in each category and tier, rounded
outward, with hp widened ×1.25. Points use the 10th to 90th percentile
(linear between ranks): the 10th rounded down to 0.25, less 0.5, at
least `POINT_FLOOR` 0.25; the 90th rounded up to 0.5, plus 0.5
(re-derived 2026-12-20). Caps from section 5 are already folded in.

Typical price (10th / 50th / 90th percentile):

| | t1 | t2 | t3 | t4 | t5 |
|---|---|---|---|---|---|
| head | 0.25/0.25/0.75 | 1/3.5/7 | 0.5/3.5/7.25 | 1/4.5/7 | 1/4/12 |
| torso | 0.5/1.5/3.5 | 1.5/3.5/6 | 1.5/3/5 | 1/3.5/6.75 | 1.5/4.75/9.25 |
| arm | 1/1/1.5 | 1/1/1.5 | 1/1/1.5 | 1/1/1.75 | 1/1.25/2 |
| leg | 0.25/0.25/0.25 | 0.25/0.25/0.75 | 0.25/0.25/0.5 | 0.25/0.25/1 | 0.25/0.25/1 |
| hand | 0.25/0.5/0.5 | 0.25/1/2 | 0.25/1/3.5 | 0.75/2.5/4.5 | 1.25/2/3.25 |
| foot | 0.25/0.25/0.25 | 0.25/0.25/0.75 | 0.25/0.25/1 | 0.25/0.25/0.5 | 0.25/0.25/1 |
| extra | 1/1.5/1.75 | 1/1.5/2 | 1/1.5/2.5 | 1/2/2.5 | 1/1.75/3 |

| head | points | max_hp | accuracy | bite avg | size |
|---|---|---|---|---|---|
| t1 | 0.25-1.5 | 1-5 | 3-5 | 0-2.5 | 1 |
| t2 | 0.5-7.5 | 4-15 | 4-6 | 0-6 | 1-2 |
| t3 | 0.25-8 | 4-18 | 4-6 | 0-6 | 1-2 |
| t4 | 0.5-7.5 | 6-28 | 4-6 | 0-5.5 | 1-2 |
| t5 | 0.5-12.5 | 6-52 | 3-6 | 0-7.5 | 2-3 |

| torso | points | max_hp | size | redirect | slots |
|---|---|---|---|---|---|
| t1 | 0.25-4 | 2-11 | 1-2 | 10-30 | 4-13 |
| t2 | 1-6.5 | 8-36 | 2-3 | 15-40 | 4-11 |
| t3 | 1-6 | 8-35 | 2-4 | 15-40 | 2-12 |
| t4 | 0.5-7.5 | 13-74 | 2-4 | 15-35 | 1-12 |
| t5 | 1-10 | 16-103 | 3-5 | 20-35 | 1-9 |

| arm | points | max_hp | upper_accuracy |
|---|---|---|---|
| t1 | 0.5-2 | 1-4 | 0.5-1.5 |
| t2 | 0.5-2.5 | 1-10 | 0.5-2.5 |
| t3 | 0.5-2 | 2-8 | 0.5-2 |
| t4 | 0.5-2.5 | 3-12 | 0.5-2 |
| t5 | 0.5-2.5 | 2-17 | 0-2 |

| leg | points | max_hp | lower_speed | lower_evasion |
|---|---|---|---|---|
| t1 | 0.25-1 | 1-3 | 8-22 | 0.1-1 |
| t2 | 0.25-1.5 | 1-7 | 8-29 | 0.1-1.8 |
| t3 | 0.25-1 | 1-10 | 8-26 | 0.2-1.2 |
| t4 | 0.25-2 | 3-13 | 9-34 | 0.2-1.5 |
| t5 | 0.25-1.5 | 4-19 | 11-30 | 0-1 |

| hand (Upper) | points | max_hp | attack avg | upper_eff |
|---|---|---|---|---|
| t1 | 0.25-1 | 1-6 | 0-4 | 0.05-0.15 |
| t2 | 0.25-2.5 | 1-6 | 1-4 | 0.05-0.15 |
| t3 | 0.25-4.5 | 1-8 | 1-5 | 0.05-0.1 |
| t4 | 0.25-5 | 2-12 | 1-7.5 | 0.1-0.15 |
| t5 | 0.5-4 | 2-13 | 1-7.5 | 0.1-0.15 |

| foot (Lower) | points | max_hp | attack avg | lower_eff |
|---|---|---|---|---|
| t1 | 0.25-1 | 1-3 | 0-2 | 0.05-0.15 |
| t2 | 0.25-1.5 | 1-5 | 0-2.5 | 0.05-0.15 |
| t3 | 0.25-1.5 | 1-7 | 0-4 | 0.1-0.2 |
| t4 | 0.25-1 | 2-7 | 0-2.5 | 0.1-0.2 |
| t5 | 0.25-1.5 | 3-9 | 0-3.5 | 0.1-0.2 |

| extra | points | max_hp | size |
|---|---|---|---|
| t1 | 0.5-2.5 | 1-3 | 1-2 |
| t2-t3 | 0.5-3 | 1-5 / 1-8 | 1-2 |
| t4 | 0.5-3.5 | 1-10 | 1-2 |
| t5 | 0.5-3.5 | 2-13 | 1-3 |

Not checked by the test, but keep to the catalogue: head vision 4-12
(it is priced but worth nothing in a fight), leg `lower_damage` 0-1, foot
`evasion_mod` 0 (0.25-0.5 only on paws), hand `grip` 0-3 (grasping hands
≥ 1), arm and leg slots 0-1 (one `END_SLOT` when a hand or foot grows
there).

## 3. Elements

- `element` gives the body affinity equal to the part's **size**, and
  costs `PT_AFFINITY` 0.15 per size. Lightning costs 0.25 per size, plus
  0.5 if the part's attack or shot carries Lightning. A part's own price
  isn't rounded; a body rounds its element total up to 0.5 once
  (`points_el.rs`, GUESS).
- Each elemental status comes only from a part of its element: Burning
  from Fire, **Bleed only from Metal**, Muddy from Earth, Freezing from
  Water, Rotting from Wood, Numbed from Lightning (`el_data_tests`). Every
  lightning hit may numb by itself; Stun is for thunderclaps, petrifying
  gazes and the like. Poison, Slow, Weakened and the other statuses are
  neutral.
- Breaths, sprays, spit, glares and storm blasts are element-only: they
  don't sever or spill. Bites, claws and slams that carry an element stay
  physical.
- Set `affinity_only` when the part should resist the element but its
  attack stays plain (a dragon's head).
- `el_data_tests::tagged_parts_per_element` records the count of parts per
  element in the snapshots, so an elemental part needs a re-pin.

## 4. Extras

- An extra with a status (`Inflict` anywhere) or a `NaturalRanged` is
  priced by the formula: `round_half(1 + value - downsides)` +
  `point_bonus`, at the `StatusRates::DEFAULT` rates (poison 0.47,
  bleed 0.66, burning 0.31, slow 0.70, distracted 0.28, weakened 0.96
  are fitted by sim; the rest are GUESS). Don't hand-tune `point_bonus`
  to cancel the formula. `point_bonus` pays only for the extra's
  *other* effects.
- A plain extra costs 1 + `point_bonus`. Price its stats at the
  `StatRates` rates (1 point = +2 evasion, +15 speed, +2 accuracy,
  +2 vision, +1 protection, +1 regen, +2 carry, +10% redirect,
  +20% damage, +3 ranged evasion). Armour is 1.5 per point.
- Downsides (`Conspicuous`, `Fragile`, `ElementBane`, `OnUse`, negative
  stats) subtract at their rates.
- Pay `ONCE_PER_BODY_BONUS` (0.5) in `point_bonus` for `Leap`, `Burrow`
  or `Hesitate`, and for the batch 3 rules that don't stack (`StickyHide`,
  `Telekinesis`, `RiseAgain`, `ElementFed`, `Hollow`; see
  `pt_once_per_body`). Armored parts pay ≥ 0.5 (`audit_price_tests`).
- Two extras that do the same thing must cost the same.
- A mutation-only extra goes in `mutation_extras.rs`
  (`is_mutation_only`), so upgrades never offer it.

## 5. Danger zones (caps; the test enforces those marked ✓)

| zone | why (evaluation) | cap for new parts |
|---|---|---|
| small torsos ✓ | Size class comes from the torso alone. A size-1 or size-2 torso grafted onto a human measured +5 to +12 points when priced 1 to 1.5 (the re-price now charges for small size) | size ≥ 2 at tier 2 and up (size 1 only at tier 1); stay within the tier's size band |
| slithering bodies ✓ | A torso with `lower_speed`/`lower_evasion` keeps the human limbs **and** slithers: +9 to +12 measured, priced 1.5 to 2 | **none**: no new torso with `lower_speed` or `lower_evasion` > 0 until Chig decides |
| sharp-eyed heads ✓ | +1 accuracy ≈ +0.8 points measured, priced about 0.05 | `accuracy` ≤ 6. A head with no bite: `accuracy` ≤ 5 |
| slow legs ✓ | Legs at speed 3-6 are worth −4 to −6 and sit at the 0.25 floor | `lower_speed` ≥ 8 (≥ 12 preferred); fast legs within the band |
| still armour ✓ | `WhenStill(Armour)` measures +5 to +9 | `WhenStill` armour ≤ 1, with `point_bonus` ≥ 0.5 |
| cheap-leg mulch farms ✓ | Many floor-priced legs on a tier-1 body make a zero-risk farm worth 2× a kill (millipede, caterpillar, woodlouse; less so at the 0.25 floor) | torso limb slots ≤ 6 at tier 1, ≤ 8 above |
| big torsos | Size 4-5 torsos were over-priced by about 3 points; the re-price takes size off a torso's price, but hp still adds a lot | keep hp in the lower half of the band |
| torso slots | Slots are no longer priced and are worth nothing to the player | don't add slots for their own sake |
| redirect extras | A frail extra with `Redirect` pulls hits onto itself (telson tail −0.7) | `Redirect` only on extras with hp ≥ the tier's median |
| strong hands | Hand damage is a little under-priced | stay at or below the band's top |

## 6. Names, anatomy and order (audit tests)

- Each name is unique across every part (`no_two_parts_share_a_name`). It
  must make a clean describing word (`audit_engine_tests`: no
  "-yed"/"-ered"/"-inged", one word, no apostrophe).
- Verbs keep one damage type. Bite, nip, claw, gore, scratch, peck and
  snap are Sharp. Butt, lash, kick and stomp are Blunt.
- A hand is an Upper appendage, grasping, with `grip` ≥ 1. Anything on a
  leg is a Lower foot. Every walking leg has a foot. Wings take no slot.
  Long necks are structural.
- A lower tier never hits harder than a higher tier of the same sort
  (`audit_bugs`, `audit_dinos`, `audit_fantastic`).
- **Append** new parts and species to the end of their group folder's
  lists (`<folder>_list.rs`). Never reorder: part indices and random
  growth depend on order.
- New part data changes play, so re-pin the snapshots
  (`UPDATE_SNAPSHOTS=1 cargo test --release`). Mark invented
  numbers `GUESS` (`scripts/list-guesses.sh` lists them); a part that
  departs from its design gets a line in its group's `NOTES.md`.

## Checklist

1. Choose the tier (the lowest species that carries the part) and the
   category.
2. Set stats inside table 2. Check `point_value()` lands in the tier's
   price band, near the median.
3. Check section 5 and the element and extra rules.
4. Append to the folder's `<folder>_parts!` list (`<folder>_list.rs`).
   `cargo test --release part_rules` checks the bands and caps; then re-pin
   the snapshots and run the checks in `CLAUDE.md`.
