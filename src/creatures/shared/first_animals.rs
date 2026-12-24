//! The human's parts and body builder, and the `quadruped` builder the
//! first seven animals share. The animals themselves are in
//! `mundane_first` (hound, ape, rat, cat, small dog) and `arthropods_first`
//! (crab, giant beetle). All three are re-exported from `body`, so
//! `body::HUMAN_HEAD`, `body::RAT_HEAD` and `body::rat` still work.

use crate::body::*;
use LimbPos::{Lower, Upper};

// ---- Basic (human) parts. All stats GUESS. ----

pub static HUMAN_HEAD: PartDef = PartDef {
    name: "human head",
    category: Category::Head,
    max_hp: 8,
    size: 2,
    accuracy: 5.0,
    vision: 10,
    intelligence: SMART_INTELLIGENCE,
    attack: Some(AttackDef { verb: "headbutt", damage: (1, 2), size: 2, kind: DamageType::Blunt }),
    ..BLANK
};
pub static HUMAN_TORSO: PartDef = PartDef {
    name: "human torso",
    category: Category::Structural,
    max_hp: 14,
    size: 3,
    slots: TORSO_SLOTS,
    redirect: 20,
    ..BLANK
};
/// Arms and legs can each sit in an upper or a lower slot. An arm works
/// as a leg but less well, and a leg works as an arm but less well. GUESS.
pub static HUMAN_ARM: PartDef = PartDef {
    name: "human arm",
    natural: LimbPos::Upper,
    category: Category::Limb,
    max_hp: 6,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 2.0,
    lower_damage: 1.0,
    lower_speed: 15.0,
    lower_evasion: 1.0,
    ..BLANK
};
pub static HUMAN_LEG: PartDef = PartDef {
    name: "human leg",
    category: Category::Limb,
    max_hp: 7,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_damage: 1.0,
    lower_speed: 25.0,
    lower_evasion: 2.0,
    ..BLANK
};
pub static HUMAN_HAND: PartDef = PartDef {
    name: "human hand",
    natural: LimbPos::Upper,
    max_hp: 4,
    attack: Some(AttackDef { verb: "punch", damage: (1, 3), size: 2, kind: DamageType::Blunt }),
    upper_eff: 0.10,
    grasping: true,
    grip: 2,
    ..BLANK
};
pub static HUMAN_FOOT: PartDef = PartDef {
    name: "human foot",
    max_hp: 4,
    attack: Some(AttackDef { verb: "kick", damage: (2, 5), size: 2, kind: DamageType::Blunt }),
    lower_eff: 0.20,
    ..BLANK
};

pub(crate) fn quadruped(
    ids: &mut IdGen,
    torso: &'static PartDef,
    head: &'static PartDef,
    leg: &'static PartDef,
    legs: usize,
    foot: Option<&'static PartDef>,
    extra: Option<(&'static PartDef, usize)>,
) -> Body {
    let mut spec = vec![(head, None, Lower), (torso, Some(0), Lower)];
    spec.extend((0..legs).map(|_| (leg, Some(1), Lower)));
    if let Some(foot) = foot {
        spec.extend((2..2 + legs).map(|i| (foot, Some(i), Lower)));
    }
    // An extra on the head (0) or the torso (1), in that part's own slot.
    if let Some((def, holder)) = extra {
        spec.push((def, Some(holder), Lower));
    }
    build(ids, &spec)
}

/// A standard human body (reference for tests and balance checks).
#[cfg_attr(not(test), allow(dead_code))]
pub fn human(ids: &mut IdGen) -> Body {
    build(
        ids,
        &[
            (&HUMAN_TORSO, None, Lower),
            (&HUMAN_HEAD, Some(0), Lower),
            (&HUMAN_ARM, Some(0), Upper),
            (&HUMAN_ARM, Some(0), Upper),
            (&HUMAN_LEG, Some(0), Lower),
            (&HUMAN_LEG, Some(0), Lower),
            (&HUMAN_HAND, Some(2), Upper),
            (&HUMAN_HAND, Some(3), Upper),
            (&HUMAN_FOOT, Some(4), Lower),
            (&HUMAN_FOOT, Some(5), Lower),
        ],
    )
}
