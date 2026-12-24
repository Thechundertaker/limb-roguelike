//! Arthropods from the natural ranged batch (enemy AI and ranged handoff,
//! section 6): giant bolas spider and giant pistol shrimp. Builders and
//! parts shared with other groups stay in `creatures::ranged_e`. Every stat
//! is a GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::ranged_e::*;
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L, Structural as S};

/// Eight legs and one extra (the bolas, the pistol claw).
const EIGHT_LEG_EXTRA_SLOTS_E: &[Category] = &[H, L, L, L, L, L, L, L, L, X];

// ---- Giant bolas spider: tier 2, size 2. Snares you, then bites. ----

pub static BOLAS_SPIDER_HEAD: PartDef =
    head("giant bolas spider head", &[S], 9, 1, 6.0, 8, hit("bite", 4, 7, 1, DamageType::Sharp));
pub static BOLAS_SPIDER_ABDOMEN: PartDef = torso("giant bolas spider abdomen", 20, 2, EIGHT_LEG_EXTRA_SLOTS_E, 35);
pub static BOLAS_SPIDER_LEG: PartDef = bare_leg("giant bolas spider leg", 3, 1, 11.0, 0.5);
/// Torso extra: giant bolas spider. A sticky blob swung on a line: 4
/// tiles, -40 speed for 3 turns, every 5 turns. GUESS.
pub static BOLAS: PartDef =
    shooter_e("bolas", 2, shot_e("sling", (0, 0), 1, DamageType::Blunt, 4, 1, 5, Some(Inflict::new(Slow, 40, 3))), &[]);

/// Giant bolas spider: fangs, eight legs and a bolas on the abdomen.
pub fn giant_bolas_spider(ids: &mut IdGen) -> Body {
    let legs = [(&BOLAS_SPIDER_LEG, None); 8];
    body_e(ids, &BOLAS_SPIDER_HEAD, &BOLAS_SPIDER_ABDOMEN, &legs, &[(&BOLAS, 1)])
}

// ---- Giant pistol shrimp: tier 2, size 2. Armoured; its snap stuns. ----

pub static PISTOL_SHRIMP_HEAD: PartDef = PartDef {
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..head("giant pistol shrimp head", &[S], 10, 1, 6.0, 7, hit("nip", 4, 7, 1, DamageType::Sharp))
};
pub static PISTOL_SHRIMP_CARAPACE: PartDef = PartDef {
    element: Some(Element::Water),
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    ..torso("giant pistol shrimp carapace", 22, 2, EIGHT_LEG_EXTRA_SLOTS_E, 35)
};
/// Eight legs at 9 and 0.2 run and dodge about like the six at 10 and 0.3.
pub static PISTOL_SHRIMP_LEG: PartDef = bare_leg("giant pistol shrimp leg", 2, 1, 9.0, 0.2);
/// Torso extra: giant pistol shrimp. A claw that snaps a shock wave: 3
/// tiles, 2-3 blunt + water, 30% to stun for 1 turn, every 5 turns. GUESS.
pub static PISTOL_CLAW: PartDef = PartDef {
    element: Some(Element::Water),
    size: 2,
    armored: true,
    point_bonus: 0.5,
    ..shooter_e(
        "pistol claw",
        5,
        shot_e("snap", (2, 3), 1, DamageType::Blunt, 3, 1, 5, Some(Inflict::new(Stun, 0, 1).with_chance(30))),
        &[ExtraEffect::Conspicuous(3)],
    )
};

/// Giant pistol shrimp: an armoured carapace on eight walking legs (a
/// decapod: the claws are the fifth pair; it had six legs, consistency
/// audit, finding 24), a pistol claw.
pub fn giant_pistol_shrimp(ids: &mut IdGen) -> Body {
    let legs = [(&PISTOL_SHRIMP_LEG, None); 8];
    body_e(ids, &PISTOL_SHRIMP_HEAD, &PISTOL_SHRIMP_CARAPACE, &legs, &[(&PISTOL_CLAW, 1)])
}
