//! Guard rails for new parts (docs/part-rules.md).
//!
//! Every part in `ALL_PARTS` must sit inside the stat bands the catalogue
//! already uses for its category and tier, and must stay out of the
//! danger zones the part-effectiveness evaluation (2026-12-19) found
//! under-priced or farmable. The bands are the current catalogue's
//! 5th-95th percentiles per category and tier (10th-90th, then +-0.5,
//! for points, re-derived after the 2026-12-20 re-price), widened a
//! little; see the doc for how they were made.
//!
//! Existing parts outside a band are listed in `ALLOWED` with the rule
//! they break, so this passes today and only NEW outliers fail. An entry
//! that no longer breaks its rule fails too (`allow_list_is_not_stale`),
//! so the list only shrinks. Add to it only with a written reason.
//!
//! A part's tier is the lowest tier of any species built with it. Parts
//! no species carries (human parts, mutation-only extras) are checked
//! against the widest band over all tiers.

use crate::body::{self, Category, ExtraEffect, IdGen, LimbPos, PartDef};
use crate::game::Species;

/// Part groups: categories, with limbs and appendages split by their
/// natural slot.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum G {
    Head,
    Torso,
    Arm,
    Leg,
    Hand,
    Foot,
    Extra,
}

fn group(d: &PartDef) -> G {
    match (d.category, d.natural) {
        (Category::Head, _) => G::Head,
        (Category::Structural, _) => G::Torso,
        (Category::Limb, LimbPos::Upper) => G::Arm,
        (Category::Limb, LimbPos::Lower) => G::Leg,
        (Category::Appendage, LimbPos::Upper) => G::Hand,
        (Category::Appendage, LimbPos::Lower) => G::Foot,
        (Category::Extra, _) => G::Extra,
    }
}

/// The checked stats, by the `PartDef` field they read.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum S {
    /// `point_value()`.
    Points,
    /// `max_hp`.
    Hp,
    /// `size`.
    Size,
    /// `accuracy` (heads).
    Accuracy,
    /// Average damage of `attack` (0 with none).
    Bite,
    /// `redirect` (torsos).
    Redirect,
    /// `slots.len()` (torsos).
    Slots,
    /// `upper_accuracy` (arms).
    UpperAccuracy,
    /// `lower_speed` (legs).
    Speed,
    /// `lower_evasion` (legs).
    Evasion,
    /// `upper_eff` (hands).
    UpperEff,
    /// `lower_eff` (feet).
    LowerEff,
}

fn stat(d: &PartDef, s: S) -> f32 {
    match s {
        S::Points => d.point_value(),
        S::Hp => d.max_hp as f32,
        S::Size => d.size as f32,
        S::Accuracy => d.accuracy,
        S::Bite => d.attack.as_ref().map_or(0.0, |a| (a.damage.0 + a.damage.1) as f32 / 2.0),
        S::Redirect => d.redirect as f32,
        S::Slots => d.slots.len() as f32,
        S::UpperAccuracy => d.upper_accuracy,
        S::Speed => d.lower_speed,
        S::Evasion => d.lower_evasion,
        S::UpperEff => d.upper_eff,
        S::LowerEff => d.lower_eff,
    }
}

/// One (low, high) band per tier, 1 to 5.
type Tiers = [(f32, f32); 5];

/// Hard bands (low, high), inclusive, for tiers 1 to 5. Same numbers as
/// the tables in docs/part-rules.md; change both together.
#[rustfmt::skip]
const BANDS: &[(G, S, Tiers)] = &[
    (G::Head, S::Points, [(0.25, 1.5), (0.5, 7.5), (0.25, 8.0), (0.5, 7.5), (0.5, 12.5)]),
    (G::Head, S::Hp, [(1.0, 5.0), (4.0, 15.0), (4.0, 18.0), (6.0, 28.0), (6.0, 52.0)]),
    (G::Head, S::Accuracy, [(3.0, 5.0), (4.0, 6.0), (4.0, 6.0), (4.0, 6.0), (3.0, 6.0)]),
    (G::Head, S::Bite, [(0.0, 2.5), (0.0, 6.0), (0.0, 6.0), (0.0, 5.5), (0.0, 7.5)]),
    (G::Head, S::Size, [(1.0, 1.0), (1.0, 2.0), (1.0, 2.0), (1.0, 2.0), (2.0, 3.0)]),
    (G::Torso, S::Points, [(0.25, 4.0), (1.0, 6.5), (1.0, 6.0), (0.5, 7.5), (1.0, 10.0)]),
    (G::Torso, S::Hp, [(2.0, 11.0), (8.0, 36.0), (8.0, 35.0), (13.0, 74.0), (16.0, 103.0)]),
    (G::Torso, S::Size, [(1.0, 2.0), (2.0, 3.0), (2.0, 4.0), (2.0, 4.0), (3.0, 5.0)]),
    (G::Torso, S::Redirect, [(10.0, 30.0), (15.0, 40.0), (15.0, 40.0), (15.0, 35.0), (20.0, 35.0)]),
    (G::Torso, S::Slots, [(4.0, 13.0), (4.0, 11.0), (2.0, 12.0), (1.0, 12.0), (1.0, 9.0)]),
    (G::Arm, S::Points, [(0.5, 2.0), (0.5, 2.5), (0.5, 2.0), (0.5, 2.5), (0.5, 2.5)]),
    (G::Arm, S::Hp, [(1.0, 4.0), (1.0, 10.0), (2.0, 8.0), (3.0, 12.0), (2.0, 17.0)]),
    (G::Arm, S::UpperAccuracy, [(0.5, 1.5), (0.5, 2.5), (0.5, 2.0), (0.5, 2.0), (0.0, 2.0)]),
    (G::Leg, S::Points, [(0.25, 1.0), (0.25, 1.5), (0.25, 1.0), (0.25, 2.0), (0.25, 1.5)]),
    (G::Leg, S::Hp, [(1.0, 3.0), (1.0, 7.0), (1.0, 10.0), (3.0, 13.0), (4.0, 19.0)]),
    (G::Leg, S::Speed, [(8.0, 22.0), (8.0, 29.0), (8.0, 26.0), (9.0, 34.0), (11.0, 30.0)]),
    (G::Leg, S::Evasion, [(0.1, 1.0), (0.1, 1.8), (0.2, 1.2), (0.2, 1.5), (0.0, 1.0)]),
    (G::Hand, S::Points, [(0.25, 1.0), (0.25, 2.5), (0.25, 4.5), (0.25, 5.0), (0.5, 4.0)]),
    (G::Hand, S::Hp, [(1.0, 6.0), (1.0, 6.0), (1.0, 8.0), (2.0, 12.0), (2.0, 13.0)]),
    (G::Hand, S::Bite, [(0.0, 4.0), (1.0, 4.0), (1.0, 5.0), (1.0, 7.5), (1.0, 7.5)]),
    (G::Hand, S::UpperEff, [(0.05, 0.15), (0.05, 0.15), (0.05, 0.1), (0.1, 0.15), (0.1, 0.15)]),
    (G::Foot, S::Points, [(0.25, 1.0), (0.25, 1.5), (0.25, 1.5), (0.25, 1.0), (0.25, 1.5)]),
    (G::Foot, S::Hp, [(1.0, 3.0), (1.0, 5.0), (1.0, 7.0), (2.0, 7.0), (3.0, 9.0)]),
    (G::Foot, S::Bite, [(0.0, 2.0), (0.0, 2.5), (0.0, 4.0), (0.0, 2.5), (0.0, 3.5)]),
    (G::Foot, S::LowerEff, [(0.05, 0.15), (0.05, 0.15), (0.1, 0.2), (0.1, 0.2), (0.1, 0.2)]),
    (G::Extra, S::Points, [(0.5, 2.5), (0.5, 3.0), (0.5, 3.0), (0.5, 3.5), (0.5, 3.5)]),
    (G::Extra, S::Hp, [(1.0, 3.0), (1.0, 5.0), (1.0, 8.0), (1.0, 10.0), (2.0, 13.0)]),
    (G::Extra, S::Size, [(1.0, 2.0), (1.0, 2.0), (1.0, 2.0), (1.0, 2.0), (1.0, 3.0)]),
];

/// Head accuracy above this is under-priced (worth about 0.8 points per
/// point, priced about 0.05).
const HEAD_ACCURACY_CAP: f32 = 6.0;
/// A biteless head prices accuracy at nothing: keep it at the human's.
const BITELESS_HEAD_ACCURACY_CAP: f32 = 5.0;
/// Most limb slots a torso may have (more legs = mulch farm at the
/// points floor), and the tighter cap for tier 1 torsos.
const TORSO_LIMB_SLOT_CAP: usize = 8;
const TIER1_TORSO_LIMB_SLOT_CAP: usize = 6;
/// Most armour a `WhenStill` effect may give.
const WHEN_STILL_ARMOUR_CAP: i32 = 1;

/// Existing parts allowed to break a rule, as (rule, part names). A
/// rule is a stat name (`Hp`, `Points`, ...) for a band, or one of the
/// danger rules: `slither`, `biteless-accuracy`, `many-legs`,
/// `still-armour`.
#[rustfmt::skip]
const ALLOWED: &[(&str, &[&str])] = &[
    ("Points", &[
        "spinnerets", "basilisk head", "giant horseshoe crab domed shell", "giant isopod plated torso",
        "cassowary dagger claw", "walrus blubber torso", "mimic lid", "coil tail", "sandworm maw",
    ]),
    // Reason: re-price 2026-12-20. Creature-side prices (fitted weights,
    // 0.25 floor) put these outside the bands re-derived from the new
    // catalogue: biteless heads at the floor, big shells and fast legs
    // above the top.
    ("Points", &[
        "giant stag beetle head", "hippogriff torso", "deer head", "elephant head", "giant woodlouse shell",
        "tortoise shell", "ooze nucleus", "ooze jelly body", "giant antlion sickle-jawed head",
        "giant trapdoor spider head", "ostrich head", "ostrich long leg", "snapping turtle shell",
        "rhinoceros head", "moose head", "bison huge shaggy head", "peryton torso", "hypsilophodon runner leg",
        "minmi low head", "gallimimus ostrich leg", "nothosaurus webbed paddle leg",
        "carnotaurus long-thighed leg", "stegosaurus tiny head", "quetzalcoatlus stork-beak head",
        "elasmosaurus small toothy head", "elasmosaurus barrel torso", "maiasaura torso",
        "ceratosaurus nose-horned head", "argentinosaurus torso", "mosasaurus huge double-toothed head",
        "lich withering hand", "dullahan fist",
    ]),
    ("Hp", &[
        "ooze jelly body", "llama torso", "python coiled body", "myconid cap head", "nothosaurus long neck",
        "argentinosaurus torso",
    ]),
    ("Size", &[
        "great feathered wings", "elephant head", "elephant torso", "salamander torso", "giant mosquito thorax",
        "skunk torso", "giant fire ant thorax", "giant wasp thorax", "chimera snake head", "llama head",
        "llama torso", "rotting zombie head", "catoblepas drooping head", "stegosaurus back plates",
    ]),
    ("Accuracy", &[
        "crab head", "eagle head", "weasel head", "giant tarantula head", "ooze nucleus",
        "giant mosquito proboscis head", "skunk head", "pixie head", "cockatrice head", "harpy head",
        "giant fire ant head", "giant wasp head", "basilisk head", "phoenix head", "thunderbird head",
        "giant antlion sickle-jawed head", "giant wolf spider head", "giant tiger beetle head",
        "giant trapdoor spider head", "giant camel spider head", "myconid cap head",
        "cyclops one-eyed head", "sandworm maw", "lich skull",
    ]),
    ("Bite", &[
        "crab claw", "giant beetle head", "giant stag beetle head", "owl talon", "harpy talon", "phoenix talon",
        "thunderbird talon", "giant antlion sickle-jawed head", "snapping turtle hooked-beak head",
        "sandworm maw", "elasmosaurus small toothy head", "lich withering hand", "dullahan head-holding hand",
    ]),
    ("Redirect", &[
        "giant termite thorax", "giant tick body", "tortoise shell", "ooze jelly body", "giant isopod plated torso",
        "giant hercules beetle shell", "snapping turtle shell", "sandworm tail segment", "sauropelta neck",
        "argentinosaurus torso",
    ]),
    ("Slots", &[
        "giant centipede trunk", "giant caterpillar body", "giant millipede trunk", "giant woodlouse shell",
        "snake body", "naga serpent tail", "spitting cobra body", "giant horseshoe crab domed shell",
        "giant vinegaroon torso", "giant isopod plated torso", "giant lobster torso", "giant eurypterid torso",
        "bog leech body", "amphisbaena body", "sandworm tail segment", "nothosaurus long neck", "hatchling body",
    ]),
    ("UpperAccuracy", &[
        "carnotaurus stub arm", "lich bony arm",
    ]),
    ("Speed", &[
        "giant dung beetle leg", "giant cricket leg", "giant bee leg", "giant grasshopper leg",
        "giant caterpillar leg", "giant caterpillar proleg", "giant millipede leg", "giant tick leg",
        "giant woodlouse leg", "tortoise stumpy leg", "giant butterfly leg", "giant moth leg", "mole leg",
        "giant stick insect leg", "giant horseshoe crab leg", "giant antlion stubby leg",
        "giant vinegaroon feeler leg", "giant isopod short leg", "ostrich long leg", "snapping turtle stubby leg",
        "cassowary leg", "walrus hind-flipper", "rotting zombie leg", "wendigo leg", "treant root leg",
        "compsognathus darting leg", "hypsilophodon runner leg", "leaellynasaura runner leg", "coelophysis leg",
        "gallimimus ostrich leg", "carnotaurus long-thighed leg",
    ]),
    ("Evasion", &[
        "human leg", "ape leg", "eagle leg", "giant caterpillar proleg", "ghoul leg", "monkey leg", "kappa leg",
        "phoenix leg", "giant vinegaroon feeler leg", "giant isopod short leg", "snapping turtle stubby leg",
    ]),
    ("UpperEff", &[
        "dullahan head-holding hand",
    ]),
    ("LowerEff", &[
        "mole hind foot",
    ]),
    ("biteless-accuracy", &[
        "deer head", "ooze nucleus", "pixie head", "harpy head", "myconid cap head", "treant bark head", "lich skull",
    ]),
    ("slither", &[
        "snake body", "basilisk body", "naga serpent tail", "spitting cobra body", "python coiled body",
        "bog leech body", "amphisbaena body", "vouivre body", "sandworm front segment", "sandworm middle segment",
        "sandworm tail segment",
    ]),
    ("many-legs", &[
        "crab carapace", "giant centipede trunk", "giant caterpillar body", "giant millipede trunk",
        "giant tick body", "giant woodlouse shell", "giant scorpion carapace", "giant horseshoe crab domed shell",
        "giant vinegaroon torso", "giant isopod plated torso", "giant coconut crab armoured torso",
        "giant lobster torso", "giant camel spider torso", "giant eurypterid torso", "spiderling body",
    ]),
    ("still-armour", &[
        "roll-up plates", "armour bands", "mei long feathered torso", "minmi plated torso",
    ]),
];

fn allowed(name: &str, rule: &str) -> bool {
    ALLOWED.iter().any(|(r, names)| *r == rule && names.contains(&name))
}

/// The lowest tier of a species built with each part (0: none).
fn tier_of(d: &'static PartDef, carried: &[(*const PartDef, u32)]) -> u32 {
    let p: *const PartDef = d;
    carried.iter().find(|(q, _)| *q == p).map_or(0, |e| e.1)
}

fn carried() -> Vec<(*const PartDef, u32)> {
    let mut out: Vec<(*const PartDef, u32)> = Vec::new();
    for s in Species::ALL {
        for part in &s.body(&mut IdGen::default()).parts {
            let p: *const PartDef = part.def;
            match out.iter_mut().find(|(q, _)| *q == p) {
                Some(e) => e.1 = e.1.min(s.tier()),
                None => out.push((p, s.tier())),
            }
        }
    }
    out
}

/// The band for a tier, or the widest over all tiers for tier 0.
fn band(b: &Tiers, tier: u32) -> (f32, f32) {
    match tier {
        1..=5 => b[tier as usize - 1],
        _ => b.iter().fold((f32::MAX, f32::MIN), |(lo, hi), (l, h)| (lo.min(*l), hi.max(*h))),
    }
}

fn still_armour(e: &ExtraEffect) -> i32 {
    match e {
        ExtraEffect::WhenStill(
            ExtraEffect::Armour(x)
            | ExtraEffect::TorsoArmour(x)
            | ExtraEffect::FirstHitArmour(x)
            | ExtraEffect::Protection(x),
        ) => *x,
        _ => 0,
    }
}

/// Every (rule, detail) one part breaks at a tier.
fn part_violations(d: &PartDef, tier: u32) -> Vec<(String, String)> {
    let g = group(d);
    let mut out = Vec::new();
    for (bg, s, b) in BANDS.iter().filter(|(bg, _, _)| *bg == g) {
        let (lo, hi) = band(b, tier);
        let v = stat(d, *s);
        if v < lo - 1e-4 || v > hi + 1e-4 {
            out.push((format!("{s:?}"), format!("{bg:?} {v} outside {lo}-{hi} (tier {tier})")));
        }
    }
    if g == G::Head && d.attack.is_none() && d.accuracy > BITELESS_HEAD_ACCURACY_CAP {
        out.push(("biteless-accuracy".into(), format!("accuracy {} with no bite", d.accuracy)));
    }
    if g == G::Torso && (d.lower_speed > 0.0 || d.lower_evasion > 0.0) {
        out.push(("slither".into(), format!("slithers ({} speed, {} evasion)", d.lower_speed, d.lower_evasion)));
    }
    if g == G::Torso {
        let legs = d.slots.iter().filter(|k| **k == Category::Limb).count();
        let cap = if tier == 1 { TIER1_TORSO_LIMB_SLOT_CAP } else { TORSO_LIMB_SLOT_CAP };
        if legs > cap {
            out.push(("many-legs".into(), format!("{legs} limb slots, cap {cap} (tier {tier})")));
        }
    }
    let still = d.extra.iter().map(still_armour).max().unwrap_or(0);
    if still > WHEN_STILL_ARMOUR_CAP {
        out.push(("still-armour".into(), format!("WhenStill armour {still}")));
    }
    out
}

/// Every (part name, rule, detail) broken in `ALL_PARTS`.
fn violations() -> Vec<(&'static str, String, String)> {
    let carried = carried();
    let mut out = Vec::new();
    for d in body::ALL_PARTS {
        for (rule, why) in part_violations(d, tier_of(d, &carried)) {
            out.push((d.name, rule, why));
        }
    }
    out
}

#[test]
fn every_part_sits_inside_the_part_rules() {
    let bad: Vec<String> = violations()
        .into_iter()
        .filter(|(name, rule, _)| !allowed(name, rule))
        .map(|(name, rule, why)| format!("  {name} / {rule}: {why}"))
        .collect();
    assert!(
        bad.is_empty(),
        "parts outside docs/part-rules.md (fix the part, or allow-list it with a reason):\n{}",
        bad.join("\n")
    );
}

#[test]
fn allow_list_is_not_stale() {
    let found = violations();
    let stale: Vec<String> = ALLOWED
        .iter()
        .flat_map(|(r, names)| names.iter().map(move |n| (*n, *r)))
        .filter(|(n, r)| !found.iter().any(|(name, rule, _)| name == n && rule == r))
        .map(|(n, r)| format!("{n} / {r}"))
        .collect();
    assert!(stale.is_empty(), "allow-list entries that no longer break their rule (remove them): {stale:?}");
}

#[test]
fn the_bands_hold_together() {
    for (g, s, b) in BANDS {
        for (lo, hi) in b {
            assert!(lo <= hi, "{g:?} {s:?}: {lo} > {hi}");
        }
    }
    assert!(body::HUMAN_HEAD.accuracy <= HEAD_ACCURACY_CAP && WHEN_STILL_ARMOUR_CAP >= 1);
}

#[test]
fn a_new_part_in_a_danger_zone_is_caught() {
    let rules =
        |d: &PartDef, tier: u32| -> Vec<String> { part_violations(d, tier).into_iter().map(|(r, _)| r).collect() };
    // A human torso passes at tier 2; shrunk to size 1 and slithering, it
    // is the amphisbaena exploit twice over.
    assert!(rules(&body::HUMAN_TORSO, 2).is_empty(), "{:?}", part_violations(&body::HUMAN_TORSO, 2));
    let serpent = PartDef { size: 1, lower_speed: 30.0, ..body::HUMAN_TORSO.clone() };
    let r = rules(&serpent, 2);
    assert!(r.contains(&"Size".to_string()) && r.contains(&"slither".to_string()), "{r:?}");
    // A slow insect leg at the points floor.
    let slow = PartDef { lower_speed: 4.0, max_hp: 1, ..body::HUMAN_LEG.clone() };
    assert!(rules(&slow, 1).contains(&"Speed".to_string()));
    // A sharp-eyed head.
    let keen = PartDef { accuracy: 8.0, ..body::HUMAN_HEAD.clone() };
    assert!(rules(&keen, 3).contains(&"Accuracy".to_string()));
}
