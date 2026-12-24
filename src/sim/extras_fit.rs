//! Extras pass: fitting the status and ranged point formula.
//!
//! Handoff section 1 (Chig 24): measure each status and ranged extra's
//! win-rate shift, turn the shift into points, fit the formula's constants
//! (`creatures::points::StatusRates`) and report every extra where the
//! formula and the sim disagree by more than 0.5 points, then every species
//! the new points push out of its tier target.
//!
//! Method (docs/balance/point-formula.md):
//! - The fight: a basic human (no gear, playing `Careful`) against a test
//!   creature 5 tiles away on an open row, always aggressive, with the
//!   extra grown on its torso. Every variant of a creature uses the same
//!   seeds, so variants share their luck.
//! - Several test creatures (`PT_CREATURES`): animal minds (the smart ones
//!   hold back while a shot recharges), no status or ranged extra of their
//!   own, different tiers and shapes. Each creature gets its own yardstick
//!   and its own sim points; the report uses their mean and shows the
//!   spread.
//! - The yardstick: k random plain 1-point extras from `PT_BASKET` (stats
//!   that count in this fight), k = 0..=`PT_MAX_LEVEL`, picked afresh for
//!   every seed, so one level is "k average plain points" and no single
//!   plain extra's quirks set the scale. Win % is read on the logit scale
//!   and an extra's sim points are the (interpolated) k that gives the same
//!   human win %.
//! - The fit: least squares of the formula's unrounded value against
//!   `sim points - 1 - point_bonus`, with a weak ridge towards Chig's
//!   guesses (`PT_GUESSES`), once per creature (for stability) and once on
//!   the mean. Two stages: status rates from the extras with no shot, then
//!   `ranged_damage` and `sleep` from the shots (`pt_fit2`).
//!
//! Run: `cargo test --release sim_extras_fit -- --ignored --nocapture`
//! (about 4 minutes on 4 cores at the defaults).
//! Knobs (env): SIM_FIT_FIGHTS (fights per variant and creature, default
//! 3000), SIM_FIT_SPECIES_FIGHTS (fights per species, default 1000, 0 skips
//! the species part), SIM_FIT_CREATURES (comma list of species keys,
//! default `PT_CREATURES`; SIM_FIT_CREATURE, one key, still works),
//! SIM_FIT_RIDGE (pull of the fit towards `PT_GUESSES`, default 1.0),
//! SIM_FIT_ONLY (comma list of extra names to measure), SIM_FIT_SEED (first
//! seed, default 0: rerun with another to see the fit's seed noise).

use super::*;
use crate::creatures::mutation_extras::MUTATION_ONLY_EXTRAS;
use crate::creatures::points::{self as pt, StatusRates};

/// Default test creatures: tier 2 wolf (quadruped, size 2), tier 3 mantis
/// (insect, size 3), tier 4 griffin (winged quadruped, size 4), tier 5
/// phoenix (bird, size 3). All animal minds with no formula extra; a basic
/// human wins about 82%, 75%, 70% and 35% against them bare.
const PT_CREATURES: &str = "wolf,mantis,griffin,phoenix";

/// The yardstick basket: plain extras priced at exactly 1 point whose
/// stat matters in a gearless melee fight (evasion, speed, accuracy,
/// regeneration, protection, redirect). Vision, carry, grip, ranged and
/// small evasion extras are left out: they are worth their point in the
/// game but nothing in this fight.
const PT_BASKET: &[&str] = &[
    "cat whiskers",
    "giant beetle wings",
    "rat tail",
    "hound tongue",
    "crab barnacles",
    "compound eyes",
    "gauzy wings",
    "sensory legs",
    "bushy tail",
    "lithe spine",
    "thick ruff",
    "fox tail",
    "tremor snout",
    "heat pits",
];

/// The yardstick goes from 0 to this many plain points.
const PT_MAX_LEVEL: usize = 5;

/// A per-creature rate fit counts as stable when the per-creature fits'
/// standard deviation is at most this fraction of their mean.
const PT_STABLE_CV: f64 = 0.35;

/// A rate counts as measured when the data carry at least this share of
/// its fit (the rest is the ridge's pull towards `PT_GUESSES`). 0.4 lets
/// in slow (0.47) and distracted (0.45), whose fits agree across
/// creatures, seeds and ridge strengths; blinded, stun and sleep (under
/// 0.2) stay out.
const PT_MIN_DATA_SHARE: f64 = 0.4;

/// Chig's starting guesses (handoff section 1) for the fittable rates: the
/// ridge pulls towards these, not towards `StatusRates::DEFAULT`, so the
/// fit does not drift each time DEFAULT takes its result.
const PT_GUESSES: StatusRates = StatusRates {
    poison: 1.0,
    bleed: 1.0,
    burning: 1.0,
    stun: 3.0,
    sleep: 2.0,
    slow: 0.5,
    distracted: 0.25,
    frightened: 0.02,
    blinded: 0.25,
    weakened: 0.75,
    exposed: 0.75,
    ranged_damage: 1.0,
    ..StatusRates::DEFAULT
};

pub(super) fn pt_env<T: std::str::FromStr>(key: &str, default: T) -> T {
    std::env::var(key).ok().and_then(|v| v.parse().ok()).unwrap_or(default)
}

pub(super) fn pt_def(name: &str) -> &'static body::PartDef {
    body::ALL_PARTS.iter().copied().find(|d| d.name == name).unwrap_or_else(|| panic!("no part named {name}"))
}

/// What a fight adds to the test creature.
#[derive(Clone)]
pub(super) enum PtVariant {
    /// These extras.
    Fixed(Vec<&'static body::PartDef>),
    /// `k` plain extras from the basket, picked by the seed.
    Basket(usize),
}

/// The first `k` of a seed's shuffle of the basket (so level k+1 adds one
/// extra to level k's).
pub(super) fn pt_basket_pick(seed: u64, k: usize) -> Vec<&'static body::PartDef> {
    let mut rng = Rng::new(seed.wrapping_mul(0x2545_F491_4F6C_DD1D) ^ 0xBA5E_0FF1);
    let mut names: Vec<&str> = PT_BASKET.to_vec();
    let k = k.min(names.len());
    for i in 0..k {
        let j = rng.range(i as i32, names.len() as i32 - 1) as usize;
        names.swap(i, j);
    }
    names[..k].iter().map(|n| pt_def(n)).collect()
}

/// The fight every extra is measured in: a basic human against the test
/// creature (always aggressive, no gear) 5 tiles away on the open row, the
/// player playing `Careful`, with `extras` grown on the creature's torso.
pub(super) fn pt_fight(seed: u64, species: Species, extras: &[&'static body::PartDef]) -> Outcome {
    let far = Far { start: Start::Tiles(FAR_TILES), real_mind: false, gear: 0, style: Style::Careful };
    let (mut game, enemy) = setup_far(seed, species, far);
    let idx = game.actors.len() - 1;
    for def in extras {
        let id = game.ids().next();
        let b = &game.actors[idx].body;
        let holder = b.parts.iter().find(|p| p.category() == Category::Structural).or(b.parts.first()).map(|p| p.id);
        game.actors[idx].body.add(body::Part::new(id, def, LimbPos::Lower), holder);
    }
    fight(game, enemy, Style::Careful)
}

pub(super) fn pt_tally(species: Species, variant: &PtVariant, fights: u64) -> Tally {
    let first: u64 = pt_env("SIM_FIT_SEED", 0);
    let mut t = Tally::default();
    for seed in first..first + fights {
        let o = match variant {
            PtVariant::Fixed(v) => pt_fight(seed, species, v),
            PtVariant::Basket(k) => pt_fight(seed, species, &pt_basket_pick(seed, *k)),
        };
        t.add(&o);
    }
    t
}

/// Log-odds of a win percentage, clamped away from 0 and 100.
pub(super) fn pt_logit(win: f64) -> f64 {
    let p = (win / 100.0).clamp(0.005, 0.995);
    (p / (1.0 - p)).ln()
}

/// One creature's yardstick: the logit of human win % with 0, 1, 2, ...
/// plain points added. The logit is close to a straight line in plain
/// points (`bend` shows how close).
pub(super) struct PtYardstick {
    pub(super) logits: Vec<f64>,
}

impl PtYardstick {
    pub(super) fn new(wins: &[f64]) -> PtYardstick {
        PtYardstick { logits: wins.iter().map(|w| pt_logit(*w)).collect() }
    }

    /// Plain points that give the same human win %: the logit drop from
    /// the bare creature (same seeds), over the logit drop per plain point.
    pub(super) fn points(&self, win: f64) -> f64 {
        (self.logits[0] - pt_logit(win)) / self.slope().max(1e-3)
    }

    /// Logit drop per plain point: least-squares slope over the levels.
    pub(super) fn slope(&self) -> f64 {
        let n = self.logits.len() as f64;
        let mx = (n - 1.0) / 2.0;
        let my = self.logits.iter().sum::<f64>() / n;
        let sxy: f64 = self.logits.iter().enumerate().map(|(k, y)| (k as f64 - mx) * (y - my)).sum();
        let sxx: f64 = (0..self.logits.len()).map(|k| (k as f64 - mx).powi(2)).sum();
        -sxy / sxx
    }

    /// Largest gap between the curve and its straight line, in points.
    pub(super) fn bend(&self) -> f64 {
        let n = self.logits.len() as f64;
        let my = self.logits.iter().sum::<f64>() / n;
        let b = self.slope();
        self.logits
            .iter()
            .enumerate()
            .map(|(k, y)| ((y - (my - b * (k as f64 - (n - 1.0) / 2.0))) / b).abs())
            .fold(0.0, f64::max)
    }
}

/// Least squares for the free fittable rates: value_j = c_j + sum_k
/// F_jk r_k should match `target_j`, with a ridge pulling each free rate
/// towards its value in `base` (relative to the value's size). Rates that
/// are not free, or that no extra uses, keep their `base` value.
pub(super) fn pt_fit(
    defs: &[&'static body::PartDef],
    targets: &[f64],
    ridge: f64,
    base: StatusRates,
    free: &[bool],
) -> StatusRates {
    let n = StatusRates::FIT_NAMES.len();
    let mut zero = base;
    for k in (0..n).filter(|k| free[*k]) {
        *zero.fit_slot(k) = 0.0;
    }
    let r0: Vec<f64> = (0..n).map(|k| pt_rate(&PT_GUESSES, k)).collect();
    let mut a = vec![vec![0.0f64; n]; n];
    let mut b = vec![0.0f64; n];
    for (def, y) in defs.iter().zip(targets) {
        let (c, f) = pt_linear(def, &zero, free);
        for i in 0..n {
            b[i] += f[i] * (y - c);
            for j in 0..n {
                a[i][j] += f[i] * f[j];
            }
        }
    }
    for k in 0..n {
        if free[k] {
            let w = ridge / r0[k].abs().max(1e-3).powi(2);
            a[k][k] += w;
            b[k] += w * r0[k];
        } else {
            // Fixed: r_k = base_k (no data reach it, F_jk = 0).
            a[k][k] = 1.0;
            b[k] = pt_rate(&base, k);
        }
    }
    // Gaussian elimination with partial pivoting.
    for col in 0..n {
        let piv = (col..n).max_by(|x, y| a[*x][col].abs().total_cmp(&a[*y][col].abs())).unwrap();
        a.swap(col, piv);
        b.swap(col, piv);
        let (top, below) = a.split_at_mut(col + 1);
        let pivot = &top[col];
        for (i, row) in below.iter_mut().enumerate() {
            let m = row[col] / pivot[col];
            for (x, p) in row[col..].iter_mut().zip(&pivot[col..]) {
                *x -= m * p;
            }
            b[col + 1 + i] -= m * b[col];
        }
    }
    let mut x = vec![0.0f64; n];
    for row in (0..n).rev() {
        let s: f64 = (row + 1..n).map(|j| a[row][j] * x[j]).sum();
        x[row] = (b[row] - s) / a[row][row];
    }
    let mut out = base;
    for (k, x) in x.iter().enumerate() {
        *out.fit_slot(k) = x.max(0.0) as f32;
    }
    out
}

/// The two-stage fit. Stage 1: every status rate from the extras with no
/// shot (auras, bursts, on-hit, when struck), whose use costs the
/// creature no turn. Stage 2: with those fixed, `ranged_damage` and
/// `sleep` (only fairy dust's shot carries sleep) from the extras with a
/// shot, whose value includes the melee turn the shot replaces.
pub(super) fn pt_fit2(defs: &[&'static body::PartDef], targets: &[f64], ridge: f64) -> StatusRates {
    let n = StatusRates::FIT_NAMES.len();
    let split = |shot: bool| -> (Vec<&'static body::PartDef>, Vec<f64>) {
        defs.iter().zip(targets).filter(|(d, _)| d.ranged.is_some() == shot).map(|(d, t)| (*d, *t)).unzip()
    };
    let (d1, t1) = split(false);
    let stage1 = pt_fit(&d1, &t1, ridge, PT_GUESSES, &vec![true; n]);
    let free2: Vec<bool> = StatusRates::FIT_NAMES.iter().map(|k| *k == "ranged_damage" || *k == "sleep").collect();
    let (d2, t2) = split(true);
    pt_fit(&d2, &t2, ridge, stage1, &free2)
}

/// The `k`th fittable rate.
pub(super) fn pt_rate(rates: &StatusRates, k: usize) -> f64 {
    let mut r = *rates;
    *r.fit_slot(k) as f64
}

/// An extra's formula value as a line in the free rates: its value at
/// `zero`, and how much it grows per unit of each free rate (0 for the
/// others).
pub(super) fn pt_linear(def: &body::PartDef, zero: &StatusRates, free: &[bool]) -> (f64, Vec<f64>) {
    let c = pt::formula_value_with(def, zero).unwrap_or(0.0) as f64;
    let slopes = (0..StatusRates::FIT_NAMES.len())
        .map(|k| {
            if !free[k] {
                return 0.0;
            }
            let mut one = *zero;
            *one.fit_slot(k) = 1.0;
            pt::formula_value_with(def, &one).unwrap_or(0.0) as f64 - c
        })
        .collect();
    (c, slopes)
}

/// How much the extra's value grows per unit of each fittable rate.
pub(super) fn pt_slopes(def: &body::PartDef) -> Vec<f64> {
    let n = StatusRates::FIT_NAMES.len();
    let mut zero = StatusRates::DEFAULT;
    for k in 0..n {
        *zero.fit_slot(k) = 0.0;
    }
    pt_linear(def, &zero, &vec![true; n]).1
}

/// A rate as text, without f32 noise (0.02, not 0.0199999).
pub(super) fn pt_num(x: f64) -> String {
    format!("{}", (x * 10000.0).round() / 10000.0)
}

/// `x` rounded to 2 significant digits, as text.
pub(super) fn pt_sig2(x: f64) -> String {
    if x <= 0.0 {
        return "0".to_string();
    }
    let decimals = (1 - x.log10().floor() as i32).max(0) as usize;
    format!("{x:.decimals$}")
}

/// The status kinds an extra inflicts (and "shot" for a ranged attack).
pub(super) fn pt_kinds(def: &body::PartDef) -> String {
    use body::ExtraEffect as E;
    fn walk(e: &E, out: &mut Vec<String>) {
        match e {
            E::Aura(_, i) => out.push(format!("{:?} aura", i.kind)),
            E::Burst(_, _, i) => out.push(format!("{:?} burst", i.kind)),
            E::OnStruck(i) | E::OnBitten(i) => out.push(format!("{:?} struck", i.kind)),
            E::BiteInflict(i) | E::StrikeInflict(i) | E::ChargeInflict(i) => out.push(format!("{:?} on hit", i.kind)),
            E::ScreamWhenHit(i) => out.push(format!("{:?} scream", i.kind)),
            E::WhenHurt(_, inner) | E::WhenStill(inner) => walk(inner, out),
            _ => {}
        }
    }
    let mut out = Vec::new();
    if let Some(r) = &def.ranged {
        out.push(match r.inflict {
            Some(i) => format!("shot+{:?}", i.kind),
            None => "shot".to_string(),
        });
    }
    for e in def.extra {
        walk(e, &mut out);
    }
    out.join(", ")
}

pub(super) fn pt_mean_sd(v: &[f64]) -> (f64, f64) {
    let n = v.len().max(1) as f64;
    let m = v.iter().sum::<f64>() / n;
    let var = v.iter().map(|x| (x - m).powi(2)).sum::<f64>() / (n - 1.0).max(1.0);
    (m, var.sqrt())
}

pub(super) fn pt_species_points(s: Species) -> f32 {
    plain_body(s).total_points()
}

/// The hand `point_bonus` of every formula extra before the extras pass
/// (main 2cbba68), where the pass changed it. The rest kept theirs.
pub(super) const PT_OLD_BONUS: &[(&str, f32)] = &[
    ("sticky tongue", 0.5),
    ("quills", 1.0),
    ("bombardier gland", 0.5),
    ("glow lantern", 0.5),
    ("anticoagulant spit", 0.5),
    ("spinnerets", 0.5),
    ("mane", 0.5),
    ("scent gland", 0.5),
    ("fairy dust", 0.5),
    ("lesser gaze", 0.5),
    ("shriek", 0.5),
    ("fire gland", 1.0),
    ("fox fire", 0.5),
    ("spike tail", 1.0),
    ("frost fur", 0.5),
    ("venom stinger", 1.0),
    ("scorpion tail", 1.5),
    ("petrifying gaze", 1.0),
    ("cobra hood", 0.5),
    ("serpent mane", 1.0),
    ("dragon fire gland", 1.5),
    ("water spout", 0.5),
    ("spitting fangs", 0.5),
    ("bolas", 0.5),
    ("pistol claw", 0.5),
    ("cud pouch", 0.5),
    ("storm crest", 1.0),
    // Creature batch 2 and tier 3 (PR 21), hand bonuses before the reset
    // to "the rest only".
    ("sticky forelegs", 0.5),
    ("agony sting", 1.0),
    ("vinegar spray whip tail", 0.5),
    ("ambush fangs", 0.5),
    ("digestive saliva", 0.5),
    ("shredding jaws", 0.5),
    ("ink sac", 0.5),
    ("septic saliva", 0.5),
    ("wisp fire", 0.5),
    ("spore cap", 0.5),
    ("mimic sticky tongue", 0.5),
    ("grave howl", 1.0),
    ("carbuncle eye", 0.5),
    ("coil tail", 1.0),
    ("rot breath", 1.0),
    ("wyvern venom tail", 1.5),
    ("boulder hurl", 1.0),
    ("blight breath", 1.0),
    ("tube crest", 1.0),
    ("euoplocephalus club tail", 1.5),
    ("tyrannosaurus roar", 0.5),
    ("diplodocus whip tail", 1.5),
    ("earthshake steps", 1.0),
];

/// A part's points under the old rule: formula extras were
/// `EXTRA_POINT_VALUE` + their old hand bonus.
pub(super) fn pt_old_points(def: &body::PartDef) -> f32 {
    if pt::formula_points(def).is_none() {
        return def.point_value();
    }
    let bonus = PT_OLD_BONUS.iter().find(|(n, _)| *n == def.name).map_or(def.point_bonus, |(_, b)| *b);
    body::EXTRA_POINT_VALUE + bonus
}

/// A species' points before the extras pass formula.
pub(super) fn pt_species_points_old_rule(s: Species) -> f32 {
    plain_body(s).parts.iter().map(|p| pt_old_points(p.def)).sum()
}

#[test]
#[ignore]
pub(super) fn sim_extras_fit() {
    let fights: u64 = pt_env("SIM_FIT_FIGHTS", 3000);
    let species_fights: u64 = pt_env("SIM_FIT_SPECIES_FIGHTS", 1000);
    let ridge: f64 = pt_env("SIM_FIT_RIDGE", 1.0);
    let keys: String = std::env::var("SIM_FIT_CREATURES")
        .or_else(|_| std::env::var("SIM_FIT_CREATURE"))
        .unwrap_or_else(|_| PT_CREATURES.to_string());
    let creatures: Vec<Species> = keys.split(',').filter(|k| !k.is_empty()).map(species_by_key).collect();
    let only = env_list("SIM_FIT_ONLY");
    let start = std::time::Instant::now();
    let nc = creatures.len();

    // Variants: the yardstick levels 0..=MAX, the basket extras one by
    // one (to show how far apart the 1-point plain extras are), the
    // formula extras.
    let formula: Vec<&'static body::PartDef> = body::ALL_PARTS
        .iter()
        .copied()
        .filter(|d| pt::pt_is_formula_extra(d) && (only.is_empty() || only.iter().any(|o| o == d.name)))
        .collect();
    let mut variants: Vec<PtVariant> = (0..=PT_MAX_LEVEL).map(PtVariant::Basket).collect();
    let basket_off = variants.len();
    variants.extend(PT_BASKET.iter().map(|n| PtVariant::Fixed(vec![pt_def(n)])));
    let formula_off = variants.len();
    variants.extend(formula.iter().map(|d| PtVariant::Fixed(vec![*d])));
    let jobs: Vec<(Species, usize)> =
        creatures.iter().flat_map(|c| (0..variants.len()).map(move |v| (*c, v))).collect();
    let tallies = par_map(&jobs, |_, (c, v)| pt_tally(*c, &variants[*v], fights));
    let nv = variants.len();
    let win = |c: usize, v: usize| judged(&tallies[c * nv + v]);
    let yard: Vec<PtYardstick> =
        (0..nc).map(|c| PtYardstick::new(&(0..=PT_MAX_LEVEL).map(|k| win(c, k)).collect::<Vec<_>>())).collect();
    // sim[c][j]: sim points of variant j on creature c.
    let sim = |c: usize, v: usize| yard[c].points(win(c, v));
    let names: Vec<&str> = creatures.iter().map(|c| c.key()).collect();

    println!("\n## Extras fit: basic human vs test creature + extra, {fights} fights per variant and creature, 5 tiles, aggressive, no gear\n");
    println!("### Yardstick: human win % with k random plain 1-point extras added\n");
    println!(
        "| creature | tier | {} | logit drop per point | bend (points) |",
        (0..=PT_MAX_LEVEL).map(|k| format!("k={k}")).collect::<Vec<_>>().join(" | ")
    );
    println!("|---|---|{}---|---|", "---|".repeat(PT_MAX_LEVEL + 1));
    for (c, s) in creatures.iter().enumerate() {
        let cells: Vec<String> = (0..=PT_MAX_LEVEL).map(|k| format!("{:.1}", win(c, k))).collect();
        println!(
            "| {} | {} | {} | {:.2} | {:.2} |",
            s.key(),
            s.tier(),
            cells.join(" | "),
            yard[c].slope(),
            yard[c].bend()
        );
    }

    println!("\n### The yardstick's plain extras one by one, in yardstick points (all priced 1)\n");
    println!("| extra | {} | mean |", names.join(" | "));
    println!("|---|{}---|", "---|".repeat(nc));
    for (i, n) in PT_BASKET.iter().enumerate() {
        let v: Vec<f64> = (0..nc).map(|c| sim(c, basket_off + i)).collect();
        let cells: Vec<String> = v.iter().map(|x| format!("{x:.2}")).collect();
        println!("| {n} | {} | {:.2} |", cells.join(" | "), pt_mean_sd(&v).0);
    }

    // Sim points per formula extra and creature, and their mean.
    let per: Vec<Vec<f64>> = (0..nc).map(|c| (0..formula.len()).map(|j| sim(c, formula_off + j)).collect()).collect();
    let (mean_pts, sd_pts): (Vec<f64>, Vec<f64>) =
        (0..formula.len()).map(|j| pt_mean_sd(&per.iter().map(|p| p[j]).collect::<Vec<_>>())).unzip();
    // The formula prices value = points - 1 - point_bonus.
    let targets_of =
        |pts: &[f64]| -> Vec<f64> { formula.iter().zip(pts).map(|(d, s)| s - 1.0 - d.point_bonus as f64).collect() };
    let fitted = pt_fit2(&formula, &targets_of(&mean_pts), ridge);
    // The same fit with a tenth of the ridge: what the data say alone.
    let fitted_lo = pt_fit2(&formula, &targets_of(&mean_pts), ridge / 10.0);
    let per_fit: Vec<StatusRates> = per.iter().map(|p| pt_fit2(&formula, &targets_of(p), ridge)).collect();

    println!("\n### Rates\n");
    println!("Fit: least squares on the mean sim points (ridge {ridge} towards Chig's guesses); each creature fitted alone for stability. Stage 1 fits every status rate on the extras with no shot; stage 2 fits ranged_damage and sleep on the extras with a shot, the status rates fixed. `extras` = how many extras of its stage the rate prices; data share = how much of the fit comes from them rather than the ridge. Adopt when data share >= {PT_MIN_DATA_SHARE}, no per-creature fit is at 0, and the per-creature cv <= {PT_STABLE_CV}.\n");
    println!(
        "| rate | guess | current | fitted (mean) | 2 sig. | ridge/10 | {} | cv | extras | data share | verdict |",
        names.join(" | ")
    );
    println!("|---|---|---|---|---|---|{}---|---|---|---|", "---|".repeat(nc));
    let slopes: Vec<Vec<f64>> = formula.iter().map(|d| pt_slopes(d)).collect();
    for (k, name) in StatusRates::FIT_NAMES.iter().enumerate() {
        let cur = pt_rate(&StatusRates::DEFAULT, k);
        let f = pt_rate(&fitted, k);
        let lo = pt_rate(&fitted_lo, k);
        let pc: Vec<f64> = per_fit.iter().map(|r| pt_rate(r, k)).collect();
        let (m, sd) = pt_mean_sd(&pc);
        let cv = sd / m.abs().max(1e-9);
        let stage2 = *name == "ranged_damage" || *name == "sleep";
        let mine: Vec<f64> = formula
            .iter()
            .zip(&slopes)
            .filter(|(d, s)| s[k].abs() > 1e-9 && d.ranged.is_some() == stage2)
            .map(|(_, s)| s[k])
            .collect();
        let data: f64 = mine.iter().map(|x| x * x).sum();
        let guess = pt_rate(&PT_GUESSES, k);
        let share = data / (data + ridge / guess.abs().max(1e-3).powi(2));
        let clamped = pc.iter().any(|x| *x <= 1e-6);
        let verdict = if mine.is_empty() || share < PT_MIN_DATA_SHARE {
            "keep: barely measured"
        } else if clamped {
            "keep: a fit hits 0"
        } else if cv > PT_STABLE_CV {
            "keep: unstable"
        } else {
            "adopt"
        };
        let cells: Vec<String> = pc.iter().map(|x| format!("{x:.3}")).collect();
        println!(
            "| {name} | {} | {} | {f:.3} | {} | {lo:.3} | {} | {cv:.2} | {} | {share:.2} | {verdict} |",
            pt_num(guess),
            pt_num(cur),
            pt_sig2(f),
            cells.join(" | "),
            mine.len()
        );
    }

    println!("\n### Status and ranged extras: formula vs sim\n");
    println!("formula = points at the current `StatusRates::DEFAULT`; fitted = at the fitted rates; sim = mean over the test creatures of the plain points that give the same human win %; sd = spread across creatures; M = mutation-only.\n");
    println!(
        "| extra | what | M | bonus | formula | fitted | sim | sd | {} | diff (sim - formula) | flag |",
        names.join(" | ")
    );
    println!("|---|---|---|---|---|---|---|---|{}---|---|", "---|".repeat(nc));
    let mut flagged = Vec::new();
    for (j, d) in formula.iter().enumerate() {
        let f = d.point_value();
        let ff = pt::formula_points_with(d, &fitted).unwrap_or(f);
        let diff = mean_pts[j] - f as f64;
        let flag = if diff.abs() > 0.5 { "**>0.5**" } else { "" };
        if diff.abs() > 0.5 {
            flagged.push(format!("{} ({diff:+.1})", d.name));
        }
        let m = if MUTATION_ONLY_EXTRAS.iter().any(|x| std::ptr::eq(*x, *d)) { "M" } else { "" };
        let cells: Vec<String> = (0..nc).map(|c| format!("{:.2}", per[c][j])).collect();
        println!(
            "| {} | {} | {m} | {} | {f} | {ff} | {:.2} | {:.2} | {} | {diff:+.2} | {flag} |",
            d.name,
            pt_kinds(d),
            d.point_bonus,
            mean_pts[j],
            sd_pts[j],
            cells.join(" | ")
        );
    }
    println!(
        "\nformula and sim disagree by more than 0.5 points: {} of {}: {}",
        flagged.len(),
        formula.len(),
        flagged.join(", ")
    );

    if species_fights > 0 {
        // Species: a basic human against each species in the same setup.
        // Points do not change a fight, so the check is: across the
        // species the human does not always beat, fit human win % (logit)
        // against total points; a species whose new points imply a win %
        // outside its tier's target, where its old points did not, is
        // pushed out.
        let all: Vec<Species> = Species::ALL.to_vec();
        let wins = par_map(&all, |_, s| judged(&pt_tally(*s, &PtVariant::Fixed(vec![]), species_fights)));
        let pts: Vec<f64> = all.iter().map(|s| pt_species_points(*s) as f64).collect();
        let fit_set: Vec<usize> = (0..all.len()).filter(|i| wins[*i] < 99.0).collect();
        let n = fit_set.len() as f64;
        let mx = fit_set.iter().map(|i| pts[*i]).sum::<f64>() / n;
        let my = fit_set.iter().map(|i| pt_logit(wins[*i])).sum::<f64>() / n;
        let sxy: f64 = fit_set.iter().map(|i| (pts[*i] - mx) * (pt_logit(wins[*i]) - my)).sum();
        let sxx: f64 = fit_set.iter().map(|i| (pts[*i] - mx).powi(2)).sum();
        let b = sxy / sxx.max(1e-9);
        let a = my - b * mx;
        let implied = |p: f64| 100.0 / (1.0 + (-(a + b * p)).exp());
        println!(
            "\n## Species ({species_fights} fights each): logit(human win) = {a:.2} {b:+.3} x points (least squares over the {} species the human wins under 99% against)\n",
            fit_set.len()
        );
        println!(
            "| species | tier | target | old pts | new pts | human win % | implied at old | implied at new | status |"
        );
        println!("|---|---|---|---|---|---|---|---|---|");
        let mut pushed = Vec::new();
        for (i, s) in all.iter().enumerate() {
            let old = pt_species_points_old_rule(*s) as f64;
            let new = pts[i];
            let (lo, hi) = target(s.tier());
            let inside = |w: f64| in_band(w, (lo, hi));
            let measured_out = !inside(wins[i]);
            if old == new && !measured_out {
                continue;
            }
            let status = if old != new && inside(implied(old)) && !inside(implied(new)) {
                pushed.push(s.key());
                "pushed out by points"
            } else if old != new && !inside(implied(new)) {
                "points out (already)"
            } else if measured_out {
                "fight out of target"
            } else {
                "ok"
            };
            println!(
                "| {} | {} | {lo:.0}-{hi:.0} | {old} | {new} | {:.1} | {:.1} | {:.1} | {status} |",
                s.name(),
                s.tier(),
                wins[i],
                implied(old),
                implied(new)
            );
        }
        println!(
            "\nspecies pushed out of their tier target by the new points: {} ({})",
            pushed.len(),
            pushed.join(",")
        );
    }
    println!("\n(ran in {:.0} s)", start.elapsed().as_secs_f64());
}
