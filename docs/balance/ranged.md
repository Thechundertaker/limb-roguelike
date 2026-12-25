# Creatures that shoot, from a distance (measured on v0.5.11)

A basic human against each species with a ranged part of its own, 500 fights a
cell. `tier-bands.md` starts both side by side with the creature always
aggressive. Here the creature has its real mind and the game's 25% chance of
gear, and the human waits for it to walk in. It starts 5 tiles off, or at the
longest range it can shoot ("preferred range"). Chig wants a creature in its
band on both (2026-12-15). Nothing was changed after this run.

    SIM_JUDGED=shooters cargo test --release sim_ranged -- --ignored --nocapture

`SIM_JUDGED=others SIM_SEEDS=150` gives the comparison group.

## Result

**70 of the 103 species are too hard for their tier on at least one of the two
starts, and none is too easy.** 59 are too hard at 5 tiles, 61 at preferred
range, 50 at both. 39 miss by 10 points or more.

Mean win % of the human:

| tier | band | shooters: side by side | 5 tiles | preferred range | the rest: side by side | 5 tiles | preferred range |
|---|---|---|---|---|---|---|---|
| 1 | 95-100 | 100 | 100 | 100 | 100 | 100 | 100 |
| 2 | 75-92 | 87 | 69 | 70 | 88 | 80 | 88 |
| 3 | 70-90 | 82 | 62 | 65 | 84 | 76 | 85 |
| 4 | 45-70 | 60 | 39 | 38 | 60 | 50 | 61 |
| 5 | 20-45 | 32 | 17 | 18 | 34 | 31 | 39 |

- The tiers were tuned side by side, where both kinds measure the same.
- A distance costs the human 14 to 22 points against a shooter and 4 to 10
  against anything else. "Preferred range" is mostly side by side for the
  rest, so it says little about them.
- **5 tiles and preferred range are about equally hard** (2 points apart at
  most on average). Judging the second one adds 11 species to the list:
  giant bolas spider, giant pistol shrimp, manticore, dragon, amaru, peluda,
  xiuhcoatl, azhdaha, bakunawa, fafnir and baykok.

## 10 points or more too hard

| creature | tier | band | side by side | 5 tiles | preferred range |
|---|---|---|---|---|---|
| strangle vine | 2 | 75-92 | 91 | 40 | 31 |
| rime wisp | 2 | 75-92 | 79 | 40 | 37 |
| brain in a jar | 4 | 45-70 | 65 | 13 | 13 |
| octopus | 2 | 75-92 | 79 | 44 | 49 |
| tatzelwurm | 2 | 75-92 | 84 | 47 | 67 |
| tanystropheus | 3 | 70-90 | 83 | 43 | 59 |
| bronze bull | 4 | 45-70 | 48 | 30 | 18 |
| cyclops | 4 | 45-70 | 63 | 19 | 20 |
| dilophosaurus | 3 | 70-90 | 75 | 45 | 73 |
| mimic | 3 | 70-90 | 81 | 46 | 62 |
| bone giant | 4 | 45-70 | 51 | 23 | 24 |
| pukwudgie | 2 | 75-92 | 89 | 53 | 53 |
| sandman | 4 | 45-70 | 58 | 24 | 26 |
| vouivre | 3 | 70-90 | 70 | 50 | 49 |
| efreet | 4 | 45-70 | 57 | 33 | 25 |
| jiaolong | 3 | 70-90 | 76 | 50 | 55 |
| gamayun | 3 | 70-90 | 81 | 51 | 54 |
| uraeus | 2 | 75-92 | 85 | 59 | 56 |
| thunder engine | 4 | 45-70 | 62 | 29 | 26 |
| witch | 3 | 70-90 | 87 | 51 | 51 |
| animated cauldron | 3 | 70-90 | 75 | 51 | 57 |
| kitsune | 3 | 70-90 | 87 | 63 | 52 |
| zmey | 4 | 45-70 | 64 | 27 | 46 |
| hellhound | 3 | 70-90 | 79 | 52 | 53 |
| uktena | 4 | 45-70 | 53 | 38 | 28 |
| xiuhcoatl | 3 | 70-90 | 80 | 72 | 53 |
| inkanyamba | 4 | 45-70 | 54 | 30 | 30 |
| headless mule | 3 | 70-90 | 79 | 55 | 57 |
| giant vinegaroon | 2 | 75-92 | 89 | 61 | 67 |
| duppy | 2 | 75-92 | 77 | 66 | 62 |
| boitata | 3 | 70-90 | 80 | 66 | 58 |
| mycelial mind | 5 | 20-45 | 30 | 8 | 13 |
| yuki-onna | 3 | 70-90 | 83 | 59 | 73 |
| storm drake | 3 | 70-90 | 85 | 59 | 68 |
| kulshedra | 4 | 45-70 | 60 | 39 | 34 |
| living grimoire | 3 | 70-90 | 87 | 59 | 59 |
| catoblepas | 3 | 70-90 | 77 | 60 | 59 |
| sand drake | 2 | 75-92 | 89 | 65 | 80 |
| jotun | 5 | 20-45 | 30 | 10 | 14 |

Less than that, with the points missed: giant spider (9), thundercloud (8), hecatoncheires (8), stymphalian bird (8), marid (8), mizuchi (7), umibozu (7), storm totem (7), skeleton archer (7), yinglong (7), orochi (7), baku (7), ya-te-veo (6), bakunawa (5), aswang (5), ryujin (5), hill giant (5), thunderbird (4), azhdaha (4), dragon (4), chimera (4), fafnir (4), qilin (2), amaru (2), peluda (1), sasquatch (1), baykok (1), skunk (1), giant pistol shrimp (1), giant bolas spider (1), manticore (under 1).

## The celestials (measured on v0.6.4)

Same sim, 17 more species with a ranged part. The counts and tables above
leave them out. 11 are too hard on at least one start, about the same share:

| creature | tier | band | side by side | 5 tiles | preferred range |
|---|---|---|---|---|---|
| kalavinka | 2 | 75-92 | 85 | 66 | 70 |
| peri | 2 | 75-92 | 82 | 62 | 36 |
| pleiad | 2 | 75-92 | 85 | 71 | 68 |
| firebird | 3 | 70-90 | 78 | 54 | 58 |
| gandharva | 3 | 70-90 | 75 | 64 | 62 |
| apkallu | 4 | 45-70 | 57 | 21 | 50 |
| dominion | 4 | 45-70 | 53 | 24 | 23 |
| azure dragon | 5 | 20-45 | 30 | 11 | 12 |
| demiurge | 5 | 20-45 | 25 | 12 | 12 |
| minokawa | 5 | 20-45 | 41 | 19 | 17 |
| zodiac | 5 | 20-45 | 29 | 18 | 17 |

## How far to trust it

- The human has no gear, never throws or shoots back, and uses no cover. In
  play a corner or a door should undo much of the distance (not measured), so read these as the worst
  case.
- A cell is good to about 4 points, so a miss of under 4 may be noise.
- The comparison group used 150 fights a cell; only its averages are used.
