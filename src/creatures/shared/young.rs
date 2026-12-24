//! Young for the Brood rule (creature batch 2): the spiderling, the
//! hatchling and the young locust. Size 1, weak, tier 1, worth few points. They only ever come
//! from a brooding parent (`natural_rules`): never a floor template, a
//! mutation donor or an arena spawn (`is_young`). All stats GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::game::Species;
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use LimbPos::Lower;

/// Whether a species is a brood's young: it never spawns on its own and is
/// never a mutation template or donor.
pub fn is_young(s: Species) -> bool {
    matches!(s, Species::Spiderling | Species::Hatchling | Species::YoungLocust)
}

const YOUNG_HEAD_SLOTS: &[Category] = &[S, X];
const SPIDERLING_BODY_SLOTS: &[Category] = &[H, L, L, L, L, L, L, L, L];
const YOUNG_LOCUST_BODY_SLOTS: &[Category] = &[H, L, L, L, L, L, L];
const HATCHLING_BODY_SLOTS: &[Category] = &[H, L, L];

// ---- Spiderling: tier 1, size 1. A fast little biter. ----
// A small wolf spider (consistency audit, finding 24): eight legs like its
// parent (it had four), and a weak dose of the parent's poison.

/// Tiny fangs: 3 bites in 10 poison 1 a turn for 2 turns. GUESS.
pub static SPIDERLING_HEAD: PartDef = PartDef {
    name: "spiderling head",
    category: Category::Head,
    slots: YOUNG_HEAD_SLOTS,
    max_hp: 1,                                                                                  // GUESS
    accuracy: 4.0,                                                                              // GUESS
    vision: 6,                                                                                  // GUESS
    attack: Some(AttackDef { verb: "bite", damage: (1, 2), size: 1, kind: DamageType::Sharp }), // GUESS
    extra: &[ExtraEffect::BiteInflict(
        crate::status::Inflict::new(crate::status::StatusKind::Poison, 1, 2).with_chance(30),
    )],
    ..BLANK
};
pub static SPIDERLING_BODY: PartDef = PartDef {
    name: "spiderling body",
    category: Category::Structural,
    max_hp: 2, // GUESS
    slots: SPIDERLING_BODY_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static SPIDERLING_LEG: PartDef = PartDef {
    name: "spiderling leg",
    category: Category::Limb,
    max_hp: 1,
    upper_accuracy: 0.5,
    // Eight legs at 12 and 0.5 run and dodge like the four at 14 and 1.0 did.
    lower_speed: 12.0, // GUESS
    lower_evasion: 0.5,
    ..BLANK
};
/// Tiny extra: bristly hairs that feel the air (+1 evasion, GUESS).
pub static SPIDERLING_HAIRS: PartDef = PartDef {
    name: "spiderling hairs",
    category: Category::Extra,
    max_hp: 1,
    extra: &[ExtraEffect::Evasion(1.0)],
    ..BLANK
};

pub fn spiderling(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&SPIDERLING_HEAD, None, Lower), (&SPIDERLING_BODY, Some(0), Lower)];
    spec.extend([(&SPIDERLING_LEG, Some(1), Lower); 8]);
    spec.push((&SPIDERLING_HAIRS, Some(0), Lower));
    build(ids, &spec)
}

// ---- Hatchling: tier 1, size 1. A clumsy little dinosaur. ----

pub static HATCHLING_HEAD: PartDef = PartDef {
    name: "hatchling head",
    category: Category::Head,
    slots: YOUNG_HEAD_SLOTS,
    max_hp: 2,                                                                                 // GUESS
    accuracy: 4.0,                                                                             // GUESS
    vision: 6,                                                                                 // GUESS
    attack: Some(AttackDef { verb: "nip", damage: (1, 2), size: 1, kind: DamageType::Sharp }), // GUESS
    ..BLANK
};
pub static HATCHLING_BODY: PartDef = PartDef {
    name: "hatchling body",
    category: Category::Structural,
    max_hp: 3, // GUESS
    slots: HATCHLING_BODY_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static HATCHLING_LEG: PartDef = PartDef {
    name: "hatchling leg",
    category: Category::Limb,
    max_hp: 1,
    upper_accuracy: 0.5,
    lower_speed: 20.0, // GUESS
    lower_evasion: 0.5,
    ..BLANK
};
/// Tiny extra: the egg tooth it hatched with (+1 accuracy, GUESS).
pub static HATCHLING_EGG_TOOTH: PartDef = PartDef {
    name: "hatchling egg tooth",
    category: Category::Extra,
    max_hp: 1,
    extra: &[ExtraEffect::Accuracy(1.0)],
    ..BLANK
};

pub fn hatchling(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&HATCHLING_HEAD, None, Lower),
            (&HATCHLING_BODY, Some(0), Lower),
            (&HATCHLING_LEG, Some(1), Lower),
            (&HATCHLING_LEG, Some(1), Lower),
            (&HATCHLING_EGG_TOOTH, Some(0), Lower),
        ],
    )
}

// ---- Young locust: tier 1, size 1. A swarmling with a human face. ----

pub static YOUNG_LOCUST_HEAD: PartDef =
    head("young locust head", YOUNG_HEAD_SLOTS, 2, 1, 4.0, 6, sharp("bite", 1, 2, 1)); // GUESS
pub static YOUNG_LOCUST_BODY: PartDef = torso("young locust body", 2, 1, YOUNG_LOCUST_BODY_SLOTS, 10); // GUESS
pub static YOUNG_LOCUST_LEG: PartDef = bare_leg("young locust leg", 1, 1, 14.0, 0.5); // GUESS
/// Tiny extra: stubby wings (+5 speed, GUESS).
pub static YOUNG_LOCUST_WINGS: PartDef = extra("young locust wings", 1, 1, &[ExtraEffect::Speed(5.0)], 0.0);

pub fn young_locust(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&YOUNG_LOCUST_HEAD, None, Lower), (&YOUNG_LOCUST_BODY, Some(0), Lower)];
    spec.extend([(&YOUNG_LOCUST_LEG, Some(1), Lower); 6]);
    spec.push((&YOUNG_LOCUST_WINGS, Some(0), Lower));
    build(ids, &spec)
}
