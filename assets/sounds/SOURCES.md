# Where the sounds come from

Every clip is mono OGG Vorbis at 48 kHz, evened out in loudness. The files are
`<sound>-<take>.ogg`; which sound uses which is the `clips!` list in
`src/audio.rs`. The floors' background loops are `floor-<name>.ogg`; which floor
uses which is in `src/audio/background.rs`. They end where they begin. None needs a credit in the game.

| Files | Source | Licence |
| --- | --- | --- |
| `blade-*` | Kenney, RPG Audio: `knifeSlice`, `knifeSlice2`, `chop` | CC0 |
| `blow-*`, `soft-*`, `armour-*`, `shield-*` | Kenney, Impact Sounds: `impactPunch_heavy`, `impactSoft_medium`, `impactPlate_medium`, `impactMetal_heavy` (000 to 003) | CC0 |
| `teeth-*`, `point-*`, `lash-*`, `miss-*`, `sever-*`, `break-*`, `bow-*`, `crossbow-*`, `spit-*`, `warn-limb-*` | Generated for this game with MOSS-SoundEffect v2.0 | Model and code Apache 2.0 |
| `wood-*`, `fire-*`, `earth-*`, `metal-*`, `water-*`, `lightning-*`, `warn-aim-*`, `warn-mind-*`, `warn-heart-*`, `warn-status-*` | Generated the same way | Model and code Apache 2.0 |
| `voice-*`, `step-water-*`, `step-tar-*`, `drink-*`, `eat-*`, `flesh-*`, `spring-*`, `alarm-*`, `grow-*`, `evolve-*`, `heal-*`, `accept-*` | Generated the same way | Model and code Apache 2.0 |
| `alien-*` | Generated the same way, most of them mixed from two recordings | Model and code Apache 2.0 |
| `floor-*` | Generated the same way | Model and code Apache 2.0 |
| `paradise-*`, `web-*`, `tunnel-*`, `step-earth-*`, `stitch-*`, `plants-crush-*`, `chain-*`, `coils-*`, `maze-roar-*` | Generated the same way, then cut and mixed | Model and code Apache 2.0 |
| `handle-*`, `equip-*`, `reload-*`, `stairs-open-*` | Kenney, RPG Audio: `handleSmallLeather`, `dropLeather`, `drawKnife`, `clothBelt`, `cloth3`, `metalLatch`, `metalClick`, `doorOpen` | CC0 |
| `step-stone-*`, `step-plants-*`, `step-embers-*`, `step-glass-*`, `shatter-*` | Kenney, Impact Sounds: `footstep_concrete`, `footstep_grass`, `footstep_snow`, `impactGlass_light`, `impactGlass_medium` | CC0 |
| `seal-*`, `crumble-*`, `shrine-*`, `descend-*` | Mixed for this game from Kenney, Impact Sounds: `impactMining`, `impactBell_heavy`, `footstep_concrete` | CC0 |
| `menu-*` | Made by code for this game | Ours |

Kenney's packs: <https://kenney.nl/assets/rpg-audio>,
<https://kenney.nl/assets/impact-sounds>. The model:
<https://huggingface.co/OpenMOSS-Team/MOSS-SoundEffect-v2.0>.
