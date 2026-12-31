# Working on this repo

Proteusamphitheātrum, a grid-based ASCII roguelike in Rust (macroquad). Chig
owns the design and decides what the game should do. `docs/rules.md` has the
full rules and `docs/code-layout.md` says what each file holds.

## How far to go on your own

Chig is often away for hours, so finish the whole task: build, test, open
the PR, merge it, release it. These need no further question:

- Merging your own build PR once its CI check has passed, and raising the
  version by 0.0.1 unless the task says otherwise (Chig, 2026-12-16).
- Running the Release workflow for the new version (every version ships for
  Windows, Linux and Android; see "Version bumps").
- Re-pinning snapshots for a change that was meant to alter play or data.
- Choosing a number the design leaves open: mark it `GUESS` in the code and
  list it in the PR.

Ask Chig when a choice changes what the game is: a rule that differs from
what they decided, a cut feature, or a design that turns out not to work.
Carry on with the parts that don't depend on the answer.

**Writing goes to a human writer** (Chig, 2026-12-31). The game's own prose,
such as lore, descriptions, dialogue and endings, is not yours to write: open
an issue on the repo for it. Say where the text appears, what it must tell the
player, how long it can be, who speaks and to whom, and the file and name it
goes in. One issue per piece of work. Until the text arrives, build with a
short, plain stand-in and link the issue in the PR. You still write short
functional text (buttons, errors, log lines that report a rule), patch notes
and docs. Issues are public: for text about anything kept out of
`docs/rules.md` on purpose, ask Chig instead of opening one.

Handoffs, `NOTES.md` files and notes from other threads record what was
true when they were written. Where one disagrees with the code, trust the
code and correct the note. Decisions marked as Chig's stand until Chig
changes them.

## Programming practices

Chig asked for best practices from 2026-12-24 on. They apply to code you
write or change. Older code that breaks them is cleaned up only as its own
task that Chig has agreed to, never mixed into a feature.

**What goes in the repo**
- Source only, no binaries (Chig, 2026-12-24). Builds go on the GitHub
  releases page through the Release workflow, and docs link there. The
  exceptions are libraries under `third_party/`, the sounds in
  `assets/sounds/` (compiled into the game) and the README's screenshot.
  CI runs `scripts/check-binaries.sh`; ask Chig before adding to its list.
- Screenshots for a PR, raw audio, sim output and scratch files stay out.
- No keys, tokens or personal details, in files or commit messages.
- A new dependency needs a reason in the PR: what it saves, its licence,
  and that it is maintained. `Cargo.lock` is always committed.

**Code**
- One job per function, about 100 lines at most. Before adding a branch to
  a longer one, put the new part in its own function.
- New rules go in a file of their own under `src/game/` or `src/ui/`.
  `game.rs` and `body.rs` get no new features beyond the call into the new
  file. Keep files under 1,000 lines, tests aside.
- A file that grows too big is split into a folder of its own name:
  `src/game.rs` declares `src/game/strike.rs`, which starts with
  `use super::*;`. Its long inline tests go in `<name>/tests.rs`.
- Names say what a thing does. No new batch or thread prefixes (`ih_`,
  `ra_`, `b3_`): a reader can't know what they stand for.
- Look for an existing helper before writing one. The second copy of a
  block becomes a shared function.
- No `unwrap()`, `expect()` or `panic!` on anything that can fail while
  playing (files, saves, sound, input, a creature that may be gone): return
  a `Result` or handle the `None`. For what can't fail, use `expect` with
  the reason.
- Comments say why, not what. Delete dead code; git keeps it.
- Run `cargo fmt` before every commit; CI fails on unformatted code. The
  settings are in `rustfmt.toml`: lines up to 120 wide, so table rows stay
  on one line. Leave module lists in their order.
- Fix a warning rather than `allow` it. An `allow` needs its reason beside it.

**Tests and changes**
- A bug fix comes with a test that fails without it. A new rule comes with
  tests of what it does and of its edge cases.
- One subject per PR. Split a big build into PRs that each work alone, and
  keep moves and renames apart from changes in behaviour.
- A commit's first line says what changed; its body says why, when that
  isn't obvious.
- Before merging, read the whole diff as a reviewer would, fix what you
  find, and say in the PR what you checked. Then wait for CI (Chig,
  2026-12-22: check your own work before merging). Never merge on a red or
  unfinished check, and never push to `main` directly.

## Read only what the task needs

The source splits into three areas. Most tasks need one of them.

| Area | Where | Size | Read it when |
| --- | --- | --- | --- |
| Engine and game logic | `src/*.rs`, `src/game/`, `src/ui/` | ~50k lines | Almost always, but only the files for the task |
| Creature data | `src/creatures/` | ~27k lines | Adding, changing or balancing a creature, part or extra |
| Cross-module tests | `src/tests/` | ~21k lines | Changing behaviour a test covers, or a test fails |

Outside those cases, look things up in creatures and tests with grep. The
rules (`docs/rules.md`, 1,900 lines) and `docs/creatures.md` (generated,
218 KB) are also for looking things up: go to the heading you need. A task
about one creature group needs only that group's folder: its roster rows
and parts are listed in the folder's own `<folder>_list.rs`.

### Creature data (`src/creatures/`)

One folder per creature group, so a task about one group reads one
folder, and parallel agents can each own a folder without clashing.

| Folder | Group (`Group::`) |
| --- | --- |
| `arthropods/` | `Arthropod` |
| `mundane_animals/` | `Mundane` |
| `dinosaurs/` | `Dinosaur` |
| `mythic_beasts/` | `MythicBeast` |
| `humanoids/` | `Humanoid` |
| `oddities/` | `Oddity` (elementals, constructs, oddities) |
| `serpents/` | `Serpent` (dragons and serpents) |
| `undead/` | `Undead` |
| `celestials/` | `Celestial` |
| `aliens/` | none: the alien parts, kept out of `ALL_PARTS` |
| `shared/` | used by several groups, plus the `Young` |

A folder holds one file per batch of creatures (`undead_b3.rs`).
Every folder also has `<folder>_list.rs` (its species rows and parts) and
`NOTES.md` (why its creatures depart from the design).

- Each group file holds that group's parts and body builders. A file's
  first lines name its creatures; find a species with
  `grep -rn "pub fn <name>" src/creatures`.
- `shared/`: the human (`first_animals.rs`), builders and parts that
  several groups use (`fantastic.rs`, `fantastic_b2.rs`, `tier3.rs`,
  `ranged_e.rs`; `serpents/serpents_d2.rs` likewise holds the D2 helpers),
  shared extras and effect parts (`extras.rs`, `extras_c.rs`,
  `effects_*.rs`, `mutation_extras.rs`, `rules_b2.rs`), point values
  (`points.rs`, `points_el.rs`) and the brood young (`young.rs`).
- Every file module is re-exported from `creatures` (`mod.rs`), so paths
  never name the folder: `creatures::undead_b3::X`, `super::bugs::Y`.
  File names must stay unique across folders. A new file goes in its
  group's folder: add `pub mod` to that folder's `mod.rs` and the name to
  the matching `pub use` line in `creatures/mod.rs`.
- A part used by creatures of two or more groups belongs in `shared/`;
  a part used by one group stays in that group's folder.
- Each folder has a `<folder>_list.rs` (`arthropods/arthropods_list.rs`,
  ..., `shared/shared_list.rs`) with two lists:
  - `<folder>_species!`: one roster row per species (tier, name,
    optional key, diet, group, `family: [..]` tags for bane affixes, body
    builder). A new species is one row at the end of its group's list
    plus its body builder.
  - `<folder>_parts!`: every part defined in the folder that can be
    grown, grafted or upgraded into. A new part goes at the end of its
    folder's list.
  - Order matters (spawns, sims, part indices, random growth): append,
    never reorder. Paths in the lists resolve in `roster.rs` /
    `all_parts.rs`, so write them as the existing rows do
    (`bugs::giant_ant`, `&creatures::bugs::ANT_HEAD`).
- `roster.rs` and `all_parts.rs` (top level) only join the folders'
  lists in a fixed order (species in `Group` order with young last;
  parts with `shared/` first) and generate `Species`, `Species::ALL` and
  `ALL_PARTS`. A creature task doesn't touch them, so parallel agents,
  one per group folder, never edit the same file.
- `families.rs` (top level): `families(species)` and the tag rules
  (groups that must carry a family, only oozes untagged).
- Every roster row has a `group`: nine counted groups kept at the same
  size (75 today) plus `Young`; `src/tests/group_tests.rs` checks it.
- A new creature rule (a new `ExtraEffect`) follows `docs/adding-a-rule.md`:
  its facts in `src/rules.rs` (one match, no catch-all, so the compiler
  finds the rest), state in `src/game/rule_state.rs`, hook calls in
  `src/game/rule_hooks.rs`.
- Build parts and bodies with the shared helpers in
  `src/creatures/shared/parts.rs` (`use crate::creatures::parts::*;`:
  `sharp`/`blunt`/`hit`, `head`/`smart_head`, `torso`,
  `limb`/`leg`/`bare_leg`, `hand`/`foot`/`limb_end`, `extra`, and
  `assemble*`/`biped`/`four_legs` for bodies). Don't add per-file
  prefixed copies: pass batch values (slots, intelligence, grip) as
  arguments, or override with `PartDef { field: x, ..head(...) }`.
- New parts: follow `docs/part-rules.md` (bands, prices, danger zones; checked by `part_rules_tests.rs`).

`body.rs` re-exports the human and first seven animals (`first_animals`,
`mundane_first`, `arthropods_first`) and `ALL_PARTS`, and `game.rs`
re-exports `Species`, so `body::RAT_HEAD`, `body::ALL_PARTS` and
`game::Species` all still work.

A floor theme is a row in `src/theme.rs` (`themes!`), a file in
`src/mapgen/` and, if it has a rule of its own, a file in `src/game/`.

What a part does in play is decided by its fields (`ExtraEffect`,
`AttackDef`, `NaturalRanged`, element) and is carried out in `src/game/`.
Creature data holds no rules.

### Easy to miss

- `Part::name()` is what the player reads: symbols for an alien part they
  can't read (`src/alien_script.rs`). Show an attack's verb and damage through
  `Body::attack_text`, or it gives such a part away. Code that looks a part up by name uses `part.def.name`.
- `Gear::name()` is what the player reads too: junk (`src/game/junk.rs`) has
  another name for a clever mind. Use `Gear::base_name()` for the bare kind.
- Code that destroys parts tests `Body::is_spent`, not `hp <= 0`, and calls
  `Game::note_limbs(idx)` after changing the player's part HP: the player's
  limbs are only disabled below 1 HP and hold on until -2x their max HP.
- UI code takes `screen_width`, `screen_height`, `mouse_position`,
  `draw_text` and `measure_text` from `src/ui/scale.rs`, never macroquad's
  own, or the text size setting won't reach it. New keys also go in
  `src/ui/keys_screen.rs`.
- Input comes from `src/input.rs` (`is_key_pressed`, `mouse_wheel`, ...), never
  from macroquad, or a phone can't use it. A new key needs a button in
  `src/touch/buttons.rs` (`src/ui/body_screen/touch_buttons.rs` for the body
  screen), and a text that says "click", "wheel" or "Shift" a line in
  `src/touch/wording.rs`. Try it with `cargo run --release -- --touch`.
- A new attack verb needs a contact sound in `verb_contact`
  (`src/game/cues.rs`); a test lists the verbs without one. A new action
  or event worth hearing calls `cue_own` or `cue_at` next to its log line.
  Sounds are
  noted there as cues and played by `src/audio.rs`; its random pitch must
  never use `Game::rng`. A new clip goes in `assets/sounds/`, in the
  `clips!` list and in `SOURCES.md` there. A floor's background loop goes in
  `src/audio/background.rs` instead.
- A change to controls, the body screen, grafting or mulch can make the
  tutorial (`src/game/tutorial.rs`), the hints (`src/hints.rs`) or
  `CONTROLS.md` wrong, so check their text too.

### Saved state

`Game` and everything in it is saved through serde derives (`src/save.rs`),
so a new type kept there needs `#[derive(serde::Serialize,
serde::Deserialize)]`. A field that holds a `&'static PartDef`, a
`&'static GearDef`, a name (`names::Name`, not `&'static str`) or a
`HashMap` also needs `#[serde(with = "crate::save::by_name")]`. A new field
in a struct without a `Default` gets `#[serde(default)]` where it can, so
older saves still load. Never save an index into a static list. A new part
needs a name no other part has, and must be in its folder's parts list.

## Checks

- `cargo test --release` runs every test: about 45 s on 4 cores, after a
  first build of a minute or two. Release builds are incremental, so a
  rebuild after an edit takes seconds.
- While working, run the test file you touch by name
  (`cargo test --release el_data_tests`) or the quick tier
  (`cargo test --release -- --skip ::slow_`, about 10 s). The slowest tests
  are named `slow_*`; `cargo test --release ::slow_` runs only them. Run
  the full suite once before the PR; CI runs it again.
- The suite and the sims already use every core, so running two at once
  saves nothing. To save time, narrow what a run covers.
- Census tests (fingerprint hashes, per-element part counts, species
  affinities, natural tier 3 list, group size and similar lists) compare
  against `src/tests/snapshots.txt`. A refactor must leave it alone. A
  change meant to alter play, rules, log text or creature/part data
  re-pins it with one command: `UPDATE_SNAPSHOTS=1 cargo test --release`
  (or name the test), then explain the `git diff src/tests/snapshots.txt`
  in the PR description.
- Sim bands: a new species should sit in its tier's basic-human win band
  (`TIER_BANDS` in `src/sim.rs`). `SIM_GROUP=Undead` (or
  `SIM_FILE=undead_b4`, `SIM_ONLY=key,key`) `cargo test --release
  sim_bands -- --ignored --nocapture` prints only the species outside
  their band, and by how much. All species take about 4 minutes, one batch
  file a few seconds, so filter while tuning.
- Creatures that shoot: `SIM_JUDGED=shooters cargo test --release sim_ranged
  -- --ignored --nocapture` starts them 5 tiles off and at their preferred
  range, about 5 minutes (`SIM_ONLY` narrows it; `docs/balance/ranged.md`).
- Choirs and menders: `cargo test --release sim_friends -- --ignored
  --nocapture` plays three of a kind with and without the rule (10 s), since
  one on one their rules do little.
- Whole runs: `RUN_STYLES=1 RUN_FLOORS=6 RUN_N=160 cargo test --release
  sim_runs -- --ignored --nocapture` (`src/run_sim.rs`) has a bot play
  floors 1 to 6 with healing, gear and growth. It takes 3 to 5 minutes a
  style, less with fewer floors or games.
- Bosses: `BOSS_FLOORS=5 RUN_STYLES=0,1 RUN_N=96 cargo test --release
  sim_bosses -- --ignored --nocapture` plays boss fights with the whole-run
  bot's bodies: how many are lost and how long they last (a few minutes the
  first time, then seconds; `BOSS_TYPES=all` gives a row per creature type;
  `docs/balance/bosses.md`).
- Feeding: `RUN_N=96 cargo test --release sim_feeding -- --ignored
  --nocapture` plays floors 5 to 10 unfed and fed to each level (about 20
  minutes a player; `FEED_LEVELS`, `RUN_STYLES`; `docs/balance/feeding.md`).
  Players 8 and 9 wear every alien part and go for the ending.
- Machine floors: `RUN_STYLES=0 RUN_N=96 cargo test --release sim_trial --
  --ignored --nocapture` plays all of them one after the other with bodies
  from floor 25 (seconds once `BOSS_POOL` holds that floor, else long).
- Aliens: `RUN_STYLES=0 ALIEN_FLOORS=5 cargo test --release sim_aliens --
  --ignored --nocapture` plays both alien fights with the whole-run bot's
  bodies (seconds once `BOSS_POOL` holds that floor; `docs/balance/aliens.md`).
- Bug hunt: `src/bug_hunt.rs` plays every floor theme with bots, with
  random actions and by checking what can be reached, and looks for crashes,
  stuck games and broken state (`cargo test --release hunt_ -- --ignored
  --nocapture`; its first lines give the settings). Worth a run after a new
  floor, special room or creature rule.
- `cargo fmt --check` and `cargo clippy --release --all-targets -- -D
  warnings` must be clean.
- A test that plays many seeds for many turns runs them through
  `test_util::par_seeds` (one game per seed, on every core).
- A test whose setup needs something a seed happens to roll searches for a
  seed with `test_util::find_seed` instead of pinning one, so new creatures
  don't break it.
- Placeholder numbers are marked `GUESS` in code comments;
  `scripts/list-guesses.sh [path]` lists them. Don't add guess tables to
  the docs.
- Every pull request runs `.github/workflows/ci.yml` (tests, clippy,
  formatting, the check for committed binaries, and the Android app built and
  started on a virtual phone) with the latest stable toolchain,
  which can be stricter than a local one.
  Merge only once its check has passed.

### Tests by subject (`src/tests/`)

Files are in `src/tests/` unless a path is given. Review and audit files
(`review*_tests.rs`, `audit_*_tests.rs`, `*_review_tests.rs`) are named for
the review that wrote them; they are listed under what they test.

| Subject | Files |
| --- | --- |
| Behaviour guard (refactors must keep these) | `fingerprint_tests.rs` (`slow_fingerprint_*`), `snapshot.rs` + `snapshots.txt` |
| Bodies, slots, grafting, evolve, disabled limbs | `limb_tests.rs`, `slot_tests.rs`, `regrown_slot_tests.rs`, `edge_tests.rs`, `design5_tests.rs`, `review2_tests.rs` |
| Floors, rooms, stairs, seals, backfill, followers | `floor_tests.rs`, `cluster_tests.rs`, `review_tests.rs`, `review3_tests.rs` |
| What remembered tiles show | `last_seen_tests.rs` |
| Themes, water, chasms, tall plants and embers, swimming and flying | `terrain_tests.rs`, `src/theme.rs`, `src/mapgen/temple.rs` (`mod tests`) |
| Single-type floors: who lives there, second lives, springs | `single_type_tests.rs` |
| Single-type floors 2: bars and pens, tar, armed creatures, potions | `single_type2_tests.rs` |
| Webs: what they hold, burning them, walking over them | `webs_tests.rs` |
| Warren: who fits its tunnels, growing too big inside | `warren_tests.rs` |
| Paradise: who is calm, what turns a room, its treasures | `paradise_tests.rs` |
| Charnel House: who stitches what on, what drops again | `charnel_house_tests.rs` |
| Jungle: who flattens plants, how long a trail stays | `jungle_tests.rs` |
| Prison: its cells, breaking chains, who minds, freed prisoners | `prison_tests.rs` |
| Confluence: which element a room has, which blows take it | `confluence_tests.rs` |
| Cloudtops' clouds, the Bramble Maze's hunter, the Coils' shifts | `mod tests` in `src/game/`: `clouds.rs`, `maze_hunter.rs`, `coils.rs`; in `src/mapgen/`: `bramble_maze.rs`, `coils.rs` |
| Subtype floors: who lives there, the Hive's alarm, statues, the dark | `subtype_tests.rs` |
| Subtype floors 2: Wolf Den, roaming packs, Giants' Hall, Dragon Hoard | `subtype_floors_2_tests.rs` |
| The choice between two floors at the stairs | `stairs_choice_tests.rs`, `src/theme.rs`, `src/ui/stairs_menu.rs` (`mod tests`) |
| Boss floors: the two on offer, the arena's gate, the boss's heads and mind, its drops | `boss_floor_tests.rs`, `src/ui/stairs_menu.rs` (`mod tests`) |
| Each type of boss's arena and gimmick | `boss_gimmick_tests.rs` |
| Boss and alien fights that drag on | `drawn_out_tests.rs` |
| Feeding a boss floor, the picks from its boss | `src/game/feeding.rs`, `src/game/boss_picks.rs`, `src/ui/stairs_menu.rs` (`mod tests`) |
| Special rooms (vaults, nests, shrines, graft rooms) | `special_room_tests.rs`, `src/ui/special_ui.rs` (`mod tests`) |
| The graft room's operations: careful graft, guided evolve, reshaping a slot | `graft_room_tests.rs`, `src/ui/graft_table.rs` (`mod tests`) |
| Detaching your own parts | `detach_tests.rs` |
| Enemy AI, temperaments, intelligence tiers | `ai_tests.rs`, `t3_ai_tests.rs`, `src/game/ai_act/tests.rs` |
| Tier 3 species and the tier 3 notice | `t3_species_tests.rs`, `b4_t3_notice_tests.rs` |
| Creature rules, batch 2 | `b2_special_tests.rs`, `b2_strike_tests.rs` (grab, swallow, sweep), `b2_gaps_tests.rs`, `review4_tests.rs` |
| Creature rules, batch 3 | `b3_rules_tests.rs` (shared rules), `b3_corrode_tests.rs`, `b3_hex_tests.rs`, `b3_split_tests.rs`, `b3_tongue_tests.rs`, `b3_undead_tests.rs` |
| Celestials: their rules (halo, choir, mending, starfall, eye for an eye), what they hold | `mod tests` in `src/game/`: `halo.rs`, `choir_and_mending.rs`, `starfall.rs`, `eye_for_an_eye.rs`; `celestials_shared.rs`, `celestials_tier5.rs` |
| Alien parts: how much works, what takes one off, how it reads | `alien_part_tests.rs`, `src/alien_script.rs`, `src/ui/graft_table.rs` (`mod tests`) |
| The rules only alien parts have (senses, wall step, second pulse, ...) | `strange_rules_tests.rs` |
| The affixes on alien parts | `alien_affix_tests.rs` |
| The run's aliens (how they are built, their core), alien parts on bosses | `alien_fighter_tests.rs` |
| The run's two conquerors, what their special parts do | `mod tests` in `src/creatures/aliens/conqueror_builder.rs` and `src/game/conqueror_rules/tests.rs` |
| The two alien fights: what brings them on, the stairs, the fight, cameras and speech | `alien_fight_tests.rs`, `src/mapgen/alien_places.rs`, `src/ui/stairs_menu.rs` (`mod tests`) |
| Final offer: what brings it on, the prisoner and its chip, the Sergeant, his offers and summons | `final_offer_tests.rs`, `src/game/junk.rs`, `src/ui/stairs_menu.rs` (`mod tests`) |
| The bridge afterwards, more endings | `open_war_tests.rs`, `ship_tests.rs`, `src/mapgen/ship.rs` (`mod tests`) |
| The trial's machine floors: the way through, main machines, each floor's own rule | `trial_tests.rs`, `src/mapgen/trial.rs`, `src/creatures/trial_machines.rs` (`mod tests`) |
| The last machine floor and its endings, the cutscenes | `core_tests.rs`, `src/ui/cutscene/pictures.rs` (`mod tests`) |
| The aliens' offer after Freedom, the four endings, a victory in the scores | `ending_tests.rs`, `src/ui/ending.rs`, `src/scores.rs` (`mod tests`) |
| Extras and statuses | `extras_pass_tests.rs`, `extras_review_tests.rs`, `mutation_extras_tests.rs`, `status5_tests.rs` |
| Lightning's statuses (Numbed, Static charge) | `lightning_tests.rs` |
| Elements | `el_data_tests.rs`, `el_damage_tests.rs`, `el_status_tests.rs`, `el_mutation_tests.rs`, `el_review_tests.rs`, `el_ui_tests.rs` |
| Player use of creature rules, allies | `pcr_combat_tests.rs`, `pcr_stealth_tests.rs`, `pcr_allies_tests.rs`, `pcr_ui_tests.rs`, `pcr_review_tests.rs` |
| Items and gear | `gear_tests.rs`, `item_curse_tests.rs` |
| Junk and criminal chips | `junk_tests.rs`, `src/game/junk.rs` (`mod tests`) |
| Consumables (potions, organs) | `consumable_effects_tests.rs`, `consumable_spawn_tests.rs`, `consumable_ui_tests.rs`, `consumable_review_tests.rs` |
| Creature data, roster, points, part rules | `group_tests.rs`, `names_tests.rs`, `part_rules_tests.rs`, `audit_price_tests.rs`, `audit_bugs_tests.rs`, `audit_dinos_tests.rs`, `audit_fantastic_tests.rs`, `audit_mundane_tests.rs` |
| Engine fixes from the consistency audit | `audit_engine_tests.rs` |
| Saving a run, high scores, subject codes | `save_tests.rs`, `src/scores.rs`, `src/subject_code.rs`, `src/ui/code_screen.rs` (`mod tests`), `src/main.rs` (`mod main_tests`), `src/ui/main_menu.rs` (`mod tests`) |
| Tutorial, contextual hints, first run | `tutorial_tests.rs`, `src/first_run.rs` (`mod tests`), `src/main.rs` (`mod main_tests`), `src/settings.rs` (`mod tests`), `src/ui/main_menu.rs` (`mod tests`) |
| Run screen (journal), one letter per floor, seal mark | `run_info_tests.rs`, `src/ui/run_info.rs` (`mod tests`) |
| Body screen's slot pictures | `src/ui/slot_view.rs` (`mod tests`) |
| Customise UI, text size, message log, hits on the map, `?` screens, sidebar, attack menu | `mod tests` in `src/ui/`: `prefs.rs`, `customise.rs`, `scale.rs`, `message_log.rs`, `hits.rs`, `keys_screen.rs`, `sidebar.rs`, `attack_menu.rs` |
| Sound: the cues of a turn, the clips, the Sound screen | `sound_tests.rs`, `alien_sound_tests.rs` (the aliens' voice and their other sounds), `src/audio.rs`, `src/audio/background.rs`, `src/ui/sound_screen.rs` (`mod tests`) |
| Touch: gestures, buttons, wording, saving while playing | `mod tests` in `src/touch/`: `gestures.rs`, `buttons.rs`, `strips.rs`, `wording.rs`; `src/autosave.rs` |
| UI | `inspect_tests.rs`, `consumable_ui_tests.rs`, `el_ui_tests.rs`, `pcr_ui_tests.rs` |
| Fixes from the bug hunt | `bug_hunt_fix_tests.rs` |
| Generated docs | `docs_tests.rs` (`dump_creature_docs`, ignored) |
| Shared setup helpers | `src/test_util.rs` (`human_game`, `bare_arena`, `gearless_arena`, `spawn`, `sturdy`, `graft`, `find_seed`, `par_seeds`, ...) |

## Docs and balance results

- `README.md` is the front page: what the game is and how to run it. Rules
  go in `docs/rules.md`, and a new file gets a line in
  `docs/code-layout.md`.
- Creature threads leave those three alone, except that a new rule players
  see goes in `docs/rules.md`, "Creature rules". A note on why a creature or
  part departs from its design goes in its group folder's
  `src/creatures/<folder>/NOTES.md` (cross-group notes in
  `shared/NOTES.md`).
- `docs/creatures.md` is generated from the roster; never edit it by
  hand. Regenerate it with `cargo test --release dump_creature_docs --
  --ignored` when creatures change (no test checks it is current).
- Balance results live in `docs/balance/`, one file per topic, and are
  kept only while they describe the current game (Chig, 2026-12-21): a
  change that makes a file stale replaces or deletes it. Git keeps the
  history; there is no running log.

## Version bumps and patch notes

Every change that raises the version in `Cargo.toml` must add
`patchnotes/<version>.txt` (for example `patchnotes/0.4.0.txt`): plain
text, no Markdown, written for players, listing every change in that
patch. Then run `scripts/bump.sh <version>`: it sets the version in
`Cargo.toml` and `Cargo.lock` and writes `docs/release-notes/v<version>.md`
from the patch notes (the release workflow uses it for the GitHub release
page), so the notes are written once.

A change to the dependencies also re-runs `scripts/notices/write.sh`, which
writes `THIRD-PARTY-NOTICES.txt` (it ships in every download).

After the merge, run the Release workflow (`release.yml`) from `main` with
the version as its input. It builds Windows, Linux and Android and publishes
all three. The Android app is signed with the repository secret
`ANDROID_SIGNING_KEY`: every version must be signed with the same key, or it
doesn't install over the last one.

Patch notes cover only what players notice in the game. Anything that
only touches the codebase or doesn't change how the game plays (refactors,
tests, docs, tooling, speed-ups) is not listed one by one: it is covered by
a single line, "Continual improvements to game stability and performance".
A version with nothing else to say has only that line.
