//! Names of elemental and grown kinds.

use super::*;

/// A species name without its size word: "giant stag beetle" is "stag
/// beetle" in front of another name.
pub(super) fn short_name(species: Species) -> &'static str {
    let name = species.name();
    name.strip_prefix("giant ").or_else(|| name.strip_prefix("small ")).unwrap_or(name)
}

/// Whether the first word of `name` is `word`.
pub(super) fn starts_with_word(name: &str, word: &str) -> bool {
    name.split(' ').next() == Some(word)
}

/// The name of `own` on the body of `donor`: "dragon rat". A word that ends
/// the one and starts the other is said once: a bone giant's giant ant is a
/// "bone giant ant". Where that would leave nothing of the donor, its body is
/// named: "vampire-bodied vampire bat".
pub(super) fn donor_name(donor: &str, own: &str) -> String {
    let (first, rest) = own.split_once(' ').unwrap_or((own, ""));
    if donor.rsplit(' ').next() != Some(first) {
        return format!("{donor} {own}");
    }
    if donor == first {
        return format!("{donor}-bodied {own}");
    }
    format!("{donor} {rest}").trim_end().to_string()
}

/// The plural of a part name: "rat legs", "crab claws", "human feet".
pub(super) fn plural(name: &str) -> String {
    let (front, last) = name.rsplit_once(' ').map_or(("", name), |(a, b)| (a, b));
    let last = match last {
        "foot" => "feet".to_string(),
        "hoof" => "hooves".to_string(),
        w if w.ends_with('s') || w.ends_with("ae") || w.ends_with('i') => w.to_string(),
        w if w.ends_with("ch") => format!("{w}es"),
        w => format!("{w}s"),
    };
    if front.is_empty() {
        last
    } else {
        format!("{front} {last}")
    }
}

/// Element words that can stand in a species name, and the element each
/// one is ("stone golem" is an earth creature).
pub(super) const ELEMENT_WORDS: [(&str, Element); 9] = [
    ("fire", Element::Fire),
    ("water", Element::Water),
    ("wood", Element::Wood),
    ("metal", Element::Metal),
    ("iron", Element::Metal),
    ("earth", Element::Earth),
    ("stone", Element::Earth),
    ("rock", Element::Earth),
    ("lightning", Element::Lightning),
];

/// `name` with its first element word swapped for `e`'s ("giant fire ant"
/// to "giant water ant"; "stone golem" stays itself for earth). None if
/// the name holds no element word.
pub(super) fn swap_element_word(name: &str, e: Element) -> Option<String> {
    let words: Vec<&str> = name.split(' ').collect();
    let (at, was) = words
        .iter()
        .enumerate()
        .find_map(|(i, w)| ELEMENT_WORDS.iter().find(|(x, _)| x == w).map(|(_, el)| (i, *el)))?;
    if was == e {
        return Some(name.to_string());
    }
    let mut out: Vec<&str> = words.clone();
    // Creature batch 3: a golem swaps to "stone" and "iron", not "earth"
    // and "metal" (`element_word_for`).
    out[at] = element_word_for(name, e);
    Some(out.join(" "))
}

// ---- Creature batch 3: species that pick their element when generated ----

/// The species that pick an element when generated (Chig 2026-12-20: the
/// golem, elemental and jotun families folded into one species each),
/// found by name so the roster rows light this up when they are added.
pub const RANDOM_ELEMENT_NAMES: [&str; 3] = ["golem", "elemental", "jotun"];

/// Whether a species name is one of `RANDOM_ELEMENT_NAMES`.
pub fn is_random_element_name(name: &str) -> bool {
    RANDOM_ELEMENT_NAMES.contains(&name)
}

/// Whether the species picks its element when generated
/// (`RANDOM_ELEMENT_NAMES`).
pub fn picks_random_element(species: Species) -> bool {
    is_random_element_name(species.name())
}

/// The word for element `e` in front of (or inside) the name `name`: a
/// golem is a "stone golem" for earth and an "iron golem" for metal; every
/// other name takes the plain element word ("earth elemental").
pub fn element_word_for(name: &str, e: Element) -> &'static str {
    match (name.rsplit(' ').next(), e) {
        (Some("golem"), Element::Earth) => "stone",
        (Some("golem"), Element::Metal) => "iron",
        _ => e.name(),
    }
}

/// A plain species name with element `e`: its element word swapped
/// (`swap_element_word`), else the element word in front ("golem" to
/// "stone golem", "elemental" to "fire elemental"). For tests: a type's
/// name comes from `describe`, which does the same.
#[cfg(test)]
pub fn elemental_species_name(name: &str, e: Element) -> String {
    swap_element_word(name, e).unwrap_or_else(|| format!("{} {name}", element_word_for(name, e)))
}

/// Convert every part of `body` that element pick may make `e`
/// (`part_convertible`) to `e`, for free. Returns the converted parts with
/// what each one was.
pub fn convert_whole_body(body: &mut Body, e: Element) -> Vec<(PartId, &'static PartDef)> {
    let mut out = Vec::new();
    let ids: Vec<PartId> = body.parts.iter().map(|p| p.id).collect();
    for id in ids {
        let Some(from) = body.part(id).map(|p| p.def) else { continue };
        if part_convertible(body, id, from, Some(e)) {
            body.replace_def(id, body::elemented(from, e));
            out.push((id, from));
        }
    }
    out
}

/// Turn a living body to `e`: every part keeps its HP and what grows on it.
/// Left as they are: alien parts, boss minds, seals, parts that put on a
/// status of another element (a fire gland's Burning) and heads whose bite
/// gets its element from something on them.
pub fn turn_body(body: &mut Body, e: Element) {
    let turns = |p: &Part| {
        let other_status = inflicted_kinds(p.def).any(|k| k.element().is_some_and(|x| x != e));
        let lent_bite = p.category() == Category::Head
            && body.children(p.id).into_iter().filter_map(|c| body.part(c)).any(|c| lends_element_to_bite(c.def));
        !p.is_alien() && !p.is_seal() && !p.has_extra(ExtraEffect::BossMind) && !other_status && !lent_bite
    };
    let ids: Vec<PartId> = body.parts.iter().filter(|p| turns(p)).map(|p| p.id).collect();
    for p in body.parts.iter_mut().filter(|p| ids.contains(&p.id)) {
        p.def = body::elemented(p.def, e);
    }
}

/// A random-element species' body as generated (`picks_random_element`):
/// the type's body `proto` (with `history`) converted to its element, the
/// one mutation already chose or else a fresh roll (Lightning
/// `LIGHTNING_PICK_PERCENT`, the five others equal), every part it can
/// take, for free. Returns the body, its name ("stone golem", "winged
/// fire elemental") and the points the element added. None for any other
/// species (no roll is made).
pub fn random_element_kind(
    species: Species,
    proto: &Body,
    history: &History,
    rng: &mut Rng,
) -> Option<(Body, &'static str, f32)> {
    if !picks_random_element(species) {
        return None;
    }
    let e = history.element.unwrap_or_else(|| roll_element(rng));
    Some(kind_of_element(species, proto, history, e))
}

/// Roll the element of a type that picks one now rather than at each spawn
/// (`random_element_kind` keeps it), so it can be told beforehand.
pub fn settle_element(kind: &mut Kind, rng: &mut Rng) {
    if picks_random_element(kind.species) && kind.history.element.is_none() {
        kind.history.element = Some(roll_element(rng));
    }
}

/// `random_element_kind` with the element given, for any species.
pub fn kind_of_element(species: Species, proto: &Body, history: &History, e: Element) -> (Body, &'static str, f32) {
    let mut body = proto.clone();
    let mut h = history.clone();
    for (id, from) in convert_whole_body(&mut body, e) {
        if !h.elemented.iter().any(|(p, _)| *p == id) {
            h.elemented.push((id, from));
        }
    }
    h.element = Some(e);
    let name = describe(species, &body, &h).0;
    let added = body.total_points() - proto.total_points();
    (body, name, added)
}
