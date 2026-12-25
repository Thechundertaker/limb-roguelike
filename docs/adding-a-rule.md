# Adding a creature rule

A rule is an `ExtraEffect` variant that a part carries, plus the game code
that carries it out. These are all the places a rule touches. The compiler
finds what is missing from 1 and 2, and tests catch a missing keyword; an
unhooked rule (5) or one with no test of its own (6) fails silently, so
play it in a test.

1. **Variant and description** (`src/body/extra_effect.rs`): add the variant to
   `ExtraEffect` with a doc comment, and its arm in `ExtraEffect::describe`.
2. **Rule facts** (`src/rules.rs`): add its arm in `ExtraEffect::facts`.
   The match has no catch-all, so the build stops until it is there. It sets:
   - `pool`: how mutation treats parts with it (`Normal`, `Rare`,
     `KeptOut`, `SpeciesRule`).
   - `once_per_body`: an index if a body uses it once however many parts
     carry it (raise `ONCE_PER_BODY_KINDS` in `points.rs` for a new index).
   - `ability`: the player ability it gives, if any (a new `AbilityKind`
     variant makes the compiler list its arms in `game/abilities.rs`).
   - `price`: how `creatures/shared/points.rs` prices it. `Status` needs an
     arm in `pt_effect_value`; `Downside` or `Stat` an arm in `pt_downside`
     (pricing the catalogue panics with a pointer if one is missing).
   - `keyword`: the tooltip phrase; add its `kw(...)` line in
     `build_glossary` (`src/ui/keywords.rs`). A test fails if it is missing.
   `ExtraEffect::at_share` (`src/body/alien.rs`) has no catch-all either: add
   the arm there that says what an alien part keeps of it when only part of it
   works.
3. **Game logic**: a new file `src/game/<rule>.rs` and its `mod` line in
   `src/game.rs`.
4. **State** (`src/game/rule_state.rs`): one field in `ActorRules`
   (per creature, `actor.rules.<x>`) and/or `WorldRules` (per run,
   `game.rules.<x>`). The type derives `Default`; nothing else to init.
5. **Hooks** (`src/game/rule_hooks.rs`): add its calls to the `rules_*`
   functions it needs (status immunity, shrugging a status, AI turn, before
   and after a hit, after a shot, each turn, cut, death, spawn). Append
   unless it must run earlier: order is RNG order, so moving an existing
   call changes fingerprints. Only a moment no hook covers needs a call in
   shared code, or a new `rules_*` hook point.
6. **Tests and data**: tests in `src/tests/`, the parts that carry it in
   their group folder, then `UPDATE_SNAPSHOTS=1 cargo test --release` and
   explain the snapshot diff in the PR. A rule players see goes in
   `docs/rules.md`, "Creature rules".
