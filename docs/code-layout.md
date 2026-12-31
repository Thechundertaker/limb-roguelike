# Code layout

What each file holds. A big file such as `src/game.rs` keeps its core and
declares the files in the folder of its own name (`src/game/`).

- `src/body.rs`: the part and body engine. `Body` itself is here; its folder
  holds part templates (`part_def.rs`, `part_copies.rs`, `part_prices.rs`,
  `extra_effect.rs`), one part of a body (`part.rs`, `part_stats.rs`), and
  what a body does: slots and acceptance (`growth.rs`), numbers worked out
  from parts (`derived_stats.rs`), gear (`gear_use.rs`), `attacks.rs`, cutting
  and grafting (`surgery.rs`), rows for the screens (`tree_view.rs`) and
  `random_start.rs`. It holds no creature data; it re-exports the first
  animals' parts and `ALL_PARTS` from `src/creatures`.
- `src/creatures/`: all creature data, one folder per creature group. Each
  group folder lists its species rows (tier, name, diet, group, families, body
  builder) and its parts in `<folder>_list.rs`; `roster.rs` joins them into
  `Species` and `all_parts.rs` into `ALL_PARTS` (order matters). The nine
  group folders (`arthropods/`, `mundane_animals/`, `dinosaurs/`,
  `mythic_beasts/`, `humanoids/`, `oddities/`, `serpents/`, `undead/`,
  `celestials/`) hold
  each group's parts and body builders, one file per batch (`*_first`, `*_b1`,
  `*_b2`, `*_b3`, `*_t3`, `*_ranged`, `*_d2`, plus the older `bugs.rs`,
  `mundane.rs`, `dinos_a.rs` and `dinos_b.rs`). `shared/` holds the extras and
  effect parts used across groups, the point formulas, the human, the builders
  and parts several groups share (`fantastic.rs`, `fantastic_b2.rs`,
  `tier3.rs`, `ranged_e.rs`) and the brood young. Every file module is
  re-exported from `creatures`, so paths like `creatures::undead_b3::X` skip
  the folder. Each group folder (and `shared/`) has a `NOTES.md` with the
  design decisions and deviations of its creatures. See CLAUDE.md for which
  files a task needs.
  `aliens/` is no counted group: it holds the alien parts, which are in
  neither `Species` nor `ALL_PARTS`.
- `src/body/alien.rs`: alien parts on a body: how much of one works for a
  wearer's intelligence tier (`Share`, `ExtraEffect::at_share`), and why no
  damage destroys one. `src/game/alien_parts.rs`: how one comes off (with the
  part it hangs from, or on a graft room's table), that a creature's
  dissolve, and those a fed boss wears. `src/game/alien_language.rs`: what
  the player makes of alien text, `src/alien_script.rs`: how that looks at
  each tier and acceptance. Tests in
  `src/tests/alien_part_tests.rs`.
- The rules only alien parts have: `src/game/strange_senses.rs` (seeing
  through walls, sensing creatures, going unseen), `src/game/strange_flesh.rs`
  (young shaken loose, a second pulse), `src/game/strange_strikes.rs`
  (striking whoever steps away, handing a status on, severing more often) and
  `src/game/wall_step.rs`. Tests in `src/tests/strange_rules_tests.rs`.
- `src/body/alien_affixes.rs`: the affixes on alien parts, and the copy of a
  template that has them. `src/game/affix_rules.rs`: the rules only they
  have. Tests in `src/tests/alien_affix_tests.rs`.
- The run's aliens: `src/creatures/aliens/alien_builder.rs` builds the five of
  them from the seed, and fits alien parts onto a boss.
  `src/body/alien_core.rs`: the part one lives by. `src/body/prowess.rs`: what
  the conquerors do better than their parts would. `src/game/alien_fighters.rs`:
  how one gets onto a floor, its gear and its name. Tests in
  `src/tests/alien_fighter_tests.rs`; `src/run_sim/aliens.rs` simulates them.
- The run's two conquerors: `src/creatures/aliens/conqueror_builder.rs` builds
  them round the special parts in `conqueror_parts.rs`. Each of those has a
  rule that turns on its owner once the part breaks: `src/body/conqueror.rs`
  (which there are, what broken means), `src/game/conqueror_rules.rs` (damage,
  steps and strikes; tests beside it), `src/game/claimed_limbs.rs` and
  `src/game/bombardment.rs`. `--arena=prisoner` starts next to one.
- `src/game/alien_fights.rs`: the two fights with them, what brings them on and
  where the stairs lead then. `src/mapgen/alien_places.rs`: the places.
  `src/game/alien_speech.rs`: the cameras and what aliens say. Tests in
  `src/tests/alien_fight_tests.rs`.
- `src/game/alien_sounds.rs`: which sounds aliens and their parts make. Tests in
  `src/tests/alien_sound_tests.rs`.
- `src/game/junk.rs`: junk in place of rocks and the aliens' criminal chips:
  their texts, and what each mind reads. Tests in `src/tests/junk_tests.rs`.
- `src/game/final_offer.rs`: Final offer: what brings it on, the condemned
  conqueror, the Sergeant as he waits, and his summons.
- `src/game/open_war.rs`: four more endings and their texts. Tests in
  `src/tests/open_war_tests.rs`. `src/game/ship.rs` and
  `src/mapgen/ship.rs`: what comes after it, and the things a player keeps
  for good. Tests in `src/tests/ship_tests.rs`.
- `src/theme/trial.rs`: the trial's machine floors, their order and texts.
  Rolls never offer them. `src/mapgen/trial.rs` and its folder build them,
  `src/game/trial.rs` fills them and has their main machines, and
  `src/game/trial/` has a file for each floor's rule. Tests in
  `src/tests/trial_tests.rs`. `src/game/trial/core.rs`: the last of them and
  its endings (`src/tests/core_tests.rs`). `src/ui/cutscene.rs` and its
  folder: the moving pictures after it.
- `src/creatures/trial_machines.rs`: the machines that work there, which are
  no species.
- `src/game/endings.rs`: the aliens' offers after Freedom and in Final offer, and the endings
  (all their texts); `src/ui/ending.rs`: its screen. Tests in
  `src/tests/ending_tests.rs`.
- `docs/creatures.md`: every species with its glyph, tier, size, mind, type,
  families, elements, speed, evasion, points, parts and extras. Generated,
  never edited by hand: `src/tests/docs_tests.rs` writes it with `cargo test
  --release dump_creature_docs -- --ignored`.
- `scripts/list-guesses.sh [path]`: lists every `GUESS` comment in `src/` (or
  under `path`) as `file:line: text`. Placeholder numbers are marked `GUESS`
  in the code; this is how to find them.
- `src/game.rs`: the rules with no drawing: the run (`Game`), the energy turn
  queue and pathfinding. Its folder holds the rest: `actor.rs`, `action.rs`
  (what the player can do), carrying it out (`player_turn.rs`,
  `item_actions.rs`, `body_actions.rs`, `detach.rs`), `pack.rs`, `throwing.rs`,
  `attack_choice.rs`, one blow (`strike.rs`), parts coming off and deaths
  (`cutting.rs`), `weapon_worth.rs` and `spawning.rs`.
- `src/game/status_fx.rs` and its folder: statuses, auras, bursts and natural
  shots.
- `src/game/ai.rs`, `ai_act.rs`, `diet.rs`: enemy minds: temperaments, who
  fights whom, line of fire, enemy turns by tier, room guards, bound creatures
  and roaming routes, and species types. Tests there and in
  `src/tests/ai_tests.rs`.
- `src/game/floors.rs`: entering a generated floor: the budgets, the creature
  types and room encounters, the guardian and its seals, the stairs and what is
  left behind, followers, the backfill creature, and what the player sees and
  remembers.
- `src/game/special_rooms.rs`: vaults, nests, shrines and graft rooms: where
  they go, what is in them, taking a prize and giving a part. Screens in
  `src/ui/special_ui.rs`, tests in `src/tests/special_room_tests.rs`.
- `src/game/boss_floor.rs`: boss floors: the two bosses on offer, the boss's
  heads and mind, the arena's gate, and what its death gives. The layout is in
  `src/mapgen/colosseum.rs`, tests in `src/tests/boss_floor_tests.rs`.
- `src/game/feeding.rs`: feeding a boss floor mulch: its price, and what it
  does to blows, score, gear and threat colours. The menu is in
  `src/ui/stairs_menu.rs`, the sims in `src/run_sim/feeding.rs`.
- `src/game/boss_picks.rs`: the picks from a fed boss's body, and its corpse
  that waits for them. The screen is `src/ui/boss_picks.rs`.
- `src/game/boss_gimmicks.rs` and `src/game/boss_gimmicks/`: what each type of
  boss does in its fight, one file per rule (`marks.rs`: blows shown a turn ahead). Its arena is in
  `src/mapgen/arenas.rs`, tests in `src/tests/boss_gimmick_tests.rs`.
- `src/game/drawn_out.rs`: when a boss or alien fight drags on, every hit gets
  through armour. Tests in `src/tests/drawn_out_tests.rs`.
- `src/game/graft_room.rs`: the operating table's operations. What they
  do to a body is in `src/body/table_surgery.rs`, the screen in
  `src/ui/graft_table.rs`, tests in `src/tests/graft_room_tests.rs`.
- `src/game/journal.rs`: the creature types seen, the kills on each floor and
  the best kill, for the run screen (`src/ui/run_info.rs`). It only records.
  Tests in `src/tests/run_info_tests.rs`.
- `src/game/grab.rs`: creature batch 2's strike rules: grab, swallow, sweep
  and bone-crusher. `src/game/natural_rules.rs`: the other batch 2 rules:
  burrow, brood, bone knit, hungry stitches, mimicry, moult and poison- and
  bleed-proof. Tests in `src/tests/b2_strike_tests.rs` and
  `src/tests/b2_special_tests.rs`.
- `src/game/tier3.rs`: the tier 3 species' own rules (lich stitching, dullahan
  head-taking, rakshasa disguise, ogre confusion); tests in
  `src/tests/t3_species_tests.rs`. `src/game/tier3_ai.rs`: what every tier 3
  creature does (retreat and heal, called shots, rally, picking its fights);
  tests in `src/tests/t3_ai_tests.rs`.
- Creature rules by batch (the data is in `src/creatures/`): batch 2's 11
  rules have body-side helpers in `src/creatures/shared/rules_b2.rs`. Creature
  batch 3: the arthropods' corroding bite is played in `src/game/corrosion.rs`
  (tests in `src/tests/b3_corrode_tests.rs`); the mundane animals' tongue pull
  and fear-proof in `src/game/tongue_pull.rs` (tests in
  `src/tests/b3_tongue_tests.rs`); the shared rules (sticky hide, snatch,
  telekinesis, rise again, element-fed, hollow, random-element species) in
  `src/game/grips_and_rising.rs` (tests in `src/tests/b3_rules_tests.rs`); the
  humanoids' hex, swell and given weapons in `src/game/hex_and_swell.rs`
  (tests in `src/tests/b3_hex_tests.rs`); the oddities' split and weak spot
  rules in `src/game/splitting.rs` (tests in `src/tests/b3_split_tests.rs`);
  the undead's incorporeal, raise dead and limb thief in
  `src/game/undead_rules.rs` (tests in `src/tests/b3_undead_tests.rs`).
  Dragons and serpents have no rules of their own.
- The celestials' rules, each with its tests: `src/game/halo.rs` (the fall),
  `src/game/choir_and_mending.rs` (also who counts as a friend),
  `src/game/starfall.rs` and `src/game/eye_for_an_eye.rs`.
- `src/game/t3_notice.rs`: the one-off notice the first time in a run a floor
  holds a tier 3 mind (tests in `src/tests/b4_t3_notice_tests.rs`).
- `src/game/floor_ui.rs`: what the screens may know about a floor (the stairs'
  state, creatures in view, click-to-walk over explored tiles), so the UI
  cannot show what is hidden.
- `src/game/last_seen.rs`: what the player last saw lying on each tile, and
  the tile itself where it has changed since (`known_tile`), which is what
  remembered tiles show (tests in `src/tests/last_seen_tests.rs`).
- `src/theme.rs`: the floor themes: which two the stairs offer, their names
  and who lives there (`Home`).
- `src/mapgen.rs`: floor generation: room clusters, doors, pillars, the start
  room and the stairs room. What each theme builds is in
  `src/mapgen/<theme>.rs`, and what several of them use in
  `src/mapgen/terrain.rs`.
- `src/game/second_life.rs` and `src/game/springs.rs`: the special rules of
  the Battlefield and the Sacred Grove; tests in
  `src/tests/single_type_tests.rs`.
- `src/game/pens.rs` and `src/game/garrison.rs`: the animals of the
  Menagerie's pens, and the Stronghold's armed creatures and armoury; tests in
  `src/tests/single_type2_tests.rs`.
- `src/game/webs.rs`: the webs of the Webs floor; tests in
  `src/tests/webs_tests.rs`. The Warren's tunnels are tiles that hold small
  bodies only (`map::Moves`), dug in `src/mapgen/warren.rs`; tests in
  `src/tests/warren_tests.rs`.
- `src/game/paradise.rs`: Paradise's calm creatures and its treasures; tests in
  `src/tests/paradise_tests.rs`.
- `src/game/loose_limbs.rs`: the Charnel House's loose limbs, which its undead
  stitch on as a zombie does (`src/game/natural_rules.rs`); tests in
  `src/tests/charnel_house_tests.rs`.
- `src/game/jungle.rs`: the trails big bodies cut through the Jungle's plants;
  tests in `src/tests/jungle_tests.rs`.
- `src/game/prison.rs`: the Prison's prisoners, their chains and who minds; tests
  in `src/tests/prison_tests.rs`.
- `src/game/confluence.rs`: the elements of the Confluence's rooms, and
  `Game::strike_element`, the one to ask for the element of a blow; tests in
  `src/tests/confluence_tests.rs`.
- `src/game/clouds.rs`, `src/game/maze_hunter.rs` and `src/game/coils.rs`: the
  drifting clouds of Cloudtops, the loner that hunts you through the Bramble
  Maze, and the ways that close and open in the Coils, each with its tests.
- `src/game/hive.rs`, `src/game/aerie.rs` and `src/game/statues.rs`: the
  special rules of the Hive, the Aerie and the Workshop; tests in
  `src/tests/subtype_tests.rs`.
- `src/game/hunting_packs.rs`: the packs that roam the Hunting Grounds; tests
  for it, the Wolf Den, the Giants' Hall and the Dragon Hoard in
  `src/tests/subtype_floors_2_tests.rs`.
- `src/game/terrain.rs`: who can cross water and chasms, and what happens on
  the way; tests in `src/tests/terrain_tests.rs`.
- `src/fov.rs`: the player's field of view (line of sight to every tile in
  range, so it always agrees with what can be shot at). The one place that
  decides what is in view, so it is easy to swap.
- `src/mutate.rs` and its folder: creature types and mutation: picking a
  template (`facts.rs`), spending a budget (`work.rs`), elements
  (`convert.rs`), names (`naming.rs`) and change lists (`describe.rs`).
- `src/names.rs`: personal names for loners and mutant guardians (voices,
  syllables); tests in `src/tests/names_tests.rs`.
- `src/tests/floor_tests.rs`: tests for floors, the field of view, stairs,
  seals, encounters, followers and backfill through the public API.
- `src/tests/stairs_choice_tests.rs`: tests for the choice between two floors.
- `src/tests/cluster_tests.rs`: tests for the stairs' view and the rocks in
  every room.
- `src/items.rs`: gear: weapons, launchers, ammo, shields and armour bases,
  their stats, and item stacks.
- `src/item_roll.rs`: item generation: materials, qualities, affixes,
  downsides, uniques, the generator and the `Gear` stat getters (read stats
  through them, never `def` directly).
- `src/item_body.rs`: worn and held gear on a body: rings, claw blades,
  fitting rules, gear stats, defence and gear points.
- `src/game/item_hits.rs` (weapon affixes on a hit, reach, sweep, nets),
  `src/game/item_defence.rs` (shield block, thorns, wards, turn affixes,
  moulting), `src/game/item_ranged.rs` (ammo kinds, reload, rocks in slings,
  ranged affixes, Make ammo), `src/game/item_curse.rs` (identification,
  curses, Cut off, Blessed potion); `src/ui/item_ui.rs` (quality colours, item
  panel lines, item keywords and encyclopedia).
- `src/creatures/families.rs`: creature family tag rules for bane affixes (the
  tags are in the roster rows). Held gear lives in `Body::grips`, worn armour
  on `Part::armour`; tests in `src/tests/gear_tests.rs`.
- `src/map.rs`: tiles, rooms, the hand-made map of the `--arena` test hall,
  line of sight and distance.
- `src/element.rs`: elements, the two cycles, affinity, cancelling and the
  damage multiplier; `src/game/element_fx.rs` hooks them into the game.
- `src/rng.rs`: a small seeded RNG so runs are replayable.
- `src/subject_code.rs`: the run's seed as the code a player sees and types;
  `src/ui/code_screen.rs` is the screen to type it on.
- `src/main.rs`: window and the main loop, plus zoom and panel dragging.
  `src/key_input.rs` reads the keys and mouse, and `src/map_keys.rs` acts on
  them on the map.
- `src/input.rs`: the keys, clicks and wheel every screen reads: macroquad's,
  and those of fingers. `src/touch.rs` is playing with fingers (on a phone, or
  with `--touch`); its folder holds what each gesture does (`gestures.rs`),
  which buttons each screen has (`buttons.rs`; the body screen's are in
  `src/ui/body_screen/touch_buttons.rs`), where they go (`strips.rs`) and
  texts about the mouse said for fingers (`wording.rs`).
- `src/platform.rs`: what Android needs that a desktop doesn't;
  `src/autosave.rs`: saving the run while it is played, on a phone.
- `android/`: the app around the game: its manifest, icon, signing
  certificate and two Java files that pass on what Android tells it.
  `scripts/package-android.sh` builds the APK.
- `src/settings.rs`: the remembered settings file.
- `src/first_run.rs`: when a run starts in the tutorial, and going on from it
  to floor 1.
- `src/game/tutorial.rs`: the tutorial's rooms and steps; `src/hints.rs`: the
  contextual hints; tests in `src/tests/tutorial_tests.rs`.
- `src/save.rs`: the save file (format, names for static data, where it
  lives); `src/scores.rs`: the two high score lists
  (`src/ui/scores_screen.rs` shows them); tests in
  `src/tests/save_tests.rs`.
- `src/game/cues.rs`: what a turn sounds like, noted for `src/audio.rs` to
  play; not saved. Also which contact sound each attack verb has.
- `src/audio.rs`: plays the cues and the menus' beeps (with Kira): the clips,
  which sounds of a busy turn are heard, pitch, distance and volume. The clips
  are in `assets/sounds/`, built into the game; `SOURCES.md` there says where
  each came from. `src/audio/background.rs` plays the floor's background loop
  and says which theme has which; `src/window_focus.rs` tells when the player
  is in another window. `src/ui/sound_screen.rs` is the "Sound" screen of the main
  menu.
- `src/game/hits.rs`: hits and misses noted for the map to show; not saved.
- `src/ui/`: drawing and screens: `world.rs` (map), `message_log.rs` (the log,
  its older messages on `L`, the last turns on the death screen), `hits.rs`
  (hits shown on the map), `scale.rs` (text size), `prefs.rs` (what is shown
  and in what order), `customise.rs` (the screen for it), `keys_screen.rs`
  (the `?` screens), `sidebar.rs` (its sections: stats, body at a glance,
  creatures in view, hover info), `attack_menu.rs` (aimed attacks),
  `ranged.rs` (throwing and firing: menu and targeting on the map),
  `body_screen.rs` (body tree and grafting), `slot_view.rs` (its pictures of
  body slots and gear slots), `swap_compare.rs` (the side-by-side swap
  comparison over the body screen), `tutorial_box.rs` (what to do in the
  tutorial), `death.rs` (the last screen, after a death or a victory), `element_ui.rs` (element words in the
  log, attack kinds, affinity and weak / resists text), `consumable_ui.rs`
  (potion and organ colours, hover lines and the Use steps; tests in
  `src/tests/consumable_ui_tests.rs`), `main_menu.rs` (the menu at launch and
  on Esc), `title.rs` (the game's name, and drawing it large), `encyclopedia.rs` (browse every part, status and element),
  `element_chart.rs` (the ASCII elemental chart), `wuxing.rs` (the ASCII Wu
  Xing pentagon on the main menu), `keywords.rs` (hover tooltips for game
  words such as "slithering", "bleeding" or "fire", and the glossary behind
  them) and `mod.rs` (shared layout, colours, the six element colours and
  helpers).
- `src/sim.rs` and its folder: balance sims. `src/run_sim.rs` and its folder:
  a bot that plays whole runs. `src/bug_hunt.rs`: looks for crashes and stuck
  games. None is part of the game; CLAUDE.md says how to run them.

The floor budget sim is an ignored test, run with
`cargo test --release sim_floors -- --ignored --nocapture`; its results
are reported in `docs/balance/floor-budgets.md`.

A new sidebar section or a new thing to hide is a row in
`src/ui/prefs.rs`. Every ui file gets `screen_width`, `mouse_position`,
`draw_text` and `measure_text` from `src/ui/scale.rs`, not from macroquad,
so that the text size applies to it.
