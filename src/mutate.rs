//! Creature types and mutation (floors handoff, sections 4 and 8).
//!
//! Every floor generates its own creature types (`Kind`): a template
//! species plus whatever its mutation budget bought. Every copy of a
//! type is the same creature.
//!
//! How a budget is spent (`generate`):
//! - The template body is built, then the rest of the budget goes on
//!   random mutations until 20 tries in a row fail: a part swap, an added
//!   part, an element pick (elemental damage handoff, section 8: the
//!   first converts the root head to a rolled element, later ones one
//!   more part) or (only as the first change) a full conversion, each
//!   kind with equal weight.
//! - What is then left over (less than the cheapest part) buys starting
//!   acceptance.
//! - Points are the real body value, `Body::total_points`, which counts
//!   parts only. Starting acceptance is paid for from the budget but does
//!   not show in `Kind::points` (it is small change by design).

mod facts;
pub use facts::*;
mod work;
pub use work::*;
mod convert;
pub use convert::*;
mod naming;
pub use naming::*;
mod describe;
pub(crate) use describe::*;

use std::collections::HashSet;
use std::sync::{Mutex, OnceLock};

use crate::body::{self, Body, Category, ExtraEffect, IdGen, LimbPos, Part, PartDef, PartId};
use crate::creatures::mutation_extras;
use crate::creatures::points::body_points;
use crate::element::Element;
use crate::game::Species;
use crate::rng::Rng;
use crate::rules::MutationPool;
use crate::theme::Home;

/// The weight of "a head" when an added part's category is rolled for a
/// one-headed creature, against 1 each for a limb, an appendage and an
/// extra. GUESS (half weight: heads are cheap, and at equal weight most
/// creatures with ten or more points to spend came out two-headed). Lower
/// it to make extra heads rarer still.
pub const FIRST_HEAD_WEIGHT: f64 = 0.5;

/// Build a type from a template: the template's body, then the rest of
/// the budget spent on mutations (see the module notes). The total never
/// goes over the budget, unless the template alone already does.
pub fn generate(species: Species, role: Role, budget: f32, rng: &mut Rng) -> Kind {
    let mut ids = IdGen::default();
    let body = species.body(&mut ids);
    let points = facts().of(species).points;
    let may_convert = role != Role::Backfill;
    let mut work =
        Work { species, body, ids, history: History::default(), budget, points, acceptance: 0.0, may_convert };
    work.run(rng);
    finish(species, role, work.body, work.history)
}

/// The type for a finished body: its name, glyph, points and change list.
fn finish(species: Species, role: Role, proto: Body, history: History) -> Kind {
    let size = proto.size_class();
    let letter = species.name().split_whitespace().last().and_then(|w| w.chars().next()).unwrap_or('?');
    let glyph = if size >= 4 { letter.to_ascii_uppercase() } else { letter.to_ascii_lowercase() };
    let (name, changes) = describe(species, &proto, &history);
    let points = proto.total_points() + surcharge(&history);
    Kind { species, role, name, glyph, bold: size >= 5, points, proto, changes, history }
}

/// A type for a budget: a random template that fits it, mutated with the
/// rest. Only the loner may come out at intelligence tier 3: any other
/// type that does is rerolled (Chig). Extra heads add up, so this can
/// happen to any template (three smart heads, or one dragon head).
#[cfg(test)]
pub fn make_kind(role: Role, budget: f32, rng: &mut Rng) -> Kind {
    make_kind_with(role, budget, 1.0, role == Role::Loner, &[], Home::Anyone, rng)
}

/// Whether a type counts as tier 3: its heads add up to it, or its
/// template is a natural one, even if mutation left it under tier 3 (tier
/// 3 batch item 12).
pub fn is_smart(kind: &Kind) -> bool {
    kind.proto.intelligence_tier() >= 3 || natural_tier3(kind.species)
}

/// `make_kind` spending only `mutation_share` of what the budget leaves
/// over the template on mutation (0: the plain template, 1: all of it).
/// The template is picked against the whole budget either way. `smart`:
/// it may come out at tier 3 (floors 1 and 2 keep their loner under it
/// too, `floors::SMART_LONER_DEPTH`). `taken`: the letters (`Kind::letter`)
/// other types on the floor have, which it avoids; if `REROLLS` tries find
/// no free one, it shares. `home`: who the template is picked from, and
/// where nobody there has a free letter, `Home::wider`.
pub fn make_kind_with(
    role: Role,
    budget: f32,
    mutation_share: f32,
    smart: bool,
    taken: &[char],
    home: Home,
    rng: &mut Rng,
) -> Kind {
    let mut last = None;
    let mut shares = None;
    for _ in 0..REROLLS {
        let template = pick_template(budget, home, rng);
        let points = species_points(template);
        let spend = points + mutation_share.clamp(0.0, 1.0) * (budget - points).max(0.0);
        let kind = generate(template, role, spend, rng);
        if !smart && is_smart(&kind) {
            last = Some(kind);
        } else if taken.contains(&kind.letter()) {
            shares = Some(kind);
        } else {
            return kind;
        }
    }
    if let Some(kind) = shares {
        // One letter, one species (Chig) counts for more than the theme, but
        // not on a floor where only one group lives (Chig).
        return match home.wider() {
            Some(wider) => make_kind_with(role, budget, mutation_share, smart, taken, wider, rng),
            None => kind,
        };
    }
    // Nothing under tier 3 fits this budget: fall back to the last roll's
    // template unmutated if that is under tier 3, else the roll itself.
    let kind = last.expect("at least one roll");
    if natural_tier3(kind.species) {
        // The best species under the budget that is not a natural tier 3
        // (the cheapest if none is under it).
        let group = match home {
            Home::Only(group) | Home::Kin(_, group) => Some(group),
            Home::Anyone | Home::Half(..) => None,
        };
        let ok = || facts().species.iter().filter(|f| f.smart_tier < 3 && group.is_none_or(|g| f.species.group() == g));
        let pick = ok().filter(|f| f.points <= budget).max_by(|a, b| a.points.total_cmp(&b.points));
        let pick = pick.or_else(|| ok().min_by(|a, b| a.points.total_cmp(&b.points))).expect("species under tier 3");
        return Kind::plain(pick.species, role);
    }
    let plain = Kind::plain(kind.species, role);
    if plain.proto.intelligence_tier() < 3 {
        plain
    } else {
        kind
    }
}

/// Tries at a type under intelligence tier 3 and with a free letter before
/// giving up. GUESS.
pub const REROLLS: u32 = 50;

/// The guardian form of a type: the same creature mutated further until it
/// reaches `budget` (Chig). It keeps every part and all the acceptance it
/// has, so it is never converted here (a conversion replaces the body);
/// a type that already is a conversion goes on adding its donor's parts.
/// Its role becomes `Role::Guardian`.
pub fn mutate_further(kind: &Kind, budget: f32, rng: &mut Rng) -> Kind {
    let body = kind.proto.clone();
    let mut work = Work {
        species: kind.species,
        ids: IdGen::after(&body),
        points: body.total_points() + surcharge(&kind.history),
        acceptance: body.parts.iter().map(acceptance_cost).sum(),
        body,
        history: kind.history.clone(),
        budget,
        may_convert: kind.role != Role::Backfill,
    };
    // An unmutated type may still be fully converted as a guardian (the guardian
    // budget is how a rat ever affords a dragon's body); the conversion
    // rebuilds the body, so its starting acceptance starts again from
    // nothing (`Work::convert`). Without one it keeps its acceptance.
    work.run(rng);
    finish(kind.species, Role::Guardian, work.body, work.history)
}

/// A type under a name of its own whose template is a body put together
/// somewhere else, mutated up to `budget` but never into another creature's
/// body.
pub fn built_kind(species: Species, name: &'static str, body: Body, role: Role, budget: f32, rng: &mut Rng) -> Kind {
    // (A refill creature is never converted.)
    let made = finish(species, Role::Backfill, body, History::default());
    Kind { role, name, ..mutate_further(&made, budget, rng) }
}

/// A type mutated further up to `budget` that stays what it is on its floor.
/// One that grows into tier 3 is rolled again unless `smart`, and in the
/// end left as it was.
pub fn grown(kind: &Kind, budget: f32, smart: bool, rng: &mut Rng) -> Kind {
    for _ in 0..REROLLS {
        let more = mutate_further(kind, budget, rng);
        if smart || !is_smart(&more) {
            return Kind { role: kind.role, ..more };
        }
    }
    kind.clone()
}

#[cfg(test)]
mod tests;
