//! Turning a body to an element.

use super::*;

/// One element pick on a body, as mutation makes it, with `left` points
/// to spend: the body and history after it, and whether it did anything.
/// For tests.
#[cfg(test)]
pub(crate) fn pick_element_once(
    species: Species,
    body: Body,
    history: History,
    left: f32,
    rng: &mut Rng,
) -> (Body, History, bool) {
    let points = body.total_points();
    let acceptance = body.parts.iter().map(acceptance_cost).sum::<f32>();
    let mut work = Work {
        species,
        ids: IdGen::after(&body),
        budget: points + acceptance + left,
        points,
        acceptance,
        body,
        history,
        may_convert: true,
    };
    let done = work.element_pick(rng);
    debug_assert_eq!(work.points, work.body.total_points());
    (work.body, work.history, done)
}

/// The type for a body made by hand (name, points, change list). For
/// tests.
#[cfg(test)]
pub(crate) fn finish_handmade_kind(species: Species, body: Body, history: History) -> Kind {
    finish(species, Role::Low, body, history)
}

/// The template body `template` (its heads) on the donor's body: the
/// heads are raised to the size of the donor's own root head, so they
/// suit the new torso.
pub(super) fn converted_body(template: &Body, donor: Species) -> (Body, IdGen) {
    let mine: Vec<&'static PartDef> = heads(template).map(|p| p.def).collect();
    let mut ids = IdGen::default();
    let mut body = donor.body(&mut ids);
    let theirs: Vec<(PartId, i32)> = heads(&body).map(|p| (p.id, p.def.size)).collect();
    let size = theirs[0].1;
    let raised = |def: &'static PartDef| body::resized(def, def.size.max(size));
    // The template keeps exactly its own heads: the root head takes
    // the donor's root, further heads take the donor's further heads
    // (or grow on the torso), and donor heads left over are dropped.
    for (i, (id, _)) in theirs.iter().enumerate() {
        match mine.get(i) {
            Some(def) => body.replace_def(*id, raised(def)),
            None => {
                body.sever(*id);
            }
        }
    }
    let torso = body.parts.iter().find(|p| p.category() == Category::Structural).map_or(body.parts[0].id, |p| p.id);
    for def in mine.iter().skip(theirs.len()) {
        body.add(Part::grown(ids.next(), raised(def)), Some(torso));
    }
    (body, ids)
}

/// Points a full conversion of `species` (its plain template) to `donor`
/// adds: the converted body's points less the template's (balance fixes
/// 2026-12-19: built then priced, so raised elemental heads and heads
/// that lose their extras are priced right). Cached per pair.
pub(super) fn conversion_cost(species: Species, donor: Species) -> f32 {
    static CACHE: OnceLock<Mutex<std::collections::HashMap<(usize, usize), f32>>> = OnceLock::new();
    let cache = CACHE.get_or_init(|| Mutex::new(std::collections::HashMap::new()));
    if let Some(c) = cache.lock().unwrap_or_else(|e| e.into_inner()).get(&(species as usize, donor as usize)) {
        return *c;
    }
    let template = species.body(&mut IdGen::default());
    let cost = converted_body(&template, donor).0.total_points() - template.total_points();
    cache.lock().unwrap_or_else(|e| e.into_inner()).insert((species as usize, donor as usize), cost);
    cost
}

/// Points charged on top of a full conversion's cost, and counted in the
/// type's points (Chig 2026-12-19: conversions were slightly cheap for
/// what they bought). GUESS.
pub const CONVERSION_SURCHARGE: f32 = 0.5;

/// The surcharge a type with this history paid: `CONVERSION_SURCHARGE` if
/// it is a full conversion.
pub fn surcharge(history: &History) -> f32 {
    if history.donor.is_some() {
        CONVERSION_SURCHARGE
    } else {
        0.0
    }
}

/// `part_convertible` for tests: may element pick make part `id` of
/// `body`, as `def`, of element `e`?
#[cfg(test)]
pub(crate) fn test_convertible(body: &Body, id: PartId, def: &'static PartDef, e: Element) -> bool {
    part_convertible(body, id, def, Some(e))
}

/// The element a first pick rolls. For tests.
#[cfg(test)]
pub(crate) fn roll_first_element(rng: &mut Rng) -> Element {
    roll_element(rng)
}

/// Lightning's share of element picks, in percent (handoff section 8:
/// 1 in 20); the five cycle elements share the rest equally. GUESS.
pub const LIGHTNING_PICK_PERCENT: usize = 5;

/// The element a creature's first element pick chooses: Lightning
/// `LIGHTNING_PICK_PERCENT` of the time, else one of the five. One roll.
pub(super) fn roll_element(rng: &mut Rng) -> Element {
    let r = rng.index(100);
    if r < LIGHTNING_PICK_PERCENT {
        Element::Lightning
    } else {
        Element::FIVE[(r - LIGHTNING_PICK_PERCENT) * 5 / (100 - LIGHTNING_PICK_PERCENT)]
    }
}

/// Whether element pick may make the part `id` of `body`, as `def`, of
/// element `e` (or of some element when `e` is None). Never a part that
/// already has `e`, never a Lightning part to another element (it would
/// lose points, and a guardian never loses value), never a part that puts on
/// a status of another element (a fire gland's Burning stays a Fire
/// part's), and never a head whose bite a child extra lends an element
/// or an elemental status to (the head's own element would take over the
/// bite: `attack_element_of`).
pub(super) fn part_convertible(body: &Body, id: PartId, def: &'static PartDef, e: Option<Element>) -> bool {
    let Some(want) = e else { return Element::ALL.into_iter().any(|e| part_convertible(body, id, def, Some(e))) };
    match def.element {
        Some(have) if have == want => return false,
        Some(Element::Lightning) => return false,
        _ => {}
    }
    if inflicted_kinds(def).any(|k| k.element().is_some_and(|x| x != want)) {
        return false;
    }
    if clears_own_status(body, want) {
        return false;
    }
    def.category != Category::Head
        || !body.children(id).into_iter().filter_map(|c| body.part(c)).any(|c| lends_element_to_bite(c.def))
}

/// Whether element `want` would clear a status `body` puts on others
/// (the element that beats it: Earth on a Freezing body, Water on a
/// Burning one): its own hits would wash out its own status. Counts every
/// part's inflicts and the status its elemental attack may put on
/// (`element_hit_status`).
pub(super) fn clears_own_status(body: &Body, want: Element) -> bool {
    let Some(beaten) = want.beats() else { return false };
    body.parts.iter().any(|p| {
        inflicted_kinds(p.def).any(|k| k.element() == Some(beaten))
            || (p.def.attack_element() == Some(beaten) && (p.def.attack.is_some() || p.def.ranged.is_some()))
    })
}

/// Whether an extra lends the bite of the head it grows on an element or
/// an elemental status (`attack_element_of`: a `BiteInflict`, or a
/// `StrikeInflict` on an extra with no attack of its own).
pub(super) fn lends_element_to_bite(def: &'static PartDef) -> bool {
    if def.category != Category::Extra {
        return false;
    }
    let lent: Vec<crate::status::Inflict> = def
        .extra
        .iter()
        .filter_map(|x| match x {
            ExtraEffect::BiteInflict(i) => Some(*i),
            ExtraEffect::StrikeInflict(i) if def.attack.is_none() => Some(*i),
            _ => None,
        })
        .collect();
    !lent.is_empty() && (def.attack_element().is_some() || lent.iter().any(|i| i.element().is_some()))
}

/// The kinds of status a part puts on others or itself: its shot's and
/// every extra effect's.
pub(super) fn inflicted_kinds(def: &'static PartDef) -> impl Iterator<Item = crate::status::StatusKind> {
    let shot = def.ranged.as_ref().and_then(|r| r.inflict);
    let extras = def.extra.iter().filter_map(|x| match x {
        ExtraEffect::Aura(_, i)
        | ExtraEffect::OnBitten(i)
        | ExtraEffect::OnStruck(i)
        | ExtraEffect::BiteInflict(i)
        | ExtraEffect::Burst(_, _, i)
        | ExtraEffect::ScreamWhenHit(i)
        | ExtraEffect::StrikeInflict(i)
        | ExtraEffect::ChargeInflict(i)
        | ExtraEffect::OnUse(i) => Some(*i),
        _ => None,
    });
    shot.into_iter().chain(extras).map(|i| i.kind)
}
