//! Dragons and serpents from the first fantastic batch (roster draft
//! 2026-12-15): drake, basilisk, naga, hydra and dragon. Builders and parts
//! shared with other groups stay in `creatures::fantastic`. Every stat is a
//! GUESS.

use crate::body::*;
use crate::creatures::parts::*;
use crate::creatures::FIRE_GLAND;
use crate::element::Element;
use LimbPos::Lower;

// ---- Drake: tier 3, size 3. A wingless little dragon that breathes fire. ----

pub static DRAKE_HEAD: PartDef =
    head("drake head", EXTRA_HEAD_SLOTS, 7, 2, 5.0, 10, hit("bite", 2, 4, 2, DamageType::Sharp));
pub static DRAKE_TORSO: PartDef = PartDef {
    armored: true,
    // Armour adds no points by stats alone. GUESS.
    point_bonus: 0.5,
    element: Some(Element::Fire),
    ..torso("drake scaly torso", 16, 3, TORSO_SLOTS, 25)
};
pub static DRAKE_LEG: PartDef = limb("drake leg", Lower, 6, 2, true, 1.0, (0.5, 16.0, 0.8));
pub static DRAKE_FOOT: PartDef = PartDef {
    name: "drake clawed foot",
    max_hp: 4,
    attack: hit("claw", 1, 2, 2, DamageType::Sharp),
    lower_eff: 0.15,
    ..BLANK
};

/// Drake: an armored torso and a fire gland (3 tiles, 3-6, every 4 turns).
/// 5-tile sim pass: bite 3-5 to 2-4, claws 1-3 to 1-2. GUESS.
pub fn drake(ids: &mut IdGen) -> Body {
    let legs = [(&DRAKE_LEG, Some(&DRAKE_FOOT), Lower); 4];
    assemble(ids, &DRAKE_HEAD, &DRAKE_TORSO, &legs, &[(&FIRE_GLAND, 0)])
}

/// Basilisk (roster batch 3, group D2): built in `serpents_d2`.
pub fn basilisk(ids: &mut IdGen) -> Body {
    crate::creatures::serpents_d2::basilisk_d2(ids)
}

/// Naga (roster batch 3, group D2): built in `serpents_d2`.
pub fn naga(ids: &mut IdGen) -> Body {
    crate::creatures::serpents_d2::naga_d2(ids)
}

/// Hydra (roster batch 3, group D2): built in `serpents_d2`.
pub fn hydra(ids: &mut IdGen) -> Body {
    crate::creatures::serpents_d2::hydra_d2(ids)
}

/// Dragon (roster batch 3, group D3): see `creatures::effects_d3`.
pub fn dragon(ids: &mut IdGen) -> Body {
    crate::creatures::dragon_d3(ids)
}
