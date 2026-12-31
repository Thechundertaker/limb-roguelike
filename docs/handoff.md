# Handoff

Written for an agent or developer picking up this project with no prior notes
or conversation history. Last updated 2026-12-31, at version 0.8.3.

This covers what the other docs don't: how the project got here, Chig's settled
design decisions, open items, and non-obvious pitfalls. Workflow and coding
rules live in [CLAUDE.md](../CLAUDE.md), the full game rules in
[rules.md](rules.md), and the source file map in
[code-layout.md](code-layout.md). If anything here disagrees with the code,
trust the code and update this file.

## The project at a glance

Proteusamphitheātrum is a grid-based, turn-based ASCII roguelike written in Rust
with macroquad for Windows, Linux, and Android. Your body is your build: every
creature, including the player, is a tree of parts that can be damaged, severed,
grafted, grown, and evolved.

- **Owner:** Chig (`Thechundertaker` on GitHub) owns the design. Almost all of
  the code was written by AI agents following Chig's decisions.
- **Purpose:** a hobby project rather than a commercial one (Chig, 2026-12-24).
  It may eventually go on Steam once it feels ready, clearly disclosing AI
  involvement.
- **Licence:** PolyForm Noncommercial 1.0.0. Leave `LICENSE` unmodified and
  keep the "Required Notice" line in the README.
- **Current state:** 0.8.3 is released on all three platforms. `main` is clean,
  all 2,188 tests pass, and there are no open pull requests or half-finished
  features.
- **History:** work started on 2026-12-10 in a private repo and moved here at
  0.6.1. That old repo is archived; if your clone's remote isn't
  `limb-roguelike`, make a fresh clone. PR numbering restarted at 1 here, so a
  "PR 41" in an older comment may refer to the archive. Comments referencing
  `handoff/...` point to private notes whose contents are already built, so
  you don't need them.

## Getting started

Build instructions are in the [README](../README.md), and check commands are in
`CLAUDE.md`.

- **Windows:** Rust and its C++ build tools are enough to play and test. The
  helper scripts in `scripts/` are bash, so run them via Git Bash or WSL.
  Clone with `git clone -c core.autocrlf=false <url>`, since Windows line
  endings break the scripts. Agents have only built and tested on Linux so far
  (Windows releases are cross-compiled there); if a native Windows build hits
  an issue, document the fix here.
- **Linux:** install the system libraries listed in the README first. Without
  `libasound2-dev`, the build fails on `alsa-sys`.
- **Timings:** the full test suite runs in 45 seconds to 3 minutes depending on
  hardware, after an initial build of a few minutes.
- **Trying things out:** `--arena=crab` (single fight), `--theme=webs` (every
  floor uses that theme), `--gear` (spawns every item), `--touch` (phone
  layout), and `--seed=N`. All flags are documented under "Command-line flags"
  in [CONTROLS.md](../CONTROLS.md).
- **Releasing:** once merged, trigger the Release workflow from `main`:
  `gh workflow run release.yml -f version=<version>`. The Android signing key
  is already stored as a repository secret used by the workflow. Nobody needs
  to view it, and it must never be replaced, because phones reject updates
  signed with a different key.

## How the code fits together

`src/game.rs` holds `Game`, the complete state of a run, with no rendering code
in it. Player input becomes an `Action` (`src/game/action.rs`), which `Game`
executes before every creature with enough energy takes its turn. The UI
(`src/ui/`) reads `Game` and renders it. Sound cues and hit effects are
recorded during the turn and played or drawn afterwards.

Four invariants apply across the codebase:

- **Runs are deterministic.** All gameplay randomness comes from the seeded
  `Game::rng`. Even one extra roll shifts everything downstream and breaks the
  fingerprint tests. If you add something to a floor that shouldn't perturb the
  rest of the run, give it its own RNG, as `src/game/junk.rs` does. Audio and
  rendering must never touch `Game::rng`.
- **Creatures are data; rules are code.** A part's fields describe what it has,
  and `src/game/` decides how that behaves. New rules follow
  [adding-a-rule.md](adding-a-rule.md), and new parts follow
  [part-rules.md](part-rules.md).
- **Everything in `Game` is saved.** See "Saved state" in `CLAUDE.md`. Parts,
  gear, and species are saved by name, so renaming one breaks old saves.
- **Don't leak hidden information in the UI.** Go through `src/game/floor_ui.rs`
  and `src/game/last_seen.rs` so the player only sees what they're allowed to
  know.

A typical run flows like this: you start with a random body built from a points
budget; descend through floors of 12 to 20 rooms populated with six generated
creature types each; defeat the floor's guardian to break the seals on the
stairs; pick one of two next floors at the stairs; face a boss every fifth
floor (which you can feed mulch for higher risk and better rewards); and earn
alien parts from fed bosses that lead toward the alien fights and the endings.
`rules.md` covers all of this in detail.

## Working with Chig

- Chig is often away for hours, so carry the task all the way through, make
  reasonable minor calls yourself, and list any assumptions or `GUESS` values.
  See "How far to go on your own" in `CLAUDE.md` for where to draw the line.
- When you need decisions, number your questions and recommend an answer for
  each. Chig replies by number.
- Chig is new to git, so give exact commands, one at a time.
- Be clear about both what you verified and what you didn't. Saying "not tested
  on a real phone" is genuinely helpful; staying silent about it isn't.
- Share a design proposal before implementing a new feature. A yes covers the
  numbers listed in that proposal.
- Starting 2026-12-31, the game's prose goes to a human writer via repository
  issues. See "How far to go on your own" in `CLAUDE.md` for which text that
  covers and what to include in an issue.
- Numbers Chig chose are listed in `rules.md` under "Numbers Chig decided".
  Open placeholder values are marked `GUESS` in the code
  (`scripts/list-guesses.sh`).

## Settled decisions (don't reopen)

These were decided by Chig. Bring one up again only if Chig does.

**Core design**
- No stairs back up, and no meta-progression. Death is permanent, with a single
  suspend save.
- You die when you lose your last working head. A torso isn't required.
- No hard cap on limbs. New slots cost mulch, scaling up the further they sit
  from a head.
- No rot or rejection on grafted parts, and no character levels. Parts build
  acceptance through use.
- Random starting bodies are intentional, and weird combinations are fine.
- Score comes from kills only.
- Swapping takes 5 turns and filling an empty slot takes 1, with no items
  required.

**Combat**
- Armour can completely negate a hit; there is no 1-damage minimum. Two heavily
  armoured fighters might never hurt each other, and that's fine. Boss and
  alien fights are the exception because you can't flee them
  (`src/game/drawn_out.rs`).
- Player limbs are disabled below 1 HP and destroyed only at -2x their maximum
  HP.
- A human can't wield the size-4 halberd or scythe.
- Adjacent creatures bite when their bite outperforms their ranged attack.

**Floors and difficulty**
- Floor 1's budgets are intentionally lower than the simulator's usual target.
  Don't tune them back up.
- No tier 3 minds on floors 1 or 2.
- Deep floors look too easy in simulations (see "Open"). Chig wants to playtest
  them before buffing enemies there.
- The first eight single-type floors are in a good place as they are.

**Writing and audio**
- Where the creatures come from is never explained.
- The watching aliens sit behind one-way glass, so nothing thrown or spat can
  reach the arena. Only a tier 3+ mind can tell it's glass.
- In alien law, only other aliens count as people you can commit a crime
  against.
- Dry, physical sounds in gameplay and retro sounds in menus. No music.
  Creatures out of sight stay silent.
- The tutorial rooms are good as they are.

**Rejected or deferred — don't pitch these unasked:** variable attack speeds,
off-hand actions, larger floors, a different long-term field of view, weapon
wear, light sources, clue lines in the log, an extra line on the death screen,
and an iOS port.

## Kept quiet on purpose

Some late-game content is left for players to discover on their own.
`code-layout.md` lists the source files, but `rules.md`, the patch notes, and
the release pages intentionally leave out what happens there. That omission is
Chig's call, so don't fill it in.

- Before working on anything `rules.md` doesn't cover, read the top-of-file
  comments first; some specify what public text must not reveal.
- Don't describe that content in docs, patch notes, commit messages, PR titles,
  or PR descriptions, and don't add in-game hints or log lines about it.
- Report findings about it directly to Chig, including difficulty numbers, and
  ask Chig directly for its text rather than opening a public issue.
- `patchnotes/0.8.0.txt` captures the right tone: "The trial goes deeper than
  it did. How deep is for you to find out."

## Open

Nothing here is promised or mid-flight. Verify any item against the code before
acting on it, and remove it here once it ships.

**Waiting on playtesting from Chig**
- **Deep floors.** For a player who keeps growing, ordinary floors past floor 4
  are nearly free (0% to 3% lost per floor), since budgets buy creatures health
  and numbers but almost no accuracy or damage. Boss floors are the real
  hurdles. Experiments with stronger creatures are in
  [balance/whole-runs.md](balance/whole-runs.md).
- **Shooters.** 70 of the 103 measured shooters are too strong for their tier
  at range, though balanced in melee. Chig wants both distances in band
  ([balance/ranged.md](balance/ranged.md)). The celestials landed later; 11 of
  their 17 shooters share the same issue.
- **Floors simulating harder than Halls:** Sacred Grove, Menagerie, Warren,
  Hive, Wolf Den, and Bramble Maze. Chig was happy with the floors they had
  played by 2026-12-26, so don't tune them without playtest feedback.
- **Things the sims can't evaluate:** water, chasms, tall plants, webs, clouds,
  the maze hunter, the shifting Coils, prison cells, and loot differences.
- **Untested by an agent so far:** audio in real play, running on a real phone,
  and saving plus the tutorial on Windows.

**Minor unaddressed issues**
- Two Colosseum games in the bug hunt hit a single turn taking roughly half a
  second.
- There is no cap on how many limbs a huge budget can grant a creature.

**Legacy code predating today's guidelines.** Several files exceed 1,000 lines
(`src/main.rs`, `src/game/item_hits.rs`, `src/ui/encyclopedia.rs`, and a few
creature files), and some older identifiers still carry batch prefixes.
Cleaning those up needs Chig's approval and its own dedicated PR.

## Pitfalls

- **Treat an unexpected snapshot diff as a bug.** If you meant to alter play,
  re-pin the snapshot and explain why. If you didn't, find out what changed.
- **Balance with the simulator, not intuition.** Creatures belong in their
  tier's band in melee against a plain human in an empty hall.
- **Filter player-facing text through the mind tier.** A low-intelligence mind
  can't read alien names or distinguish junk from rock. Use the helpers listed
  under "Easy to miss" in `CLAUDE.md`, or the UI will give things away.
- **Update tiles via `Game::change_tile`.** Otherwise the remembered map drifts
  out of sync with what the player actually saw. If the log tells the player
  about the change, use `change_known_tile`.
- **The game font lacks `ā`** and several symbols. `src/ui/title.rs` draws the
  macron manually. Always check new symbols on screen.
- **The settings folder is still named `game`** (the project's original name)
  so players keep their existing settings. Don't rename it.
- **Android CI can flake on the emulator.** Check the log before rerunning: it
  prints why the app exited, and a real bug once masqueraded as an emulator
  flake.
- **Android recreates the surface** when the system theme changes; the new
  surface takes over the live game (`MainActivity.takeOver`,
  `src/platform.rs`).
- **New sound clips:** most clips were generated with MOSS-SoundEffect v2.0,
  and Chig prefers sticking with it. Track sources and licences in
  `assets/sounds/SOURCES.md` for every clip you add.
- **Parallel PRs:** whichever merges second merges `main` in first and bumps to
  the next available version.

## Files kept outside this repo

The core design document, raw audio and generation scripts, archived simulation
data, and the Android signing key backup are kept privately by Chig. Normal
development doesn't need them — the rules distilled from the design doc are
all in `rules.md`. If a task genuinely needs one, ask Chig and keep it out of
the repo.

## Keeping this file up to date

Update this file in the same PR whenever something listed here ships, gets
decided, or turns out to be inaccurate. It reflects the present; git holds the
history. Game rules belong in `rules.md` and workflow rules in `CLAUDE.md`, so
nothing is duplicated.
