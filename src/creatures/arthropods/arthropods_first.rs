//! Arthropods from the first seven animals: crab and giant beetle. Builders
//! and parts shared with other groups stay in `creatures::first_animals`.
//! Every stat is a GUESS.

use crate::body::*;
use crate::element::Element;
use LimbPos::{Lower, Upper};

// ---- Crab: slow, armored, with big claws worth taking. ----

pub static CRAB_HEAD: PartDef = PartDef {
    name: "crab head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 4,
    size: 1,
    accuracy: 3.0,
    vision: 6,
    armored: true,
    point_bonus: 0.5,
    ..BLANK
};
pub static CRAB_CARAPACE: PartDef = PartDef {
    element: Some(Element::Water),
    name: "crab carapace",
    category: Category::Structural,
    max_hp: 12,
    size: 2,
    slots: CARAPACE_SLOTS,
    redirect: 35,
    armored: true,
    point_bonus: 0.5,
    ..BLANK
};
pub static CRAB_LEG: PartDef = PartDef {
    name: "crab leg",
    category: Category::Limb,
    max_hp: 3,
    size: 1,
    lower_speed: 9.0,
    lower_evasion: 0.3,
    ..BLANK
};
pub static CRAB_ARM: PartDef = PartDef {
    name: "crab arm",
    natural: LimbPos::Upper,
    category: Category::Limb,
    max_hp: 5,
    size: 2,
    slots: END_SLOT,
    upper_accuracy: 1.0,
    lower_damage: 1.0,
    lower_speed: 5.0,
    armored: true,
    point_bonus: 0.5,
    ..BLANK
};
pub static CRAB_CLAW: PartDef = PartDef {
    name: "crab claw",
    natural: LimbPos::Upper,
    max_hp: 7,
    size: 2,
    attack: Some(AttackDef { verb: "pinch", damage: (4, 7), size: 2, kind: DamageType::Sharp }),
    upper_eff: 0.10,
    lower_eff: 0.10,
    armored: true,
    point_bonus: 0.5,
    ..BLANK
};

pub static BEETLE_HEAD: PartDef = PartDef {
    name: "giant beetle head",
    category: Category::Head,
    slots: ANIMAL_HEAD_SLOTS,
    max_hp: 4,
    accuracy: 4.0,
    vision: 5,
    attack: Some(AttackDef { verb: "nip", damage: (2, 4), size: 1, kind: DamageType::Sharp }),
    armored: true,
    point_bonus: 0.5,
    ..BLANK
};
pub static BEETLE_SHELL: PartDef = PartDef {
    name: "giant beetle shell",
    category: Category::Structural,
    max_hp: 6,
    size: 2,
    slots: SHELL_SLOTS,
    redirect: 30,
    armored: true,
    point_bonus: 0.5,
    ..BLANK
};
pub static BEETLE_LEG: PartDef = PartDef {
    name: "giant beetle leg",
    category: Category::Limb,
    max_hp: 1,
    upper_accuracy: 0.5,
    lower_speed: 8.0,
    lower_evasion: 0.3,
    ..BLANK
};
/// A giant beetle's wings: short buzzing hops. All stats GUESS.
pub static BEETLE_WINGS: PartDef = PartDef {
    name: "giant beetle wings",
    category: Category::Extra,
    max_hp: 2,
    size: 1,
    extra: &[ExtraEffect::Speed(10.0)],
    ..BLANK
};
/// A crab's barnacles: a crust that blunts every blow. All stats GUESS.
pub static CRAB_BARNACLES: PartDef = PartDef {
    element: Some(Element::Water),
    name: "crab barnacles",
    category: Category::Extra,
    max_hp: 3,
    size: 1,
    extra: &[ExtraEffect::Protection(1)],
    ..BLANK
};

pub fn crab(ids: &mut IdGen) -> Body {
    let mut spec = vec![(&CRAB_HEAD, None, Lower), (&CRAB_CARAPACE, Some(0), Lower)];
    // Eight walking legs and two clawed arms, like the coconut crab and
    // the lobster (consistency audit, finding 24).
    spec.extend((0..8).map(|_| (&CRAB_LEG, Some(1), Lower)));
    spec.push((&CRAB_ARM, Some(1), Upper));
    spec.push((&CRAB_ARM, Some(1), Upper));
    spec.push((&CRAB_CLAW, Some(10), Upper));
    spec.push((&CRAB_CLAW, Some(11), Upper));
    spec.push((&CRAB_BARNACLES, Some(1), Lower));
    build(ids, &spec)
}

pub fn giant_beetle(ids: &mut IdGen) -> Body {
    quadruped(ids, &BEETLE_SHELL, &BEETLE_HEAD, &BEETLE_LEG, 6, None, Some((&BEETLE_WINGS, 1)))
}
