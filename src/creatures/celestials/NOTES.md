# Celestials: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/celestials` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets
(`TIER_BANDS` and `sim_bands` in `src/sim.rs`).

## Tier 1 (`celestials_tier1.rs`)

- Fallen star, stray halo, sunbeam and zephyr are a head with no torso, like
  the will-o'-wisp, so they drift at the speed of a body with no legs.
- Zephyr: its gust is its touch, not a shot. It flies (size 1): a wind isn't
  stopped by water or a chasm.
- Stray halo carries the same halo part as the angels, so cutting it off
  leaves a fallen light.
- Moon rabbit: both forepaws hold the pestle, and the hind legs do the
  hopping. The Wood is on its torso, because the elixir is already at the top
  of the tier 1 price band.
- Cupid and putto share their limbs.

## Tier 2 (`celestials_tier2.rs`)

- **Angel**: its wings are its own (+5 speed, flies up to size 3), not the
  shared feathered wings. With their +15 speed and +1 evasion on top of a
  halo and a spear, it beat the human too often even at the lowest torso HP
  its tier allows.
- **Huma**: its wings carry up to size 4, one more than most, since it is
  the bird that never lands.
- **Temple bell**: its armour is an effect on the bronze body itself, so it
  has no extra for it.

## Tier 3 (`celestials_tier3.rs`)

- **All-seeing eye:** with no torso to soak hits it lost nearly every
  fight, so its pupil makes it incorporeal as well as far-sighted.
- **Aurora:** it moves on its two hanging folds, which are legs without
  feet. Its crest strikes too: two folds alone were too weak.
- **Haetae:** "eats fire" is no rule of its own. Its water element is what
  stands up to fire.
- **Drangue:** its wings are too small to fly with. They only quicken it.
- **Fravashi:** the winged disc that carries it is an extra, as it has no
  legs.
- **Guardian angel, virtue:** their armour, halo and mending make them hard
  to kill, so their own HP is low for the tier.

## Tier 4 (`celestials_tier4.rs`)

- Black tortoise: it also swims, and its frost can freeze an attacker.
- Cherub: the second pair of wings is an extra of its own, which shields
  the body instead of adding flight.
- Dominion: it has no rally rule of its own. A mind of its class already
  rallies the room.
- Eclipse head: it hangs from a severed neck, which counts as its torso, so
  that a swallowed creature has something to cut out of. A head alone was
  far too weak, so the gullet strikes, and trailing hair adds a third blow
  and 2 armour. Its hovering is all its speed.
- Fallen angel: its broken halo is only a thorn. It has already fallen, so
  it has no halo rule to lose.
- Norn: the tapestry also armours the torso by 2. Body HP alone could not
  bring it into its band within the torso price limit.

## Tier 5 (`celestials_tier5.rs`)

- Demiurge: built like the legless serpents of `serpents_b3.rs`, eight
  plain segments with great belly scales for speed. No segment slithers by
  itself, so none breaks the cap on slithering torsos.
- Seraph: its six wings are three extras, one per pair. Only one pair
  flies; the others shield the head and dodge.
- Angel of death: its four wings are two pairs. It has no spawned weapon,
  because its blade is one of its hands.
- Zodiac: the signs that are no body part (the twins, the virgin, the
  scales, the water bearer) are left to its name. The goat's part is its
  hooves.
- Solar barque and throne: "armour 2" is on the hull and the seat, not on
  every part, which would leave a bare-handed human nothing to hurt.
