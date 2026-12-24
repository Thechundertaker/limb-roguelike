//! Mundane animals from the first seven animals: hound, rat, cat, small dog
//! and ape. Builders and parts shared with other groups stay in
//! `creatures::first_animals`. Every stat is a GUESS.

use crate::body::*;
use Category::{Extra as X, Head as H, Limb as L, Structural as S};
use LimbPos::{Lower, Upper};

/// A small dog's head holds the torso and its ears (an extra).
const DOG_HEAD_SLOTS: &[Category] = &[S, X];
/// A hound's head holds the torso, its tongue and its nose (two extras).
const HOUND_HEAD_SLOTS: &[Category] = &[S, X, X];
/// An ape's head holds the torso and its brow ridge (an extra).
const APE_HEAD_SLOTS: &[Category] = &[S, X];
/// A rat's torso: a head, four legs and its tail (an extra).
const RAT_TORSO_SLOTS: &[Category] = &[H, L, L, L, L, X];

// ---- Hound: fast, bites hard, weak paws. ----

pub static HOUND_HEAD: PartDef = PartDef {
    name: "hound head",
    category: Category::Head,
    slots: HOUND_HEAD_SLOTS,
    max_hp: 5,
    size: 1,
    accuracy: 4.0,
    vision: 10,
    attack: Some(AttackDef { verb: "bite", damage: (2, 3), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static HOUND_TORSO: PartDef = PartDef {
    name: "hound torso",
    category: Category::Structural,
    max_hp: 9,
    size: 2,
    slots: TORSO_SLOTS,
    redirect: 15,
    ..BLANK
};
pub static HOUND_LEG: PartDef = PartDef {
    name: "hound leg",
    category: Category::Limb,
    max_hp: 4,
    size: 1,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 20.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static HOUND_PAW: PartDef = PartDef {
    name: "hound paw",
    max_hp: 3,
    attack: Some(AttackDef { verb: "scratch", damage: (1, 2), size: 1, kind: DamageType::Sharp }),
    lower_eff: 0.15,
    evasion_mod: 0.5,
    ..BLANK
};

// ---- Ape: a stronger cousin of the human body, with grasping feet. ----
// Ranged-sim balance pass (5-tile starts): weaker bite, pound and kick,
// less accurate arms. GUESS.

pub static APE_HEAD: PartDef = PartDef {
    intelligence: SMART_INTELLIGENCE,
    name: "ape head",
    category: Category::Head,
    slots: APE_HEAD_SLOTS,
    max_hp: 6,
    size: 2,
    accuracy: 6.0,
    vision: 10,
    attack: Some(AttackDef { verb: "bite", damage: (1, 2), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static APE_TORSO: PartDef = PartDef {
    name: "ape torso",
    category: Category::Structural,
    max_hp: 16,
    size: 3,
    slots: TORSO_SLOTS,
    redirect: 20,
    ..BLANK
};
pub static APE_ARM: PartDef = PartDef {
    name: "ape arm",
    natural: LimbPos::Upper,
    category: Category::Limb,
    max_hp: 7,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_damage: 1.0,
    lower_speed: 15.0,
    lower_evasion: 1.5,
    ..BLANK
};
pub static APE_LEG: PartDef = PartDef {
    name: "ape leg",
    category: Category::Limb,
    max_hp: 7,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.5,
    lower_damage: 1.0,
    lower_speed: 22.0,
    lower_evasion: 2.0,
    ..BLANK
};
pub static APE_HAND: PartDef = PartDef {
    name: "ape hand",
    natural: LimbPos::Upper,
    max_hp: 5,
    attack: Some(AttackDef { verb: "pound", damage: (2, 4), size: 2, kind: DamageType::Blunt }),
    upper_eff: 0.15,
    grasping: true,
    grip: 3,
    ..BLANK
};
pub static APE_FOOT: PartDef = PartDef {
    name: "ape foot",
    max_hp: 4,
    attack: Some(AttackDef { verb: "kick", damage: (1, 2), size: 2, kind: DamageType::Blunt }),
    lower_eff: 0.10,
    grasping: true,
    grip: 2,
    ..BLANK
};

// ---- First-floor animals: small and weak. All stats GUESS. ----

pub static RAT_HEAD: PartDef = PartDef {
    name: "rat head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 2,
    accuracy: 5.0,
    vision: 8,
    attack: Some(AttackDef { verb: "bite", damage: (1, 3), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static RAT_TORSO: PartDef = PartDef {
    name: "rat torso",
    category: Category::Structural,
    max_hp: 4,
    slots: RAT_TORSO_SLOTS,
    redirect: 10,
    ..BLANK
};
pub static RAT_LEG: PartDef = PartDef {
    name: "rat leg",
    category: Category::Limb,
    max_hp: 1,
    upper_accuracy: 0.5,
    lower_speed: 15.0,
    lower_evasion: 1.0,
    ..BLANK
};

pub static CAT_HEAD: PartDef = PartDef {
    name: "cat head",
    category: Category::Head,
    slots: CAT_HEAD_SLOTS,
    max_hp: 3,
    accuracy: 5.0,
    vision: 10,
    attack: Some(AttackDef { verb: "bite", damage: (1, 2), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static CAT_TORSO: PartDef =
    PartDef { name: "cat torso", category: Category::Structural, max_hp: 5, slots: TORSO_SLOTS, redirect: 10, ..BLANK };
pub static CAT_LEG: PartDef = PartDef {
    name: "cat leg",
    category: Category::Limb,
    max_hp: 2,
    slots: END_SLOT,
    upper_accuracy: 1.5,
    lower_speed: 14.0,
    lower_evasion: 0.8,
    ..BLANK
};
pub static CAT_PAW: PartDef = PartDef {
    name: "cat paw",
    max_hp: 1,
    attack: Some(AttackDef { verb: "claw", damage: (1, 3), size: 1, kind: DamageType::Sharp }),
    upper_eff: 0.20,
    lower_eff: 0.10,
    evasion_mod: 0.25,
    ..BLANK
};

pub static DOG_HEAD: PartDef = PartDef {
    name: "small dog head",
    category: Category::Head,
    slots: DOG_HEAD_SLOTS,
    max_hp: 3,
    accuracy: 5.0,
    vision: 10,
    attack: Some(AttackDef { verb: "bite", damage: (2, 3), size: 1, kind: DamageType::Sharp }),
    ..BLANK
};
pub static DOG_TORSO: PartDef = PartDef {
    name: "small dog torso",
    category: Category::Structural,
    max_hp: 6,
    slots: TORSO_SLOTS,
    redirect: 15,
    ..BLANK
};
pub static DOG_LEG: PartDef = PartDef {
    name: "small dog leg",
    category: Category::Limb,
    max_hp: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_speed: 14.0,
    lower_evasion: 0.75,
    ..BLANK
};
pub static DOG_PAW: PartDef = PartDef { name: "small dog paw", max_hp: 1, lower_eff: 0.10, ..BLANK };

// ---- Extras. No attacks; each has its own passive effect. ----

/// A cat's whiskers: feel the air move, dodge better. All stats GUESS.
pub static CAT_WHISKERS: PartDef = PartDef {
    name: "cat whiskers",
    category: Category::Extra,
    max_hp: 1,
    size: 1,
    extra: &[ExtraEffect::Evasion(2.0)],
    ..BLANK
};
/// A rat's tail: balance for a steadier strike. All stats GUESS.
pub static RAT_TAIL: PartDef = PartDef {
    name: "rat tail",
    category: Category::Extra,
    max_hp: 1,
    size: 1,
    extra: &[ExtraEffect::Accuracy(1.0)],
    ..BLANK
};
/// A small dog's ears: hear what it can't yet see. All stats GUESS.
pub static DOG_EARS: PartDef = PartDef {
    name: "small dog ears",
    category: Category::Extra,
    max_hp: 1,
    size: 1,
    extra: &[ExtraEffect::Vision(2)],
    ..BLANK
};
/// A hound's nose: it follows a scent to what it can't yet see, and to
/// where to bite. (It used to heal, which a nose can't be read to do: the
/// healing is the tongue's now.)
/// All stats GUESS.
pub static HOUND_NOSE: PartDef = PartDef {
    name: "hound nose",
    category: Category::Extra,
    max_hp: 2,
    size: 1,
    extra: &[ExtraEffect::Accuracy(1.0), ExtraEffect::Vision(2)],
    ..BLANK
};
/// A hound's tongue: it licks its wounds closed. (The healing its nose
/// used to give.) All stats GUESS.
pub static HOUND_TONGUE: PartDef = PartDef {
    name: "hound tongue",
    category: Category::Extra,
    max_hp: 1,
    size: 1,
    extra: &[ExtraEffect::Regen(1)],
    ..BLANK
};
/// An ape's heavy brow ridge: bone that takes the edge off every blow to
/// the head. (Cheek pouches, which it had before, are a monkey's.) All
/// stats GUESS.
pub static APE_BROW_RIDGE: PartDef = PartDef {
    name: "ape brow ridge",
    category: Category::Extra,
    max_hp: 3,
    size: 1,
    extra: &[ExtraEffect::Protection(1)],
    ..BLANK
};

// Animal templates are built head-first (playtest notes 2026-12-11): the
// head is the root and the torso hangs from it, so index 0 is the head and
// index 1 the torso. The head grows the slot that holds the torso.

pub fn hound(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&HOUND_HEAD, None, Lower), (&HOUND_TORSO, Some(0), Lower)];
    spec.extend((0..4).map(|_| (&HOUND_LEG, Some(1), Lower)));
    spec.extend((2..6).map(|i| (&HOUND_PAW, Some(i), Lower)));
    spec.push((&HOUND_TONGUE, Some(0), Lower));
    spec.push((&HOUND_NOSE, Some(0), Lower));
    build(ids, &spec)
}

pub fn rat(ids: &mut IdGen) -> Body {
    quadruped(ids, &RAT_TORSO, &RAT_HEAD, &RAT_LEG, 4, None, Some((&RAT_TAIL, 1)))
}

pub fn cat(ids: &mut IdGen) -> Body {
    quadruped(ids, &CAT_TORSO, &CAT_HEAD, &CAT_LEG, 4, Some(&CAT_PAW), Some((&CAT_WHISKERS, 0)))
}

pub fn small_dog(ids: &mut IdGen) -> Body {
    quadruped(ids, &DOG_TORSO, &DOG_HEAD, &DOG_LEG, 4, Some(&DOG_PAW), Some((&DOG_EARS, 0)))
}

pub fn ape(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&APE_HEAD, None, Lower),
            (&APE_TORSO, Some(0), Lower),
            (&APE_ARM, Some(1), Upper),
            (&APE_ARM, Some(1), Upper),
            (&APE_LEG, Some(1), Lower),
            (&APE_LEG, Some(1), Lower),
            (&APE_HAND, Some(2), Upper),
            (&APE_HAND, Some(3), Upper),
            (&APE_FOOT, Some(4), Lower),
            (&APE_FOOT, Some(5), Lower),
            (&APE_BROW_RIDGE, Some(0), Lower),
        ],
    )
}
