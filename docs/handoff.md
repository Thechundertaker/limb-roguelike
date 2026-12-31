# Handoff

For an agent or person taking over this project with no earlier notes or
chats. Written 2026-12-31, at version 0.8.2.

It holds what the other files don't: how the project got here, what its owner
decided, what is open, and traps. How to work is in
[CLAUDE.md](../CLAUDE.md), every rule of the game in [rules.md](rules.md), and
what each file holds in [code-layout.md](code-layout.md). Where this file
disagrees with the code, trust the code and correct this file.

## The project in short

Proteusamphitheātrum is a turn-based ASCII roguelike on a grid, in Rust with
macroquad, for Windows, Linux and Android. The body is the build: every
creature, the player included, is a tree of parts that can be damaged, cut
off, grafted, grown and evolved.

- **Owner:** Chig (`Thechundertaker` on GitHub) decides the design. Almost all
  the code was written by AI agents to Chig's decisions.
- **Purpose:** a project for fun, not for money (Chig, 2026-12-24). It might go
  on Steam once it feels good enough, always with a note that AI was used.
- **Licence:** PolyForm Noncommercial 1.0.0. Leave `LICENSE` unmodified and
  keep the "Required Notice" line in the README.
- **State:** 0.8.2 is released for all three systems. `main` is clean, all
  2,175 tests pass, and no pull request or half-built feature is waiting.
- **History:** work began on 2026-12-10 in a private repo and moved here at
  0.6.1. That repo is an archive: if your clone's remote isn't
  `limb-roguelike`, make a new clone. Pull request numbers here start again at
  1, so a "PR 41" in an older comment can mean the archive's. Comments that
  name a `handoff/...` file mean private notes. They are built, so you don't
  need them.

## Getting started

Build steps are in the [README](../README.md), checks in `CLAUDE.md`.

- **On Windows**, Rust and its C++ build tools are enough to play and test.
  The scripts in `scripts/` are bash, so run them in Git Bash or WSL. Clone
  with `git clone -c core.autocrlf=false <url>`: Windows line endings break
  the scripts. Agents have built and tested only on Linux so far; the Windows
  release is cross-compiled there. If a native Windows build fails, that is
  new information, so write the fix down here.
- **On Linux**, install the libraries the README names first. Without
  `libasound2-dev` the build stops at `alsa-sys`.
- **Times:** the full test suite takes 45 seconds to 3 minutes to run,
  depending on the machine, after a first build of a few minutes.
- **Trying things out:** `--arena=crab` (one fight), `--theme=webs` (every
  floor that theme), `--gear` (every item), `--touch` (the phone's screen) and
  `--seed=N`. All are in [CONTROLS.md](../CONTROLS.md), "Command-line flags".
- **Releasing:** after the merge, run the Release workflow on `main`:
  `gh workflow run release.yml -f version=<version>`. The signing key for
  Android is a repository secret that the workflow already uses. Nobody needs
  to see it, and it must never be replaced: phones refuse an update signed
  with another key.

## How the code fits together

`src/game.rs` holds `Game`, the whole state of a run, with no drawing in it.
The player's choice becomes an `Action` (`src/game/action.rs`), which `Game`
carries out before every creature with enough energy takes its turn. The UI
(`src/ui/`) reads `Game` and draws it. Sounds and hit effects are noted during
the turn and played or drawn afterwards.

Four things hold everywhere:

- **A run is deterministic.** All chance in the rules comes from the seeded
  `Game::rng`. One extra roll shifts everything after it, so the fingerprint
  tests fail. For something added to a floor that shouldn't change the rest of
  the run, use dice of its own, as `src/game/junk.rs` does. Sound and drawing
  never touch the game's dice.
- **Creatures are data, rules are code.** A part's fields say what it has;
  `src/game/` decides what that does. A new rule follows
  [adding-a-rule.md](adding-a-rule.md), new parts follow
  [part-rules.md](part-rules.md).
- **Everything in `Game` is saved.** See "Saved state" in `CLAUDE.md`. Parts,
  gear and species are saved by name, so renaming one breaks old saves.
- **The UI must not show what the player can't know.** Ask
  `src/game/floor_ui.rs` and `src/game/last_seen.rs`.

A run, start to end: a random body made from a points budget; floors of 12 to
20 rooms with six generated creature types each; a guardian whose seals lock
the stairs; a choice of two floors at the stairs; a boss every fifth floor,
which can be fed mulch for more danger and better rewards; alien parts from fed
bosses, which lead to the alien fights and the endings. `rules.md` has all of
it.

## Working with Chig

- They are often away for hours. Finish the task, make the small choices, and
  list what you guessed. `CLAUDE.md`, "How far to go on your own", draws the
  line.
- When you need decisions, number the questions and recommend an answer to
  each. Chig answers by number.
- They are new to git. Give exact commands, one at a time.
- Report what you did and what you didn't check. "Not tried on a real phone" is
  useful; silence about it isn't.
- Show a new design before building it. A yes to a design covers the numbers
  you listed in it.
- The game's prose goes to a human writer through issues on the repo, from
  2026-12-31 on. `CLAUDE.md`, "How far to go on your own", says which text
  that is and what an issue needs.
- Numbers Chig chose are in `rules.md`, "Numbers Chig decided". Those marked
  `GUESS` in the code are open (`scripts/list-guesses.sh`).

## Settled: don't reopen

Decided by Chig. Raise one again only if they do.

**The core**
- No stairs back up. No meta progression. Death is final, with one suspend
  save.
- Death is losing the last working head. A torso isn't needed.
- No limit on limbs. New slots cost mulch, and more the further they are from a
  head.
- No rot or rejection of grafted parts. No character levels: parts gain
  acceptance by being used.
- Starting bodies are random, and strange ones are fine.
- Score comes from kills only.
- A swap takes 5 turns and filling an empty slot takes 1. No items are needed.

**Fights**
- Armour can stop a hit completely; there is no minimum of 1 damage. Two
  armoured fighters may never hurt each other, and that isn't a bug. Boss and
  alien fights are the exception, because there is no way out of them
  (`src/game/drawn_out.rs`).
- The player's limbs are disabled below 1 HP and destroyed only at -2 times
  their maximum.
- A human can't hold the size 4 halberd or scythe.
- Creatures next to you bite when the bite beats their shot.

**Floors and difficulty**
- Floor 1's budgets are lower than the sims' usual target on purpose. Don't
  search them back up.
- No tier 3 minds on floors 1 and 2.
- Deep floors sim as too easy (see "Open"). Chig wants to play first before
  creatures there hit harder.
- The first eight single-type floors are good as they are.

**Texts and sound**
- Where the creatures come from is never explained.
- The watching aliens sit behind one-way glass, so nothing they throw or spit
  can reach the arena. Only a mind of tier 3 or better can tell it is glass.
- The aliens count only other aliens as people one can commit a crime against.
- Dry, physical sounds for the game and retro ones for menus. No music.
  Creatures out of sight are silent.
- The tutorial's rooms are fine as they are.

**Turned down or put off, so don't pitch them unasked:** attacks that take
different amounts of time, off-hand actions, larger floors, a different
long-term field of view, weapon wear, light sources, clue lines in the log, an
extra line on the death screen, and an iPhone version.

## Kept quiet on purpose

Some of the late game is for players to find. `code-layout.md` names the files,
but `rules.md`, the patch notes and the release pages leave out what happens
there. That gap is deliberate (Chig), so don't fill it.

- When you work on something `rules.md` doesn't mention, read the comments at
  the top of its file first. Some say what no other text may give away.
- Don't describe such things in docs, patch notes, commit messages, pull
  request titles or texts, and add no hints or log lines about them in the
  game.
- Report anything about them to Chig directly, difficulty numbers included, and
  ask Chig for their texts: issues are public.
- `patchnotes/0.8.0.txt` shows the tone: "The trial goes deeper than it did.
  How deep is for you to find out."

## Open

Nothing is promised or half done. Check an item against the code before you
build on it, and delete it here when it ships.

**Waiting for Chig to play**
- **Deep floors.** For a player who keeps growing, the ordinary floors past
  floor 4 are nearly free (0 to 3% lost a floor), because budgets buy creatures
  health and numbers but hardly any accuracy or damage. Boss floors are the
  hard spots. Trials of stronger creatures are in
  [balance/whole-runs.md](balance/whole-runs.md).
- **Shooters.** 70 of the 103 measured are too hard for their tier from a
  distance, though fine side by side. Chig wants both in band
  ([balance/ranged.md](balance/ranged.md)). The celestials came later; 11 of
  their 17 shooters have the same problem.
- **Floors that sim harder than Halls:** Sacred Grove, Menagerie, Warren, Hive,
  Wolf Den and Bramble Maze. Chig called the floors they had played by
  2026-12-26 good, so change nothing without a report from play.
- **What the sims can't judge:** water, chasms, plants, webs, clouds, the
  maze's hunter, the shifting Coils, cells and loot differences.
- **Never tried by an agent:** the sound in play, a real phone, and saving and
  the tutorial on Windows.

**Small things nobody has picked up**
- The README says "Eight groups of creatures". There are nine since 0.6.4.
- At 640x480 the sidebar drew its controls over the parts list (seen at 0.5.2,
  not checked since).
- Mixed names can double a word, as in "bone giant giant orchid mantis".
- A boss's part healed up from 0 HP was once still marked disabled (bug hunt,
  0.7.5: Colosseum, seed 4, floor 9). `Body::refresh_disabled` may not run
  after that kind of healing.
- Two Colosseum games in the bug hunt had a single turn of about half a second.
- Nothing caps how many limbs a large budget can give a creature.

**Older code that breaks today's rules.** Some files are over 1,000 lines
(`src/main.rs`, `src/game/item_hits.rs`, `src/ui/encyclopedia.rs` and several
creature files), and some names still start with a batch prefix. Cleaning that
up needs Chig's yes and a pull request of its own.

## Traps

- **A snapshot that changed is a question.** If you meant to change play,
  re-pin it and explain the difference. If you didn't, you have a bug.
- **Balance by sim, not by feel.** A creature belongs in its tier's band when
  fought side by side. The sim player is a plain human in an empty hall.
- **Text for the player goes through a mind.** A dull mind can't read alien
  names or tell junk from rock. Use the helpers under "Easy to miss" in
  `CLAUDE.md`, or the text gives it away.
- **A tile that changes during play** goes through `Game::change_tile`, or the
  remembered map shows what the player hasn't seen.
- **The game's font lacks `ā`** and several symbols. `src/ui/title.rs` draws the
  name's bar by hand. Check any new symbol on screen.
- **The settings folder is still called `game`**, the first name, so that
  players keep their settings. Don't rename it.
- **The Android check in CI can fail by chance** on its virtual phone. Read its
  log before you run it again: it prints why the app ended, and a real bug once
  looked like a bad phone.
- **Android replaces the app's screen** when the phone's theme changes. The new
  one takes over the running game (`MainActivity.takeOver`, `src/platform.rs`).
- **New sounds:** most clips were generated with MOSS-SoundEffect v2.0, and Chig
  wants to keep using it. Sources and licences are in
  `assets/sounds/SOURCES.md`, where every new clip needs a line.
- **Two builds at once:** the one that merges second merges `main` in first and
  takes the next free version.

## What isn't in this repo

The core design document, the raw audio with its scripts, kept sim data and the
backup of the Android key are private to Chig. You don't need them for normal
work: the rules that came out of the design are in `rules.md`. If a task does
need one, ask Chig, and keep it out of this repo.

## Keeping this file true

Update it in the same pull request when something here ships, is decided or
turns out wrong. It describes now; git keeps the past. A rule of the game goes in
`rules.md` and a way of working in `CLAUDE.md`, so nothing is written twice.
