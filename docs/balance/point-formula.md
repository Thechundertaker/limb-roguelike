# Extras and status point formula (extras pass, 2026-12-16)

Still current: `src/creatures/shared/points.rs` and the extras fit in
`src/sim.rs` use the rates adopted here. Part prices themselves were
re-fitted in v0.3.4 (see `floor-budgets.md`); delete this file once the
extras rates are re-fitted.

Handoff section 1 (Chig 24): fit the status and ranged point formula
(`src/creatures/shared/points.rs`, `StatusRates::DEFAULT`) to the sim and report
where they disagree. Run:

    cargo test --release sim_extras_fit -- --ignored --nocapture

about 3.3 minutes on 4 cores (knobs in the comment above `sim_extras_fit`
in `src/sim.rs`).

### Method, in short

- **Fight**: a basic human (no gear, waits for a creature to walk in, then
  bumps) against a test creature 5 tiles away on an open row, always
  aggressive, the extra grown on its torso. All variants of a creature use
  the same seeds.
- **Four test creatures**, animal minds with no status or ranged extra of
  their own, from four tiers and shapes: wolf (t2, quadruped), mantis (t3,
  insect), griffin (t4, big winged quadruped), phoenix (t5, bird). Smart
  creatures are left out: they kite while a shot recharges, which changes
  what a shot is worth.
- **Yardstick** (replaces the old single reference extras): k random plain
  1-point extras (evasion, speed, accuracy, regen, protection, redirect;
  14 of them) added to the creature, k = 0..5, picked afresh per seed. One
  plain point is the average of that basket, not one extra's quirk. The
  human's win % is near-linear in k on the logit scale (largest bend 0.2
  points, phoenix), so an extra's **sim points = (logit of bare win % -
  logit of win % with the extra) / logit drop per plain point**, per
  creature, then averaged over the four.
- **Fit**: least squares of the formula's unrounded value against
  `sim points - 1 - point_bonus`, with a weak ridge pulling each rate
  towards Chig's guess. Two stages, because a shot is not free (see
  "What distorts it"): stage 1 fits every status rate on the 25 extras
  with no shot (auras, bursts, on-hit, when struck, screams), stage 2
  fits `ranged_damage` and `sleep` on the 24 shots with the status rates
  fixed. Each creature is also fitted alone.
- **Adoption rule**: a rate is adopted (rounded to 2 significant digits)
  when the data carry at least 40% of its fit (rather than the ridge), no
  per-creature fit is pinned at 0, and the per-creature fits agree
  (sd <= 0.35 x mean). Otherwise Chig's guess stays.
- **Noise**: a second run on other seeds (SIM_FIT_SEED=100000) gave
  poison 0.684, bleed 0.793, slow 0.677, distracted 0.263, frightened
  0.011, weakened 0.926 (this run: 0.685, 0.801, 0.687, 0.275, 0.011,
  0.941). Seed noise on a single extra's sim points is about 0.1; the
  spread between test creatures (the `sd` column) is the bigger error.

### Adopted rates

| rate | Chig's guess | new | why |
|---|---|---|---|
| poison | 1 per power x turn | **0.69** | 4 extras, stable |
| bleed | 1 | **0.8** | 2 extras that disagree (spit low, tusks high); stable on average |
| slow | 0.5 per turn per 10 speed | **0.69** | stable (cv 0.11); data share 0.47, data alone say ~0.85 |
| distracted | 0.25 per turn per accuracy | **0.28** | 6 extras, stable |
| frightened | 0.02 per turn per 1% | **0.011** | 4 extras, stable |
| weakened | 0.75 per turn per damage | **0.94** | 2 extras, stable |
| burning | 1 | 1 (kept) | fit gives 0: attacking in place counts as standing still and puts the flames out, so burning never burns a player who fights toe to toe |
| stun | 3 per turn | 3 (kept) | barely measured: the only stun extras with no shot give a 1-turn stun during the player's own turn, which runs out before it costs a turn |
| sleep | 2 per turn | 2 (kept) | one extra (fairy dust), a shot; fit 2.1 agrees with the guess |
| blinded | 0.25 per turn per tile | 0.25 (kept) | barely measured (data share 0.07); the data lean lower |
| exposed | 0.75 per turn per damage | 0.75 (kept) | one extra (acid drool), unstable across creatures (0.27-0.84) |
| ranged damage | x1 | x1 (kept) | fit gives 0: a shot replaces the creature's melee attack |

### Harness output

#### Extras fit: basic human vs test creature + extra, 3000 fights per variant and creature, 5 tiles, aggressive, no gear

##### Yardstick: human win % with k random plain 1-point extras added

| creature | tier | k=0 | k=1 | k=2 | k=3 | k=4 | k=5 | logit drop per point | bend (points) |
|---|---|---|---|---|---|---|---|---|---|
| wolf | 2 | 83.9 | 75.4 | 64.6 | 52.6 | 41.6 | 29.5 | 0.50 | 0.07 |
| mantis | 3 | 75.9 | 64.6 | 54.0 | 43.8 | 32.3 | 23.4 | 0.46 | 0.10 |
| griffin | 4 | 68.7 | 56.3 | 41.4 | 29.9 | 21.1 | 13.1 | 0.53 | 0.10 |
| phoenix | 5 | 34.8 | 22.5 | 13.9 | 8.3 | 4.2 | 1.9 | 0.65 | 0.20 |

##### The yardstick's plain extras one by one, in yardstick points (all priced 1)

| extra | wolf | mantis | griffin | phoenix | mean |
|---|---|---|---|---|---|
| cat whiskers | 1.71 | 1.10 | 1.07 | 1.08 | 1.24 |
| giant beetle wings | 1.79 | 2.10 | 2.07 | 1.57 | 1.88 |
| rat tail | 0.59 | 0.53 | 0.34 | 0.43 | 0.47 |
| hound nose | 0.54 | 0.43 | 0.31 | 0.32 | 0.40 |
| crab barnacles | 1.46 | 1.77 | 2.08 | 1.36 | 1.67 |
| compound eyes | 0.85 | 0.78 | 0.63 | 0.72 | 0.75 |
| gauzy wings | 0.92 | 0.71 | 2.95 | 2.26 | 1.71 |
| sensory legs | 1.27 | 1.02 | 0.95 | 0.95 | 1.05 |
| bushy tail | 1.59 | 2.03 | 1.88 | 1.34 | 1.71 |
| lithe spine | 1.27 | 1.02 | 0.95 | 0.95 | 1.05 |
| thick ruff | -0.05 | 0.34 | -0.59 | -0.03 | -0.08 |
| fox tail | 1.49 | 1.96 | 1.46 | 1.18 | 1.52 |
| tremor snout | 0.59 | 0.53 | 0.34 | 0.43 | 0.47 |
| heat pits | 0.85 | 0.78 | 0.63 | 0.72 | 0.75 |

##### Rates

Fit: least squares on the mean sim points (ridge 1 towards Chig's guesses); each creature fitted alone for stability. Stage 1 fits every status rate on the extras with no shot; stage 2 fits ranged_damage and sleep on the extras with a shot, the status rates fixed. `extras` = how many extras of its stage the rate prices; data share = how much of the fit comes from them rather than the ridge. Adopt when data share >= 0.4, no per-creature fit is at 0, and the per-creature cv <= 0.35.

| rate | guess | current | fitted (mean) | 2 sig. | ridge/10 | wolf | mantis | griffin | phoenix | cv | extras | data share | verdict |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| poison | 1 | 0.69 | 0.685 | 0.69 | 0.667 | 0.589 | 0.563 | 0.829 | 0.759 | 0.19 | 4 | 0.94 | adopt |
| bleed | 1 | 0.8 | 0.801 | 0.80 | 0.762 | 0.759 | 1.062 | 0.856 | 0.528 | 0.28 | 2 | 0.82 | adopt |
| burning | 1 | 1 | 0.006 | 0.0064 | 0.000 | 0.021 | 0.109 | 0.000 | 0.000 | 1.60 | 2 | 0.82 | keep: a fit hits 0 |
| stun | 3 | 3 | 1.319 | 1.3 | 0.000 | 1.406 | 1.453 | 1.101 | 1.316 | 0.12 | 2 | 0.15 | keep: barely measured |
| sleep | 2 | 2 | 2.076 | 2.1 | 2.303 | 1.720 | 2.848 | 1.767 | 1.969 | 0.25 | 1 | 0.17 | keep: barely measured |
| slow | 0.5 | 0.69 | 0.687 | 0.69 | 0.855 | 0.709 | 0.747 | 0.713 | 0.578 | 0.11 | 3 | 0.47 | adopt |
| distracted | 0.25 | 0.28 | 0.275 | 0.28 | 0.311 | 0.368 | 0.281 | 0.240 | 0.211 | 0.25 | 6 | 0.45 | adopt |
| frightened | 0.02 | 0.011 | 0.011 | 0.011 | 0.007 | 0.011 | 0.017 | 0.009 | 0.009 | 0.31 | 4 | 0.61 | adopt |
| blinded | 0.25 | 0.25 | 0.193 | 0.19 | 0.000 | 0.202 | 0.217 | 0.172 | 0.183 | 0.10 | 2 | 0.07 | keep: barely measured |
| weakened | 0.75 | 0.94 | 0.941 | 0.94 | 1.031 | 0.642 | 0.940 | 0.914 | 1.269 | 0.27 | 2 | 0.65 | adopt |
| exposed | 0.75 | 0.75 | 0.567 | 0.57 | 0.447 | 0.838 | 0.493 | 0.669 | 0.270 | 0.43 | 1 | 0.56 | keep: unstable |
| ranged_damage | 1 | 1 | 0.000 | 0 | 0.000 | 0.186 | 0.039 | 0.000 | 0.000 | 1.57 | 11 | 0.91 | keep: a fit hits 0 |

##### Status and ranged extras: formula vs sim

formula = points at the current `StatusRates::DEFAULT`; fitted = at the fitted rates; sim = mean over the test creatures of the plain points that give the same human win %; sd = spread across creatures; M = mutation-only.

| extra | what | M | bonus | formula | fitted | sim | sd | wolf | mantis | griffin | phoenix | diff (sim - formula) | flag |
|---|---|---|---|---|---|---|---|---|---|---|---|---|---|
| sticky tongue | shot |  | 0 | 2.5 | 1 | -3.03 | 0.30 | -2.61 | -3.32 | -3.16 | -3.04 | -5.53 | **>0.5** |
| urticating hairs | shot+AccuracyDown |  | 0.5 | 2 | 2 | 1.87 | 0.47 | 1.33 | 2.27 | 2.24 | 1.62 | -0.13 |  |
| quills | shot |  | 0.5 | 1.5 | 1 | 4.15 | 1.59 | 1.83 | 4.60 | 5.46 | 4.68 | +2.65 | **>0.5** |
| spray gland | shot |  | 0 | 2 | 1 | 0.93 | 0.29 | 1.16 | 1.19 | 0.68 | 0.68 | -1.07 | **>0.5** |
| tymbal | Slow aura |  | 0 | 1.5 | 1.5 | 1.79 | 0.20 | 1.82 | 1.87 | 1.97 | 1.50 | +0.29 |  |
| glow lantern | AccuracyDown aura |  | 0 | 1 | 1 | 1.24 | 0.32 | 1.71 | 1.10 | 1.07 | 1.08 | +0.24 |  |
| dust wings | AccuracyDown struck |  | 0.5 | 1.5 | 1.5 | 2.20 | 0.27 | 2.43 | 2.38 | 2.14 | 1.85 | +0.70 | **>0.5** |
| anticoagulant spit | Bleed on hit |  | 0 | 2 | 2 | 1.24 | 0.21 | 1.42 | 1.05 | 1.43 | 1.07 | -0.76 | **>0.5** |
| spinnerets | shot+Slow |  | 0 | 3.5 | 3.5 | 4.15 | 1.16 | 5.81 | 3.85 | 3.87 | 3.08 | +0.65 | **>0.5** |
| mane | AccuracyDown aura, Slow aura |  | 0 | 1.5 | 1.5 | 1.52 | 0.31 | 1.58 | 1.73 | 1.70 | 1.07 | +0.02 |  |
| parotoid glands | Poison struck |  | 0 | 2 | 2 | 1.74 | 0.42 | 1.33 | 2.25 | 1.91 | 1.46 | -0.26 |  |
| scent gland | shot+AccuracyDown |  | 0 | 1 | 1 | 1.40 | 0.34 | 1.81 | 1.47 | 0.99 | 1.33 | +0.40 |  |
| fairy dust | shot+Sleep |  | 0 | 1.5 | 1.5 | 1.55 | 0.70 | 1.08 | 2.58 | 1.14 | 1.41 | +0.05 |  |
| lesser gaze | shot+Stun |  | 0 | 1.5 | 1 | -1.28 | 0.17 | -1.25 | -1.30 | -1.49 | -1.07 | -2.78 | **>0.5** |
| shriek | AccuracyDown burst |  | 0 | 1 | 1 | 0.73 | 0.22 | 1.03 | 0.76 | 0.52 | 0.63 | -0.27 |  |
| root scream | Stun scream |  | 0 | 1.5 | 1 | 0.20 | 0.11 | 0.30 | 0.28 | 0.05 | 0.18 | -1.30 | **>0.5** |
| fire gland | shot |  | 0 | 2 | 1 | 0.83 | 0.42 | 1.33 | 0.83 | 0.83 | 0.31 | -1.17 | **>0.5** |
| fox fire | shot |  | 0 | 1.5 | 1 | 0.11 | 0.14 | 0.23 | 0.24 | -0.04 | 0.02 | -1.39 | **>0.5** |
| spike tail | shot |  | 0 | 2 | 1 | 2.25 | 0.36 | 2.51 | 2.51 | 2.22 | 1.75 | +0.25 |  |
| frost fur | Slow struck |  | 0 | 1.5 | 1.5 | 1.82 | 0.18 | 1.93 | 2.00 | 1.76 | 1.60 | +0.32 |  |
| venom stinger | Poison on hit |  | 0.5 | 2.5 | 2.5 | 2.22 | 0.42 | 2.59 | 2.14 | 2.48 | 1.66 | -0.28 |  |
| scorpion tail | Poison on hit |  | 1 | 3.5 | 3.5 | 3.80 | 0.99 | 3.41 | 2.59 | 4.44 | 4.75 | +0.30 |  |
| petrifying gaze | shot+Stun |  | 0 | 1 | 1 | 0.12 | 0.14 | 0.14 | 0.29 | -0.06 | 0.11 | -0.88 | **>0.5** |
| cobra hood | AccuracyDown aura |  | 0 | 1.5 | 1.5 | 1.36 | 0.29 | 1.79 | 1.25 | 1.20 | 1.19 | -0.14 |  |
| serpent mane | Poison struck |  | 0 | 2 | 2 | 2.26 | 0.41 | 2.00 | 2.88 | 2.16 | 2.02 | +0.26 |  |
| dragon fire gland | shot |  | 0 | 2.5 | 0.5 | 2.33 | 0.67 | 3.10 | 2.29 | 2.45 | 1.47 | -0.17 |  |
| water spout | shot |  | 0 | 1.5 | 1 | -0.22 | 0.26 | 0.05 | -0.14 | -0.56 | -0.23 | -1.72 | **>0.5** |
| spitting fangs | shot+AccuracyDown |  | 0 | 1.5 | 1.5 | 0.82 | 0.43 | 1.17 | 1.17 | 0.30 | 0.63 | -0.68 | **>0.5** |
| bolas | shot+Slow |  | 0 | 3 | 3 | 2.71 | 0.90 | 3.78 | 1.65 | 3.01 | 2.41 | -0.29 |  |
| pistol claw | shot+Stun |  | 0 | 1.5 | 1 | 0.58 | 0.26 | 0.74 | 0.86 | 0.39 | 0.34 | -0.92 | **>0.5** |
| cud pouch | shot+AccuracyDown |  | 0 | 1.5 | 1.5 | 0.30 | 0.32 | 0.31 | 0.70 | -0.09 | 0.28 | -1.20 | **>0.5** |
| storm crest | shot+Stun |  | 0 | 2 | 1 | 1.10 | 0.41 | 1.44 | 1.42 | 0.95 | 0.60 | -0.90 | **>0.5** |
| ink sac | AccuracyDown burst, Blinded burst | M | 0 | 1.5 | 1.5 | 1.02 | 0.28 | 1.27 | 1.25 | 0.75 | 0.81 | -0.48 |  |
| electric organ | Stun struck | M | 0 | 1.5 | 1 | 0.19 | 0.10 | 0.21 | 0.29 | 0.06 | 0.21 | -1.31 | **>0.5** |
| charging tusks | Bleed on hit | M | 0 | 2 | 2 | 3.03 | 0.84 | 2.69 | 4.17 | 3.04 | 2.20 | +1.03 | **>0.5** |
| rattle | Frightened aura | M | 0 | 1 | 1 | 1.50 | 0.19 | 1.39 | 1.76 | 1.53 | 1.34 | +0.50 | **>0.5** |
| bombardier gland | shot+Burning | M | 0 | 2 | 1 | 0.92 | 0.27 | 0.98 | 1.27 | 0.69 | 0.74 | -1.08 | **>0.5** |
| slime glands | Weakened struck | M | 0 | 1.5 | 1.5 | 1.84 | 0.34 | 1.46 | 2.27 | 1.70 | 1.92 | +0.34 |  |
| roaring larynx | Frightened burst | M | 0 | 1 | 1 | 0.19 | 0.18 | 0.40 | -0.02 | 0.14 | 0.23 | -0.81 | **>0.5** |
| blood-squirting eyes | shot+Blinded | M | 0 | 1.5 | 1.5 | 0.02 | 0.29 | -0.19 | 0.33 | -0.26 | 0.20 | -1.48 | **>0.5** |
| phoenix feathers | Burning struck | M | 0 | 2 | 1 | 1.80 | 0.34 | 1.77 | 2.29 | 1.66 | 1.50 | -0.20 |  |
| hellhound maw | Burning on hit | M | 0 | 3 | 1 | 0.22 | 0.10 | 0.27 | 0.32 | 0.09 | 0.19 | -2.78 | **>0.5** |
| dread mask | Frightened aura | M | 0 | 1 | 1 | 0.24 | 0.12 | 0.39 | 0.21 | 0.09 | 0.27 | -0.76 | **>0.5** |
| banshee throat | shot+Frightened | M | 0 | 1 | 1 | -0.14 | 0.17 | -0.18 | -0.06 | -0.37 | 0.03 | -1.14 | **>0.5** |
| hexing eye | shot+Exposed | M | 0 | 2 | 1.5 | 1.34 | 0.50 | 1.37 | 2.00 | 1.20 | 0.79 | -0.66 | **>0.5** |
| acid drool | Exposed on hit | M | 0 | 2 | 2 | 1.63 | 0.65 | 2.36 | 1.43 | 1.91 | 0.84 | -0.37 |  |
| gravecold heart | Weakened aura | M | 0 | 1.5 | 1.5 | 1.31 | 1.10 | 0.37 | 0.66 | 1.38 | 2.83 | -0.19 |  |
| mirror scales | Blinded struck | M | 0 | 1 | 1 | 0.30 | 0.22 | 0.31 | 0.60 | 0.06 | 0.23 | -0.70 | **>0.5** |
| nightmare horn | Frightened on hit | M | 0 | 1.5 | 1.5 | 1.58 | 0.37 | 1.49 | 2.12 | 1.37 | 1.35 | +0.08 |  |

formula and sim disagree by more than 0.5 points: 27 of 49: sticky tongue (-5.5), quills (+2.6), spray gland (-1.1), dust wings (+0.7), anticoagulant spit (-0.8), spinnerets (+0.7), lesser gaze (-2.8), root scream (-1.3), fire gland (-1.2), fox fire (-1.4), petrifying gaze (-0.9), water spout (-1.7), spitting fangs (-0.7), pistol claw (-0.9), cud pouch (-1.2), storm crest (-0.9), electric organ (-1.3), charging tusks (+1.0), rattle (+0.5), bombardier gland (-1.1), roaring larynx (-0.8), blood-squirting eyes (-1.5), hellhound maw (-2.8), dread mask (-0.8), banshee throat (-1.1), hexing eye (-0.7), mirror scales (-0.7)

#### Species (1000 fights each): logit(human win) = 4.13 -0.271 x points (least squares over the 64 species the human wins under 99% against)

| species | tier | target | old pts | new pts | human win % | implied at old | implied at new | status |
|---|---|---|---|---|---|---|---|---|
| eagle | 3 | 70-90 | 9.5 | 9.5 | 91.0 | 82.5 | 82.5 | fight out of target |
| horse | 3 | 70-90 | 9.5 | 9.5 | 92.6 | 82.5 | 82.5 | fight out of target |
| giant rhinoceros beetle | 3 | 70-90 | 10.5 | 10.5 | 94.7 | 78.3 | 78.3 | fight out of target |
| elephant | 4 | 45-70 | 11 | 11 | 80.8 | 75.9 | 75.9 | fight out of target |
| frog | 1 | 95-100 | 5.5 | 6.5 | 100.0 | 93.3 | 91.4 | points out (already) |
| minotaur | 4 | 45-70 | 14.5 | 14.5 | 72.2 | 54.9 | 54.9 | fight out of target |
| unicorn | 4 | 45-70 | 11 | 11 | 86.6 | 75.9 | 75.9 | fight out of target |
| giant tarantula | 3 | 70-90 | 8.5 | 9 | 83.9 | 86.1 | 84.4 | ok |
| badger | 2 | 75-92 | 7.5 | 7.5 | 96.1 | 89.0 | 89.0 | fight out of target |
| porcupine | 2 | 75-92 | 6 | 5.5 | 94.9 | 92.4 | 93.3 | points out (already) |
| bear | 3 | 70-90 | 10.5 | 10.5 | 90.6 | 78.3 | 78.3 | fight out of target |
| tortoise | 2 | 75-92 | 7 | 7 | 92.4 | 90.3 | 90.3 | fight out of target |
| salamander | 2 | 75-92 | 7.5 | 7.5 | 92.2 | 89.0 | 89.0 | fight out of target |
| giant bombardier beetle | 2 | 75-92 | 9.5 | 10 | 78.2 | 82.5 | 80.5 | ok |
| giant cicada | 2 | 75-92 | 8 | 8.5 | 82.0 | 87.7 | 86.1 | ok |
| giant firefly | 1 | 95-100 | 7 | 6.5 | 100.0 | 90.3 | 91.4 | points out (already) |
| giant mosquito | 2 | 75-92 | 8 | 8.5 | 92.1 | 87.7 | 86.1 | fight out of target |
| giant spider | 2 | 75-92 | 8.5 | 10.5 | 86.2 | 86.1 | 78.3 | ok |
| toad | 1 | 95-100 | 5 | 6 | 100.0 | 94.1 | 92.4 | points out (already) |
| skunk | 2 | 75-92 | 8 | 7.5 | 87.2 | 87.7 | 89.0 | ok |
| harpy | 3 | 70-90 | 10 | 9.5 | 77.9 | 80.5 | 82.5 | ok |
| mandrake | 1 | 95-100 | 4 | 4.5 | 100.0 | 95.5 | 94.8 | pushed out by points |
| yeti | 4 | 45-70 | 11.5 | 11.5 | 43.8 | 73.3 | 73.3 | fight out of target |
| giant fire ant | 2 | 75-92 | 8.5 | 9 | 91.3 | 86.1 | 84.4 | ok |
| giant wasp | 2 | 75-92 | 8.5 | 9 | 93.8 | 86.1 | 84.4 | fight out of target |
| giant hornet | 3 | 70-90 | 9 | 9.5 | 89.2 | 84.4 | 82.5 | ok |
| giant scorpion | 3 | 70-90 | 12.5 | 13.5 | 87.9 | 67.7 | 61.5 | points out (already) |
| centaur | 4 | 45-70 | 12.5 | 12.5 | 71.0 | 67.7 | 67.7 | fight out of target |
| basilisk | 4 | 45-70 | 6 | 5 | 67.8 | 92.4 | 94.1 | points out (already) |
| giant bolas spider | 2 | 75-92 | 8.5 | 10 | 79.8 | 86.1 | 80.5 | ok |

species pushed out of their tier target by the new points: 1 (mandrake)

(ran in 198 s)

### The 27 disagreements (|sim - formula| > 0.5), by cause

At Chig's guessed rates 32 of the 49 extras disagreed (same run); the
adopted rates bring it to 27. Most of what is left is not a rate problem:

1. **A shot replaces a melee attack** (15): sticky tongue -5.5, lesser
   gaze -2.8, water spout -1.7, blood-squirting eyes -1.5, fox fire -1.4,
   cud pouch -1.2, fire gland -1.2, banshee throat -1.1, bombardier gland
   -1.1, spray gland -1.1, pistol claw -0.9, storm crest -0.9, petrifying
   gaze -0.9, spitting fangs -0.7, hexing eye -0.7. An aggressive creature
   fires whenever a shot is ready (`enemy_try_ranged` runs before the
   bump, even when adjacent), so a weak shot takes the place of a strong
   bite. Sticky tongue (recharge 0) fires every turn and the creature
   never bites again; 0-damage shots (lesser gaze, banshee wail,
   blood squirt) are pure loss on a turn they replace. This is why
   `ranged_damage` fits to 0. Fix options for Chig: the AI only shoots
   when not adjacent (or when the shot beats its best melee attack), or
   the formula subtracts the melee attack a shot replaces.
2. **Status given during the player's own turn loses its first turn**
   (3): electric organ -1.3, root scream -1.3, mirror scales -0.7. From
   the code: the player's action ends with `end_turn_effects(PLAYER_ID)`,
   which ticks every status, so a 1-turn stun from an `OnStruck` or
   `ScreamWhenHit` is gone before the player's next turn (a 2-turn
   blind lasts 1). Game-rule question for Chig/the reviewer: either
   statuses skip the tick of the turn they were given in, or the formula
   prices when-struck statuses at turns - 1.
3. **Burning does nothing to a fighter who stands still** (1):
   hellhound maw -2.8 (bombardier gland's burning shot also). Attacking
   in place counts as standing still, which puts the flames out before
   they deal damage. Phoenix feathers only looks right because its +10
   speed (no point bonus) carries it.
4. **Frightened is weak when the creature just follows** (2): dread mask
   -0.8, roaring larynx -0.8. A frightened step away costs the player a
   turn, but the creature spends its turn closing in again. The adopted
   rate (0.011) already halves the guess; auras with 1 turn still read high.
5. **Unpriced extra stats (hand bonus too low)** (4): quills +2.6 (its 2
   sharp thorns hit back on every bump; bonus 0.5), charging tusks +1.0
   (Charge 4, bonus 0), dust wings +0.7, rattle +0.5 (Hesitate 20, bonus
   0). Phoenix feathers (+10 speed) and nightmare horn (Charge 3) have the
   same issue but land inside 0.5.
6. **Slow shots worth more than the formula** (1): spinnerets +0.7 even at
   3.5 points: a slowed human gives the creature extra turns.
7. **Bleed on hit** (1): anticoagulant spit -0.8 while charging tusks
   (bleed on a charge) read high; the bleed rate is a compromise of the
   two.

### Species

Points do not change a fight, so "pushed out of tier" means: fit logit
(human win %) against total points over the 64 species the human beats
less than 99% of the time, then ask whether a species' new points imply a
win % outside its tier target where its old points (main 2cbba68) did not.
Old points from the harness's old-rule function match a build of main
exactly for every species.

- **Pushed out by the new points: 1, mandrake** (t1, 4 -> 4.5 points,
  implied 95.5% -> 94.8% against 95-100). The real fight is 100%; this is
  the regression line, not a problem.
- Already implied out at old points and moved further: frog, toad (t1,
  +1), giant scorpion (t3, +1, implied 61% while it fights at 88%),
  basilisk (t4, -1), firefly and porcupine (moved back towards).
- The points-to-win line is loose (a point is worth very different win %
  across body plans), so treat this as a sanity check only.

#### Species points, main (2cbba68) -> now: all 18 that moved

| species | tier | main | now | change | why |
|---|---|---|---|---|---|
| giant spider | 2 | 8.5 | 10.5 | +2.0 | spinnerets 1.5 -> 3.5 |
| giant bolas spider | 2 | 8.5 | 10 | +1.5 | bolas 1.5 -> 3 |
| frog | 1 | 5.5 | 6.5 | +1.0 | sticky tongue 1.5 -> 2.5 |
| toad | 1 | 5 | 6 | +1.0 | parotoid glands 1 -> 2 |
| giant scorpion | 3 | 12.5 | 13.5 | +1.0 | scorpion tail 2.5 -> 3.5 |
| basilisk | 4 | 6 | 5 | -1.0 | petrifying gaze 2 -> 1 |
| giant tarantula | 3 | 8.5 | 9 | +0.5 | urticating hairs 1.5 -> 2 |
| giant bombardier beetle | 2 | 9.5 | 10 | +0.5 | spray gland 1.5 -> 2 |
| giant cicada | 2 | 8 | 8.5 | +0.5 | tymbal 1 -> 1.5 |
| giant mosquito | 2 | 8 | 8.5 | +0.5 | anticoagulant spit 1.5 -> 2 |
| giant fire ant | 2 | 8.5 | 9 | +0.5 | venom stinger 2 -> 2.5 |
| giant wasp | 2 | 8.5 | 9 | +0.5 | venom stinger 2 -> 2.5 |
| giant hornet | 3 | 9 | 9.5 | +0.5 | venom stinger 2 -> 2.5 |
| mandrake | 1 | 4 | 4.5 | +0.5 | root scream 1 -> 1.5 |
| porcupine | 2 | 6 | 5.5 | -0.5 | quills 2 -> 1.5 |
| giant firefly | 1 | 7 | 6.5 | -0.5 | glow lantern 1.5 -> 1 |
| skunk | 2 | 8 | 7.5 | -0.5 | scent gland 1.5 -> 1 |
| harpy | 3 | 10 | 9.5 | -0.5 | shriek 1.5 -> 1 |

What this fit alone changed (branch head b183c49 -> now): giant spider
+1 (spinnerets 2.5 -> 3.5), giant bolas spider +0.5 (bolas 2.5 -> 3),
giant cicada +0.5 (tymbal 1 -> 1.5); giant scorpion -1 (scorpion tail
4.5 -> 3.5), giant mosquito, giant fire ant, giant wasp, giant hornet,
toad and cerberus -0.5 (venom stinger 3 -> 2.5, parotoid glands and
serpent mane 2.5 -> 2). Mutation-only extras that moved: charging tusks
2.5 -> 2, slime glands 1 -> 1.5, dread mask and banshee throat 1.5 -> 1,
nightmare horn 2 -> 1.5.

### How far to trust it

- **Good**: the yardstick. Four creatures from four tiers give logit
  slopes of 0.46-0.65 per plain point with near-straight curves, and
  results reproduce on new seeds to about 0.01 on each adopted rate.
  Poison, slow, distracted and frightened are measured by several extras
  and agree across all four creatures.
- **Fair**: bleed and weakened rest on two extras each, and those two
  disagree with each other; the adopted value is their compromise.
- **Weak**: stun, sleep, blinded, exposed (one or two weak data points);
  burning and ranged damage measure the AI and a game rule, not the
  status.
- **The yardstick itself**: plain 1-point extras range from -0.1 (thick
  ruff) to 1.9 (giant beetle wings) yardstick points; +10 speed or +1
  protection is worth about 4x +1 accuracy or +1 regen. "One point" here
  is the basket average; if the hand prices of plain extras change, the
  scale moves with them.
- **What the setup leaves out**: one fight shape (human with no gear, no
  ranged weapon, plays bump-and-wait); vision, carry and ranged-evasion
  effects are worth nothing here; a player who moves (puts out no
  flames, keeps distance from auras) would value burning, auras and
  frightened differently; real minds (kiting tier 2-3) are excluded.
- **Biggest distortions in the AI and rules**: (1) creatures always
  fire a ready shot, even point-blank, in place of a better bite;
  (2) statuses given during the player's turn tick once immediately;
  (3) attacking in place puts out burning.

### Second run, after the review fixes (adopted)

Two review fixes changed what the sim measures: a status put on during its
owner's own turn now lasts its full turns (OnStruck stuns, OnUse
self-statuses), and attacking in place no longer puts out flames. The fit
was run again and its adopted rates replace the first run's:

| rate | guess | first run | second run (now) |
|---|---|---|---|
| poison | 1 | 0.69 | **0.47** |
| bleed | 1 | 0.8 | **0.66** |
| burning | 1 | kept 1 (fit 0) | **0.31** |
| slow | 0.5 | 0.69 | **0.70** |
| distracted | 0.25 | 0.28 | **0.28** |
| frightened | 0.02 | 0.011 | 0.011 kept (second run unstable, 0.004-0.011) |
| weakened | 0.75 | 0.94 | **0.96** |
| stun, sleep, blinded, exposed, ranged damage | 3, 2, 0.25, 0.75, x1 | kept | kept (barely measured, unstable, or a fit at 0) |

Formula vs sim at the adopted rates (28 of 49 off by more than 0.5; most
are shots that replace a better bite, see "What distorts it"):

| extra | M | formula | sim | diff (sim - formula) | flag |
|---|---|---|---|---|---|
| sticky tongue |  | 2.5 | -3.03 | -5.53 | **>0.5** |
| urticating hairs |  | 2 | 1.87 | -0.13 |  |
| quills |  | 2 | 4.15 | +2.15 | **>0.5** |
| spray gland |  | 2 | 0.93 | -1.07 | **>0.5** |
| tymbal |  | 1.5 | 1.79 | +0.29 |  |
| glow lantern |  | 1 | 1.24 | +0.24 |  |
| dust wings |  | 1.5 | 2.23 | +0.73 | **>0.5** |
| anticoagulant spit |  | 2 | 1.24 | -0.76 | **>0.5** |
| spinnerets |  | 3.5 | 4.15 | +0.65 | **>0.5** |
| mane |  | 1.5 | 1.52 | +0.02 |  |
| parotoid glands |  | 1.5 | 0.86 | -0.64 | **>0.5** |
| scent gland |  | 1 | 1.40 | +0.40 |  |
| fairy dust |  | 1.5 | 1.30 | -0.20 |  |
| lesser gaze |  | 1.5 | -1.28 | -2.78 | **>0.5** |
| shriek |  | 1 | 0.73 | -0.27 |  |
| root scream |  | 1.5 | 1.79 | +0.29 |  |
| fire gland |  | 2 | 0.80 | -1.20 | **>0.5** |
| fox fire |  | 1.5 | 0.11 | -1.39 | **>0.5** |
| spike tail |  | 2 | 2.25 | +0.25 |  |
| frost fur |  | 1.5 | 1.88 | +0.38 |  |
| venom stinger |  | 2 | 2.22 | +0.22 |  |
| scorpion tail |  | 3 | 3.80 | +0.80 | **>0.5** |
| petrifying gaze |  | 1 | 0.08 | -0.92 | **>0.5** |
| cobra hood |  | 1.5 | 1.36 | -0.14 |  |
| serpent mane |  | 1.5 | 0.70 | -0.80 | **>0.5** |
| dragon fire gland |  | 2.5 | 1.92 | -0.58 | **>0.5** |
| water spout |  | 1.5 | -0.22 | -1.72 | **>0.5** |
| spitting fangs |  | 1.5 | 0.82 | -0.68 | **>0.5** |
| bolas |  | 3 | 2.71 | -0.29 |  |
| pistol claw |  | 1.5 | 0.58 | -0.92 | **>0.5** |
| cud pouch |  | 1.5 | 0.30 | -1.20 | **>0.5** |
| storm crest |  | 2 | 1.10 | -0.90 | **>0.5** |
| ink sac | M | 1.5 | 1.02 | -0.48 |  |
| electric organ | M | 1.5 | 2.11 | +0.61 | **>0.5** |
| charging tusks | M | 2.5 | 3.03 | +0.53 | **>0.5** |
| rattle | M | 1.5 | 1.50 | +0.00 |  |
| bombardier gland | M | 1.5 | 1.30 | -0.20 |  |
| slime glands | M | 1.5 | 1.89 | +0.39 |  |
| roaring larynx | M | 1 | 0.19 | -0.81 | **>0.5** |
| blood-squirting eyes | M | 1.5 | 0.02 | -1.48 | **>0.5** |
| phoenix feathers | M | 1.5 | 2.05 | +0.55 | **>0.5** |
| hellhound maw | M | 1.5 | 1.15 | -0.35 |  |
| dread mask | M | 1 | 0.24 | -0.76 | **>0.5** |
| banshee throat | M | 1 | -0.14 | -1.14 | **>0.5** |
| hexing eye | M | 2 | 1.34 | -0.66 | **>0.5** |
| acid drool | M | 2 | 1.63 | -0.37 |  |
| gravecold heart | M | 1.5 | 1.31 | -0.19 |  |
| mirror scales | M | 1.5 | 0.30 | -1.20 | **>0.5** |
| nightmare horn | M | 2 | 1.58 | -0.42 |  |

Species pushed out of their tier target by the new points: mandrake only (tier 1, 4 -> 4.5 points; it still wins 100% of fights, so this is the loose points-to-win line).
