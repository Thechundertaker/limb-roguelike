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
- Keep aliens out of `docs/rules.md` and the encyclopedia: they are meant
  to surprise.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/aliens` lists them.
