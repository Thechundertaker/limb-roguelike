# Humanoids: design notes

Why creatures in this folder differ from their design, and the decisions
behind them. Add a short note here when a creature departs from its
design; don't copy its stats.

- Stats, parts and extras of every species: `docs/creatures.md`,
  generated with `cargo test --release dump_creature_docs -- --ignored`.
- Placeholder numbers are marked `GUESS` in the code:
  `scripts/list-guesses.sh src/creatures/humanoids` lists them.
- Rules that players see: docs/rules.md, "Creature rules".

Every number is a GUESS tuned in the bump sim to the tier targets (basic
human win %: t1 95-100, t2 75-92, t3 70-90, t4 45-70, t5 20-45;
`TIER_BANDS` and `sim_bands` in `src/sim.rs`, current results in
`docs/balance/tier-bands.md`).

## Earlier humanoids

`humanoids_b1.rs` and `humanoids_b2.rs` hold the humanoids of the roster
and creature batch 2; `humanoids_t3.rs` the tier 3 batch (sphinx,
rakshasa, three-headed ogre; see `src/creatures/shared/NOTES.md`). The
ogre's club is the maul (6-11 blunt, two-handed), an existing two-handed
weapon; whatever else it was given goes in its pack.

## Creature batch 3 (`humanoids_b3.rs`)

Creature batch 3, humanoids (`src/creatures/humanoids/humanoids_b3.rs`, group
Humanoid, 58 species: goblin and jorogumo from the first 13 and the 56 of
"Humanoids: 56 more"), so the group holds 70. Bodies are head-rooted with
shared limbs per body size (wee, small, brawny, giant, titan folk). A
humanoid the doc says holds a weapon spawns holding real gear, like the
ogre's maul, and never drops it for its bare hands (`given_weapons`):
knife (goblin, witch), spear (kobold, cynocephalus, lizardman, redcap's
pike, valkyrie, devil's trident, nephilim, erlking), short sword
(hobgoblin, tengu, cambion, asura), club (blemmyes, oni, jotun, yaksha's
mace; two for the ettin). Tools with no gear item (gnome pick, knocker
hammer, dwarf and orc axes, the dokkaebi's magic club) are natural extras
that strike with every bump. The intelligent six (night hag, succubus,
valkyrie, witch, djinn, erlking) have intelligence 12: tier 3 behaviours,
loner or guardian only. The jotun is element-less: the rules builder picks
its element at spawn. Shared batch 3 rules sit on parts as data:
Hollow (blemmyes), Element-fed (nixie, dryad, cambion, vodyanoy, devil,
efreet, marid, erlking).

- Given weapons (`given_weapons`): pikes, tridents and bronze spears
  are spears, maces and iron clubs are clubs; the ettin gets two clubs,
  the asura one sword.
- The nixie's spit freezes (the design's Muddy is Earth's status); the
  asura's blows burn (the design's Kindled is a good status).
- Nephilim armour 1 and yaksha armour 1: the design's 3 and 2 gave 0%
  wins.
- The erlking's sleep comes in bursts every 6 turns: an every-turn aura
  slept a player forever.
- The hecatoncheires has six arms: the design's eight pass the 8-limb cap.
- The aswang's guise is hesitate 20%: the shapeshifter rule is for
  intelligent loners.

## Creature batch 4 (`humanoids_b4.rs`)

Five more humanoids (`src/creatures/humanoids/humanoids_b4.rs`, group
Humanoid, 75 in the group), on batch 3's shared limbs. None is
intelligent past tier 2 (smart heads, like the other humanoids). No new
rules: the extras use existing effects. The sasquatch is shy (prey) and
tagged Giant; the selkie is Humanoid and Aquatic.

## Reprice to the tier bands (2026-12-21)

Basic human bump win %, 500 seeds, before -> after. Each change is to a
part only that species uses, or to a new copy of a shared part.

- Minotaur (t4) 88.6 -> 54.2: `MINOTAUR_HAND` pound 2-3 -> 3-4,
  `MINOTAUR_TORSO` 20 -> 28 HP, `MINOTAUR_HOOF` kick 1-3 -> 2-3. Its gear
  chance is unchanged.
- Werewolf (t4) 73.0 -> 67.0: `WEREWOLF_TORSO` 18 -> 20 HP.
- Yeti (t4) 13.4 -> 60.4: the shared frost fur froze the attacker on
  every blow (three hits froze a basic human solid). The yeti now wears
  its own `YETI_FROST_FUR` (a copy of `FROST_FUR`): Freezing 1 for 3
  turns on 20% of the blows that strike it. Its stats are unchanged.
- Centaur (t4) 43.0 -> 54.2: built by `effects_d1::centaur`, then its
  human torso and hands are swapped for its own copies:
  `CENTAUR_MAN_TORSO` 13 HP (shared torso 14) and `CENTAUR_MAN_HAND`
  punch 1-3 (shared hand 2-3). The horse body stays the shared one.
- Cynocephalus (t2) 92.6 -> 88.8: `CYNOCEPHALUS_TORSO` 22 -> 30 HP.
- Ettin (t4) 72.8 -> 58.8: `ETTIN_TORSO` 26 -> 30 HP.
- Fomorian (t5) 45.4 -> 40.8: `FOMORIAN_TORSO` 75 -> 80 HP (85 priced
  past the tier 5 torso band), `FOMORIAN_HEAD` 16 -> 20 HP.

## Second re-price to the tier bands (2026-12-23)

Basic human bump win %, 500 seeds, before -> after.

- Lizardman (t2) 73.6 -> 76.2: `LIZARDMAN_TORSO` 14 -> 13 HP (12 priced
  below the tier 2 torso limit).

## Swimming and flying (themed floors)

- Winged people (harpy, tengu, siren, succubus, valkyrie, devil) have
  wings for size 3, the sphinx for size 4. They keep their wing leaps: a
  short burst on top of flying.
- The vodyanoy swims with its webbed hands and its gills. The nixie and
  the selkie have no fin or web, so the nixie's pond heart and the
  selkie's sealskin carry "swims" and can be grafted for it (Chig).
