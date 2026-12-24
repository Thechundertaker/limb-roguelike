//! Point prices for elements (elemental damage handoff, section 9).
//! Starting values only: the later sim thread re-prices them
//! (elements-sim-notes.md).

use crate::body::PartDef;
use crate::element::Element;

/// Points per point of affinity (a part gives affinity equal to its
/// size). Was 0.25 (balance fixes 2026-12-19: element picks were too dear
/// for what they did). GUESS.
pub const PT_AFFINITY: f32 = 0.15;
/// Points per point of Lightning affinity. Was 0.5. GUESS.
pub const PT_LIGHTNING_AFFINITY: f32 = 0.25;
/// Points for a part whose attack or shot carries Lightning (strong
/// against everything). An attack's element costs nothing otherwise.
/// GUESS (handoff section 9).
pub const PT_LIGHTNING_ATTACK: f32 = 0.5;

/// What a part's element adds to its point value: its affinity (size x
/// `PT_AFFINITY`, or `PT_LIGHTNING_AFFINITY` for Lightning) plus
/// `PT_LIGHTNING_ATTACK` for a Lightning part with an attack or a shot.
/// Not rounded: a body rounds its element total once (`body_points`), so
/// size-1 parts don't each pay a 0.5 minimum. 0 for a neutral part.
pub fn pt_element_bonus(def: &PartDef) -> f32 {
    let Some(e) = def.element else { return 0.0 };
    let size = def.size.max(0) as f32;
    if e == Element::Lightning {
        let carries =
            def.attack_element() == Some(Element::Lightning) && (def.attack.is_some() || def.ranged.is_some());
        let attack = if carries { PT_LIGHTNING_ATTACK } else { 0.0 };
        size * PT_LIGHTNING_AFFINITY + attack
    } else {
        size * PT_AFFINITY
    }
}
