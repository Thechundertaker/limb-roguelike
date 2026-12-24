//! Building bodies, and the random one a run starts with.

use super::*;

/// Build a body from (template, holder index, limb position) entries. The
/// first entry is the root.
pub(crate) fn build(ids: &mut IdGen, spec: &[(&'static PartDef, Option<usize>, LimbPos)]) -> Body {
    let mut body = Body::default();
    let mut made: Vec<PartId> = Vec::new();
    for (def, holder, pos) in spec {
        let part = Part::new(ids.next(), def, *pos);
        let holder = holder.map(|i| made[i]);
        made.push(body.add(part, holder));
    }
    body
}

use LimbPos::{Lower, Upper};

/// Starting point budget; a human is 10. GUESS from the design doc.
pub const START_BUDGET: f32 = 10.0;

/// A pseudo-random starting body for the player, built part by part from
/// the point budget (Chig, 2026-12-11), not from a template: it starts from
/// a head (the root), usually adds a torso hanging from it, and leans
/// towards limbs on the torso and appendages on limbs. Each part starts with
/// only the slots it keeps when loose (a limb its natural appendage slot,
/// a head or torso only natural extra slots), and every part the start buys
/// gets exactly one slot grown for it, of its own kind, so there are no
/// unused template slots. Slots only grow on heads, torsos and limbs, never
/// on hands, feet or other appendages. GUESS: random starts never include
/// extras (humans have none); they only come from creatures and acceptance.
pub fn random_start(ids: &mut IdGen, rng: &mut Rng) -> Body {
    let mut body = Body::default();
    let mut budget = START_BUDGET;
    let bare = |ids: &mut IdGen, def: &'static PartDef, pos| Part::new(ids.next(), def, pos).loose();
    let head = body.add(bare(ids, &HUMAN_HEAD, Lower), None);
    budget -= HUMAN_HEAD.point_value();
    let mut core = head;
    if rng.percent(85) {
        core = body.add(bare(ids, &HUMAN_TORSO, Lower), Some(head));
        budget -= HUMAN_TORSO.point_value();
    }
    // Parts that may grow a starting slot: heads, torsos and limbs.
    let can_hold = |b: &Body| -> Vec<PartId> {
        b.parts
            .iter()
            .filter(|p| matches!(p.category(), Category::Head | Category::Structural | Category::Limb))
            .map(|p| p.id)
            .collect()
    };
    let pick = |rng: &mut Rng, ids: &[PartId]| ids[rng.index(ids.len())];
    // Point values are multiples of 0.5, so this subtraction is exact.
    while budget > 0.0 {
        if rng.percent(40) {
            // A limb, usually on the torso (or the head with no torso).
            let holder = if rng.percent(70) { core } else { pick(rng, &can_hold(&body)) };
            // Arms usually go in upper slots and legs in lower ones, but not
            // always: a start may have an arm working as a leg.
            let is_leg = rng.percent(50);
            let natural = rng.percent(85);
            let def = if is_leg { &HUMAN_LEG } else { &HUMAN_ARM };
            let pos = match (is_leg, natural) {
                (true, true) | (false, false) => Lower,
                _ => Upper,
            };
            body.add(bare(ids, def, pos), Some(holder));
            budget -= def.point_value();
        } else {
            // An appendage, usually in a limb's free natural slot.
            let open_limbs: Vec<PartId> = body
                .parts
                .iter()
                .filter(|p| p.category() == Category::Limb && p.free_slot(Category::Appendage).is_some())
                .map(|p| p.id)
                .collect();
            let holder = if !open_limbs.is_empty() && rng.percent(85) {
                pick(rng, &open_limbs)
            } else {
                pick(rng, &can_hold(&body))
            };
            let on_lower = body.part(holder).is_some_and(|p| p.category() == Category::Limb && p.pos == Lower);
            let foot = if on_lower { rng.percent(75) } else { rng.percent(25) };
            let def = if foot { &HUMAN_FOOT } else { &HUMAN_HAND };
            body.add(bare(ids, def, Lower), Some(holder));
            budget -= def.point_value();
        }
    }
    body
}
