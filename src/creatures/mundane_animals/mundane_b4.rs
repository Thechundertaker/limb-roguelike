//! Mundane animals, creature batch 4 (groups to 75, Chig 2026-12-21).
//!
//! Five thinking animals, all born at intelligence tier 3 (a head of
//! intelligence 12, like the dragon): chimpanzee, orangutan, raven,
//! cockatoo and orca. Being tier 3 they spawn only as loners or guardians
//! (`mutate::natural_tier3`) and use every tier 3 behaviour
//! (src/game/tier3_ai.rs): retreat and heal, called shots, rally, pick
//! their fights. Bodies are head-rooted like the other mundane animals,
//! built with `mundane::assemble`. No new rule: every effect is an
//! existing extra. Every number is a GUESS, tuned in the bump sim to the
//! power tiers.

use crate::body::*;
use crate::creatures::parts::*;

use crate::creatures::{CROW_LEG, CROW_TALON, FEATHERED_WINGS, SMALL_FEATHERED_WINGS};
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use ExtraEffect::*;
use LimbPos::{Lower, Upper};

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// Intelligence of every head in this batch: tier 3 on its own (the
/// dragon's 12).
const MU4_MIND: f32 = DRAGON_INTELLIGENCE;

/// A head holding the torso and one extra.
const MU4_HEAD_X: &[Category] = &[S, X];
/// Four limbs and one extra.
const MU4_FOUR_X: &[Category] = &[H, L, L, L, L, X];
/// Two legs (or flippers) and one extra (wings, flukes).
const MU4_TWO_X: &[Category] = &[H, L, L, X];
/// Two flippers and two extras (flukes, blubber).
const MU4_TWO_XX: &[Category] = &[H, L, L, X, X];

// ---- Chimpanzee: tier 3, size 2, predator. Clever and violent. ----

pub static CHIMPANZEE_HEAD: PartDef =
    smart_head("chimpanzee head", MU4_HEAD_X, 8, 1, 5.0, 10, MU4_MIND, sharp("bite", 2, 4, 1));
pub static CHIMPANZEE_TORSO: PartDef = torso("chimpanzee torso", 22, 2, MU4_FOUR_X, 25);
pub static CHIMPANZEE_ARM: PartDef = limb("chimpanzee arm", Upper, 6, 1, true, 1.5, (0.5, 12.0, 0.5));
/// Grasping hands: it picks up gear and throws it, like the monkey.
pub static CHIMPANZEE_HAND: PartDef = hand("chimpanzee hand", 3, 1, blunt("punch", 2, 4, 1), 0.10, 2);
pub static CHIMPANZEE_LEG: PartDef = leg("chimpanzee leg", 5, 1, 20.0, 0.8);
pub static CHIMPANZEE_FOOT: PartDef =
    PartDef { grasping: true, grip: 1, ..limb_end("chimpanzee grasping foot", 2, 1, None, (0.0, 0.10)) };
/// Torso extra: below half HP it flies into a rage, +40% damage. The
/// same effect and price as the gorilla's silverback temper. GUESS.
pub static CHIMPANZEE_FURY: PartDef = extra("chimpanzee fury", 3, 1, &[WhenHurt(50, &Damage(0.4))], 1.0);

/// Chimpanzee: two arms with grasping hands (it picks up and throws
/// gear), two legs with grasping feet, a fury when hurt.
pub fn chimpanzee(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &CHIMPANZEE_HEAD,
        &CHIMPANZEE_TORSO,
        &biped(&CHIMPANZEE_ARM, Some(&CHIMPANZEE_HAND), &CHIMPANZEE_LEG, Some(&CHIMPANZEE_FOOT)),
        &[(&CHIMPANZEE_FURY, 1)],
    )
}

// ---- Orangutan: tier 3, size 3, neutral. Patient, strong, long arms. ----

pub static ORANGUTAN_HEAD: PartDef =
    smart_head("orangutan flanged head", MU4_HEAD_X, 9, 1, 5.0, 10, MU4_MIND, sharp("bite", 2, 4, 1));
pub static ORANGUTAN_TORSO: PartDef = torso("orangutan shaggy torso", 30, 3, MU4_FOUR_X, 25);
/// Long arms: reach and a strong pull. GUESS.
pub static ORANGUTAN_ARM: PartDef = limb("orangutan long arm", Upper, 7, 2, true, 2.0, (0.5, 10.0, 0.4));
/// Its grip holds what it hits in place (the grab rule, no damage a
/// turn). GUESS.
pub static ORANGUTAN_HAND: PartDef = PartDef {
    extra: &[Grab { damage: 1 }],
    point_bonus: 0.5,
    ..hand("orangutan hooked hand", 4, 1, blunt("pound", 4, 6, 1), 0.10, 2)
};
pub static ORANGUTAN_LEG: PartDef = leg("orangutan short leg", 5, 1, 18.0, 0.4);
pub static ORANGUTAN_FOOT: PartDef =
    PartDef { grasping: true, grip: 1, ..limb_end("orangutan handlike foot", 2, 1, None, (0.0, 0.10)) };
/// Torso extra: patience. After standing still, +2 accuracy. GUESS.
pub static ORANGUTAN_PATIENCE: PartDef = extra("orangutan patience", 3, 1, &[WhenStill(&Accuracy(2.0))], 0.5);

/// Orangutan: long arms whose hooked hands grab and hold, handlike feet,
/// patience when still.
pub fn orangutan(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ORANGUTAN_HEAD,
        &ORANGUTAN_TORSO,
        &biped(&ORANGUTAN_ARM, Some(&ORANGUTAN_HAND), &ORANGUTAN_LEG, Some(&ORANGUTAN_FOOT)),
        &[(&ORANGUTAN_PATIENCE, 1)],
    )
}

// ---- Raven: tier 2, size 2, neutral. The crow's smarter cousin. ----

pub static RAVEN_HEAD: PartDef = smart_head("raven head", MU4_HEAD_X, 7, 1, 6.0, 12, MU4_MIND, sharp("peck", 3, 5, 1));
/// Size 2: a tier 2 torso is size 2 or more (docs/part-rules.md).
pub static RAVEN_TORSO: PartDef = torso("raven torso", 22, 2, MU4_TWO_X, 20);
pub static RAVEN_LEG: PartDef = limb("raven leg", Lower, 3, 1, true, 1.0, (0.0, 22.0, 1.2));
pub static RAVEN_TALON: PartDef = limb_end("raven talon", 2, 1, sharp("rake", 2, 3, 1), (0.05, 0.10));
/// Head extra: it pecks at the eyes. A third of its bites blind (-2
/// vision, less accuracy) for 2 turns. GUESS.
pub static EYE_PECKING_BEAK: PartDef =
    extra("eye-pecking beak", 2, 1, &[BiteInflict(Inflict::new(Blinded, 2, 2).with_chance(33))], 0.0);

/// Raven: raking talons, feathered wings, an eye-pecking
/// beak.
pub fn raven(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &RAVEN_HEAD,
        &RAVEN_TORSO,
        &[(&RAVEN_LEG, Some(&RAVEN_TALON), Lower), (&RAVEN_LEG, Some(&RAVEN_TALON), Lower)],
        &[(&EYE_PECKING_BEAK, 0), (&FEATHERED_WINGS, 1)],
    )
}

// ---- Cockatoo: tier 1, size 1, neutral. A noisy talker. ----

pub static COCKATOO_HEAD: PartDef =
    smart_head("cockatoo crested head", MU4_HEAD_X, 3, 1, 4.0, 10, MU4_MIND, sharp("peck", 1, 2, 1));
pub static COCKATOO_TORSO: PartDef = torso("cockatoo torso", 5, 1, MU4_TWO_X, 15);
/// Head extra: it mimics voices and screeches them. Every 8 turns, foes
/// within 3 tiles are thrown off by a voice behind them (-2 accuracy for
/// 2 turns). GUESS.
pub static COCKATOO_SCREECH: PartDef =
    extra("cockatoo screech", 1, 1, &[Burst(3, 8, Inflict::new(AccuracyDown, 2, 2))], 0.0);

/// Cockatoo: the crow's legs and talons, small wings, a mimicking screech.
pub fn cockatoo(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &COCKATOO_HEAD,
        &COCKATOO_TORSO,
        &[(&CROW_LEG, Some(&CROW_TALON), Lower), (&CROW_LEG, Some(&CROW_TALON), Lower)],
        &[(&COCKATOO_SCREECH, 0), (&SMALL_FEATHERED_WINGS, 1)],
    )
}

// ---- Orca: tier 5, size 5, predator. The thinking apex hunter. ----

pub static ORCA_HEAD: PartDef = PartDef {
    element: Some(Element::Water),
    affinity_only: true,
    ..smart_head("orca toothed head", MU4_HEAD_X, 18, 3, 6.0, 10, MU4_MIND, sharp("bite", 6, 9, 3))
};
pub static ORCA_TORSO: PartDef =
    PartDef { element: Some(Element::Water), ..torso("orca blubbery torso", 72, 5, MU4_TWO_XX, 30) };
/// Flippers: it swims, and on land it heaves itself along.
/// GUESS.
pub static ORCA_FLIPPER: PartDef =
    PartDef { extra: &[Swims], element: Some(Element::Water), ..bare_leg("orca flipper", 16, 2, 30.0, 0.6) };
/// Head extra: echolocation. +2 vision and +1 accuracy. GUESS.
pub static ORCA_ECHOLOCATION: PartDef = extra("orca echolocation", 3, 1, &[Vision(2), Accuracy(1.0)], 0.5);
/// Torso extra: it swims with its tail, so the tail lunges (leaps) 3
/// tiles every 4 turns and slaps with every bump. GUESS.
pub static ORCA_FLUKES: PartDef = PartDef {
    element: Some(Element::Water),
    affinity_only: true,
    attack: blunt("slap", 5, 7, 2),
    ..extra("orca flukes", 10, 3, &[Leap(3, 4), Swims], 1.0)
};

/// Torso extra: a thick layer of blubber. +1 torso armour, heals 1 HP
/// every 4 turns. GUESS.
pub static ORCA_BLUBBER: PartDef = PartDef {
    element: Some(Element::Water),
    ..extra("orca blubber coat", 6, 2, &[TorsoArmour(1), RegenEvery(1, 4)], 1.5)
};

/// Orca: a toothed head with echolocation, a blubbery torso, two
/// flippers, lunging flukes and blubber.
pub fn orca(ids: &mut IdGen) -> Body {
    assemble(
        ids,
        &ORCA_HEAD,
        &ORCA_TORSO,
        &[(&ORCA_FLIPPER, None, Lower), (&ORCA_FLIPPER, None, Lower)],
        &[(&ORCA_ECHOLOCATION, 0), (&ORCA_FLUKES, 1), (&ORCA_BLUBBER, 1)],
    )
}
