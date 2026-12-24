//! Extras pass, sections 3-5 (data side): the 25 mutation-only extras,
//! their pool in mutation, and the downside pass on existing extras.

use crate::body::{self, Category, ExtraEffect, ExtraEffect::*, IdGen, PartDef};
use crate::creatures::mutation_extras::{self as mx, is_mutation_only, MUTATION_ONLY_EXTRAS};
use crate::creatures::{self, bugs, humanoids_b1};
use crate::game::Species;
use crate::mutate::{self, Role, MUTATION_ONLY_EXTRA_WEIGHT};
use crate::rng::Rng;
use crate::status::{Inflict, StatusKind};
use crate::tests::snapshot::snapshot;

#[test]
fn mutation_only_extras_are_18_extras_all_in_the_catalogue() {
    // 25 in the draft; the consistency audit gave some to the species they
    // are named after, and those left this list. Creature batch 3 added
    // its new rules (the corroding bite). Census: `[parts.mutation_only_extras]`.
    let names: Vec<&str> = MUTATION_ONLY_EXTRAS.iter().map(|d| d.name).collect();
    snapshot("parts.mutation_only_extras", &names.join("\n"));
    for d in MUTATION_ONLY_EXTRAS {
        assert_eq!(d.category, Category::Extra, "{}", d.name);
        assert!(body::ALL_PARTS.iter().any(|a| std::ptr::eq(*a, *d)), "{} is in ALL_PARTS", d.name);
        assert!(!d.extra.is_empty() || d.ranged.is_some(), "{} does something", d.name);
    }
    // No name repeats any other catalogue part.
    for d in MUTATION_ONLY_EXTRAS {
        let same = body::ALL_PARTS.iter().filter(|a| a.name == d.name).count();
        assert_eq!(same, 1, "{} is named once", d.name);
    }
}

#[test]
fn mutation_extras_are_on_no_species() {
    for s in Species::ALL {
        let b = s.body(&mut IdGen::default());
        for p in &b.parts {
            assert!(!is_mutation_only(p.def), "{} carries {}", s.name(), p.name());
        }
        assert!(mutate::donor_extras(s).iter().all(|d| !is_mutation_only(d)), "{}", s.name());
    }
}

#[test]
fn mutation_extras_pool_is_separate_and_quarter_weight() {
    assert_eq!(MUTATION_ONLY_EXTRA_WEIGHT, 0.25);
    let (normal, rare) = mutate::extra_pools();
    // Creature batch 3: extras with a new batch 3 rule roll at the rare
    // weight too.
    let b3 = rare.iter().filter(|(d, _)| mutate::is_rare_rule_extra(d)).count();
    assert!(b3 > 0);
    assert_eq!(rare.len(), MUTATION_ONLY_EXTRAS.len() + b3);
    assert!(rare.iter().all(|(d, _)| is_mutation_only(d) || mutate::is_rare_rule_extra(d)));
    assert!(normal.iter().all(|(d, _)| !is_mutation_only(d) && !mutate::is_rare_rule_extra(d)));
    assert!(!normal.is_empty());
    // 4 normal entries at weight 1 and 4 rare at 0.25: the rare ones get
    // the top fifth of the roll, a twentieth each.
    let n: Vec<_> = normal[..4].to_vec();
    let r: Vec<_> = rare[..4].to_vec();
    let mut counts = [0usize; 8];
    let steps = 10_000;
    for i in 0..steps {
        let x = (i as f64 + 0.5) / steps as f64;
        let (d, _) = mutate::weighted_extra_pick(&n, &r, x).unwrap();
        let at = n.iter().chain(&r).position(|(e, _)| std::ptr::eq(*e, d)).unwrap();
        counts[at] += 1;
    }
    for c in &counts[..4] {
        assert_eq!(*c, 2000);
    }
    for c in &counts[4..] {
        assert_eq!(*c, 500);
    }
    assert!(mutate::weighted_extra_pick(&[], &[], 0.3).is_none());
    assert!(mutate::weighted_extra_pick(&[], &r, 0.99).is_some());
}

#[test]
fn mutation_extras_come_from_mutation_but_never_through_conversion() {
    let mut converted = 0;
    let mut rolled = 0;
    for seed in 0..600u64 {
        let mut rng = Rng::new(seed * 31 + 5);
        let budget = [8.0, 15.0, 30.0, 60.0][seed as usize % 4];
        let k = mutate::make_kind(Role::Medium, budget, &mut rng);
        let has = k.proto.parts.iter().any(|p| is_mutation_only(p.def));
        if k.history.donor.is_some() {
            converted += 1;
            assert!(!has, "{}: a converted creature has a mutation-only extra", k.name);
        } else if has {
            rolled += 1;
        }
    }
    assert!(converted > 0, "some creatures were converted");
    assert!(rolled > 0, "mutation-only extras turn up on mutated creatures");
}

#[test]
fn mutation_extras_effects_match_the_draft() {
    use StatusKind::*;
    let has = |d: &PartDef, e: ExtraEffect| assert!(d.extra.contains(&e), "{} has {:?}", d.name, e);
    has(&mx::INK_SAC, Burst(2, 10, Inflict::new(AccuracyDown, 3, 3)));
    has(&mx::INK_SAC, Burst(2, 10, Inflict::new(Blinded, 3, 3)));
    has(&mx::ELECTRIC_ORGAN, OnStruck(Inflict::new(Stun, 0, 1).with_chance(20)));
    has(&mx::NIGHTMARE_HORN, Charge(3));
    has(&mx::NIGHTMARE_HORN, ChargeInflict(Inflict::new(Frightened, 40, 3)));
    has(&mx::HELLHOUND_MAW, StrikeInflict(Inflict::new(Burning, 1, 2).with_chance(35)));
    for d in [&mx::PHOENIX_FEATHERS, &mx::HELLHOUND_MAW] {
        assert_eq!(d.element, Some(crate::element::Element::Fire), "{}", d.name);
    }
    // The bombardier gland turned Wood with elemental damage (Chig 12).
    assert_eq!(creatures::BOMBARDIER_GLAND.element, Some(crate::element::Element::Wood));
    // The three natural shots and what they carry.
    let shots = [
        (&mx::BLOOD_SQUIRTING_EYES, "squirt", (0, 0), 3, 7, Inflict::new(Blinded, 3, 4)),
        (&mx::BANSHEE_THROAT, "wail", (0, 0), 4, 8, Inflict::new(Frightened, 40, 3)),
        (&mx::HEXING_EYE, "hex", (0, 0), 4, 7, Inflict::new(Exposed, 2, 4)),
    ];
    for (d, verb, dmg, range, recharge, inflict) in shots {
        let r = d.ranged.as_ref().unwrap_or_else(|| panic!("{} shoots", d.name));
        assert_eq!(
            (r.verb, r.damage, r.range.max, r.charges, r.recharge, r.inflict),
            (verb, dmg, range, 1, recharge, Some(inflict))
        );
    }
    // The 8 downsides.
    has(&mx::ADRENAL_GLAND, WhenHurt(40, &Accuracy(-1.0)));
    has(&mx::HEAVY_SHELL, Speed(-20.0));
    has(&mx::PUFFER_SAC, WhenHurt(50, &Speed(-15.0)));
    has(&mx::SLIME_GLANDS, Grip(-1));
    has(&mx::WRAITH_SHROUD, Armour(-1));
    has(&mx::GRAVECOLD_HEART, Speed(-5.0));
    has(&mx::BERSERKER_HEART, Evasion(-2.0));
    has(&mx::CYCLOPS_EYE, Vision(-2));
}

/// Review 3 (Chig's rule): the formula prices the status/ranged part of a
/// mixed extra and the hand `point_bonus` pays for the rest, so these
/// mixed ones carry one for their non-status part. GUESS values.
const MIXED: &[(&str, f32)] = &[
    ("charging tusks", 0.5),   // Charge 4
    ("nightmare horn", 0.5),   // Charge 3
    ("rattle", 0.5),           // Hesitate 20
    ("phoenix feathers", 0.5), // +10 speed
    ("mirror scales", 0.5),    // +3 ranged evasion
];

#[test]
fn mutation_extras_point_bonus_only_on_plain_ones() {
    for d in MUTATION_ONLY_EXTRAS {
        let status_or_ranged = d.ranged.is_some()
            || d.extra.iter().any(|e| {
                matches!(e, Burst(..) | OnStruck(_) | ChargeInflict(_) | Aura(..) | BiteInflict(_) | OnBitten(_))
            });
        if let Some((_, bonus)) = MIXED.iter().find(|(n, _)| *n == d.name) {
            assert!(status_or_ranged, "{}", d.name);
            assert_eq!(d.point_bonus, *bonus, "{}: hand bonus for its non-status part", d.name);
        } else if status_or_ranged {
            assert_eq!(d.point_bonus, 0.0, "{}: the status/ranged formula prices it", d.name);
        }
        assert_eq!((d.point_bonus * 2.0).fract(), 0.0, "{}: 0.5 steps", d.name);
    }
}

/// Every species-carried extra in `ALL_PARTS` with a downside, and its
/// downsides, one per line.
fn downside_census() -> String {
    let mut out = String::new();
    for d in body::ALL_PARTS.iter().filter(|d| d.category == Category::Extra && !is_mutation_only(d)) {
        let downs: Vec<String> = d.extra.iter().filter(|e| is_downside(e)).map(|e| format!("{e:?}")).collect();
        if !downs.is_empty() {
            out += &format!("{}: {}\n", d.name, downs.join(", "));
        }
    }
    out
}

/// Whether an effect is one of the downside pass's downsides.
fn is_downside(e: &ExtraEffect) -> bool {
    match e {
        Speed(x) | Evasion(x) | RangedEvasion(x) => *x < 0.0,
        WhenHurt(_, inner) => is_downside(inner),
        Conspicuous(_) | Fragile(_) | ElementBane(_) | OnUse(_) => true,
        _ => false,
    }
}

#[test]
fn mutation_extras_downside_pass_is_on_every_extra() {
    // Which extras carry which downsides is a census
    // (`[parts.extra_downsides]`): every species-carried extra with a
    // downside, and exactly its downsides; any other has none.
    snapshot("parts.extra_downsides", &downside_census());
    // The forceps and the barbed tail have none.
    assert!(!bugs::FORCEPS.extra.iter().any(is_downside));
    assert!(!humanoids_b1::BARBED_TAIL.extra.iter().any(is_downside));
}

/// The Fire parts (part-elements.md, Fire table, as built, plus every
/// creature batch since), as a census: `[parts.fire]`. The bombardier
/// gland is Wood now (Chig 12).
#[test]
fn mutation_extras_fire_tags() {
    let names: Vec<&str> =
        body::ALL_PARTS.iter().filter(|d| d.element == Some(crate::element::Element::Fire)).map(|d| d.name).collect();
    snapshot("parts.fire", &names.join("\n"));
}
