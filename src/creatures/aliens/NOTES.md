# Aliens: design notes

Why parts in this folder differ from their design, and the decisions
behind them. Add a short note here when a part departs from its design;
don't copy its stats.

- `ALIEN_PARTS` stays out of `ALL_PARTS`, so nothing grows, mutates into or
  evolves into an alien part. `save.rs` reads both lists.
- Every alien head has `ALIEN_INTELLIGENCE`: one working head makes any
  wearer tier 4 (Chig).
- No alien part may carry an effect that takes itself off the body, or that
  keeps a body alive without a head (`alien_part_tests.rs` checks it): it
  can't be destroyed, so the two would contradict each other.
- What a new effect gives a wearer below tier 4 is `ExtraEffect::at_share`
  in `src/body/alien.rs`.
- Intelligence from a translator is never cut to the wearer's share: the tier
  would follow from something the tier has scaled.
- What an antenna or eyestalks sense shows on the map, but can't be aimed at,
  like what the stairs show.
- The visor dome's beam is sharp, so it can sever; the ray emitter's is fire.
- The grafting claw's rule is the limb thief's. No alien is made with one,
  since aliens never graft (Chig).
- An alien is no species: the seed grows its body from its core outwards
  (`alien_builder.rs`), and a body that couldn't fight is grown again. The
  parts it gets in a fight are the first ones it grew, so it is the same
  alien at any strength; past its last part a bigger budget buys max HP.
- The core is the body's root, so nothing can cut it off (`alien_core.rs`).
- An alien always knows where the player is and never runs from them, even
  with every limb knocked out: its limbs are never destroyed, so its fight
  could go on for good otherwise.
- A fed boss wears one alien part a feeding level, and the picks are the only
  way to get any (Chig). Which ones follows from the seed and the floor, so
  feeding further adds parts to those of the level below. Its tier 4 mind makes
  them work whole; a boss that loses every mind drops to its own tier, and
  they weaken with it.
- The run's two conquerors (`conqueror_builder.rs`) are built like the other
  aliens, each round special parts of their own (Chig): the prisoner one, the
  Sergeant two. They have dice of their own, so the five others are the same
  as ever for a seed. Special parts have no affixes, sit among the first parts
  grown and are never the core.
- `CONQUEROR_PARTS` stays out of `ALIEN_PARTS` too: nobody can win one (Chig).
  Unlike the other alien parts they break for good at 0 HP (`Part::broken`),
  and their rule turns on the owner (`src/game/conqueror_rules.rs`).
- Both conquerors also get accuracy, speed and damage that no part of theirs
  explains (`Conqueror::prowess`), more on deeper floors. Without it nothing of
  theirs lands on a deep player (docs/balance/aliens.md).
- Keep aliens out of `docs/rules.md` and the encyclopedia: they are meant
  to surprise.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/aliens` lists them.
