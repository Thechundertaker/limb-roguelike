//! Mythic beasts from the natural ranged batch (enemy AI and ranged handoff,
//! section 6): thunderbird. Builders and parts shared with other groups stay
//! in `creatures::ranged_e`. Every stat is a GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::ranged_e::*;
use crate::creatures::GREAT_FEATHERED_WINGS;
use crate::element::Element;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Head as H, Limb as L};

/// Two legs and wings.
const BIRD_SLOTS_E: &[Category] = &[H, L, L, X];

// ---- Thunderbird: tier 4, size 4. A storm on wings. ----

pub static THUNDERBIRD_HEAD: PartDef = PartDef {
    element: Some(Element::Lightning),
    affinity_only: true,
    ..head("thunderbird head", HEAD_SLOTS_E, 12, 2, 7.0, 12, hit("peck", 3, 5, 2, DamageType::Sharp))
};
pub static THUNDERBIRD_TORSO: PartDef =
    PartDef { element: Some(Element::Lightning), ..torso("thunderbird torso", 29, 4, BIRD_SLOTS_E, 30) };
pub static THUNDERBIRD_LEG: PartDef = limb("thunderbird leg", LimbPos::Lower, 8, 2, true, 0.5, (0.5, 20.0, 1.5));
pub static THUNDERBIRD_TALON: PartDef = PartDef {
    name: "thunderbird talon",
    max_hp: 5,
    size: 2,
    attack: hit("rake", 3, 5, 2, DamageType::Sharp),
    upper_eff: 0.10,
    lower_eff: 0.20,
    ..BLANK
};
/// Head extra: thunderbird. A bolt of lightning: 5 tiles, 3-6
/// element-only lightning, 25% to stun for 1 turn, every 6 turns. GUESS.
pub static STORM_CREST: PartDef = PartDef {
    point_bonus: 0.0,
    element: Some(Element::Lightning),
    ..shooter_e(
        "storm crest",
        3,
        shot_e("blast", (3, 6), 2, DamageType::Elemental, 5, 1, 6, Some(Inflict::new(Stun, 0, 1).with_chance(25))),
        &[ExtraEffect::OnUse(Inflict::new(Blinded, 3, 2))],
    )
};

/// Thunderbird: two taloned legs, great feathered wings on the torso and a
/// storm crest on the head.
pub fn thunderbird(ids: &mut IdGen) -> Body {
    let legs = [(&THUNDERBIRD_LEG, Some(&THUNDERBIRD_TALON)); 2];
    body_e(ids, &THUNDERBIRD_HEAD, &THUNDERBIRD_TORSO, &legs, &[(&GREAT_FEATHERED_WINGS, 1), (&STORM_CREST, 0)])
}
