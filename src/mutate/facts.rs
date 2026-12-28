//! What mutation knows about every species and part, and its picks.

use super::*;

/// What a creature type is on its floor.
#[derive(Clone, Copy, Debug, PartialEq, Eq, serde::Serialize, serde::Deserialize)]
pub enum Role {
    /// One of the three types on the low budget.
    Low,
    /// One of the two types on the medium budget.
    Medium,
    /// The one always-aggressive type that spawns once, alone.
    Loner,
    /// The stairs room's sealed encounter. Called "boss" before 0.7.0, in
    /// saves too.
    #[serde(alias = "Boss")]
    Guardian,
    /// The weak type that refills cleared rooms.
    Backfill,
    /// A vault's guard, a type of its own.
    Guard,
    /// The boss of a boss floor (`game::boss_floor`). Not called `Boss`:
    /// that is a guardian in older saves.
    FloorBoss,
    /// One in chains in a Prison (`game::prison`), of a type of its own.
    Prisoner,
}

impl Role {
    /// One of the floor's six main types (or the guardian made from one), or a
    /// vault's guard: all but the backfill and prisoners.
    pub fn is_main(self) -> bool {
        !matches!(self, Role::Backfill | Role::Prisoner)
    }
}

/// What mutation did to a type's body, kept so the guardian form can be
/// mutated further and the name and change list worked out again.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct History {
    /// A full conversion: the species every non-head part came from.
    pub donor: Option<Species>,
    /// Parts mutation added (ids in `Kind::proto`).
    pub added: Vec<PartId>,
    /// Parts mutation swapped, with the kind of part each one was in the
    /// template.
    #[serde(with = "crate::save::by_name")]
    pub swapped: Vec<(PartId, &'static PartDef)>,
    /// The element "element pick" chose for the creature (elemental
    /// damage handoff, section 8), so the name ("fire rat") and the guardian
    /// keep it.
    pub element: Option<Element>,
    /// Parts element pick converted to `element`, root head first, with
    /// the part each one was before.
    #[serde(with = "crate::save::by_name")]
    pub elemented: Vec<(PartId, &'static PartDef)>,
}

impl History {
    /// Mutation changed nothing: no conversion, no added, swapped or
    /// elemented part.
    pub fn is_empty(&self) -> bool {
        self.donor.is_none() && self.added.is_empty() && self.swapped.is_empty() && self.elemented.is_empty()
    }
}

/// A generated creature type.
#[derive(Clone, Debug, serde::Serialize, serde::Deserialize)]
pub struct Kind {
    /// The template species: its heads, glyph letter, temperament and
    /// special behaviour.
    pub species: Species,
    pub role: Role,
    /// "rat", "two-headed rat", "dragon rat" (`intern`ed).
    #[serde(with = "crate::save::by_name")]
    pub name: crate::names::Name,
    /// The template's letter, a capital for size class 4 or more.
    pub glyph: char,
    /// Size class 5: drawn bold.
    pub bold: bool,
    /// The body every copy starts with (`Kind::body` copies it).
    pub proto: Body,
    /// The real point value of that body, plus `CONVERSION_SURCHARGE`
    /// for a full conversion.
    pub points: f32,
    /// What mutation changed, biggest change first, for the hover panel
    /// and the bestiary ("dragon torso, legs and wings", "+1 rat head").
    /// Empty for an unmutated creature.
    pub changes: Vec<String>,
    /// How the body came to differ from the template.
    pub history: History,
}

impl Kind {
    /// The unmutated species as a type.
    pub fn plain(species: Species, role: Role) -> Kind {
        finish(species, role, species.body(&mut IdGen::default()), History::default())
    }

    /// Its glyph's letter, whatever its size made of it: 'S' and 's' are
    /// the same letter.
    pub fn letter(&self) -> char {
        self.glyph.to_ascii_lowercase()
    }

    /// A fresh copy of the type's body.
    pub fn body(&self, ids: &mut IdGen) -> Body {
        self.proto.reissued(ids)
    }
}

/// Every name `intern` has stored.
pub(super) static NAMES: Mutex<Option<HashSet<&'static str>>> = Mutex::new(None);

/// Keep a generated name for the rest of the program (creature names are
/// `&'static str` everywhere). The same name is only stored once.
pub fn intern(name: &str) -> &'static str {
    let mut names = NAMES.lock().unwrap_or_else(|e| e.into_inner());
    let set = names.get_or_insert_with(HashSet::new);
    if let Some(n) = set.get(name) {
        return n;
    }
    let leaked: &'static str = Box::leak(name.to_string().into_boxed_str());
    set.insert(leaked);
    leaked
}

// ---- Catalogue facts, worked out once ----

/// A catalogue part and its point value.
pub(crate) type Entry = (&'static PartDef, f32);

/// What mutation needs to know about a species, so no body is rebuilt to
/// ask.
pub(super) struct SpeciesFacts {
    pub(super) species: Species,
    pub(super) points: f32,
    pub(super) heads: usize,
    pub(super) tier: u32,
    /// Its own intelligence tier, unmutated (tier 3 batch item 12).
    pub(super) smart_tier: u32,
    /// What it can cross, unmutated.
    pub(super) moves: crate::map::Moves,
    /// It has fire affinity, unmutated.
    pub(super) fiery: bool,
    /// Its body carries a tier 3 species' rule (`species_rule_extra`):
    /// never a conversion donor.
    pub(super) has_rule: bool,
    /// The kinds of limb, appendage and extra it has, for the parts a
    /// converted creature may add. Each sorted by point value.
    pub(super) limbs: [Vec<Entry>; 2],
    pub(super) appendages: [Vec<Entry>; 2],
    pub(super) extras: Vec<Entry>,
    /// What a conversion to this species is listed as: "dragon scaly
    /// torso, legs, fire gland and leather wings".
    pub(super) conversion: String,
}

pub(super) struct Facts {
    /// In `Species::ALL` order.
    pub(super) species: Vec<SpeciesFacts>,
    /// The catalogue by category, each list sorted by point value. Limbs
    /// and appendages are split by natural slot (upper, lower).
    pub(super) heads: Vec<Entry>,
    pub(super) structurals: Vec<Entry>,
    pub(super) limbs: [Vec<Entry>; 2],
    pub(super) appendages: [Vec<Entry>; 2],
    /// Catalogue extras that some species has (or had): the normal pool.
    pub(super) extras: Vec<Entry>,
    /// The mutation-only extras (`creatures::mutation_extras`), rolled at
    /// `MUTATION_ONLY_EXTRA_WEIGHT` each. No species carries them, so a
    /// converted creature (which only adds its donor's kinds) never gets
    /// one.
    pub(super) mutation_extras: Vec<Entry>,
    /// Every catalogue part by address: its points and the first species
    /// that has it. Sorted by address.
    pub(super) defs: Vec<(usize, f32, Option<Species>)>,
}

pub(super) fn addr(def: &'static PartDef) -> usize {
    def as *const PartDef as usize
}

pub(super) fn pos_index(pos: LimbPos) -> usize {
    match pos {
        LimbPos::Upper => 0,
        LimbPos::Lower => 1,
    }
}

/// The parts of `defs` in a category (and natural slot, if given) with
/// their point values, sorted by points.
pub(super) fn priced_parts(defs: &[&'static PartDef], c: Category, pos: Option<LimbPos>) -> Vec<Entry> {
    let mut v: Vec<Entry> = defs
        .iter()
        .filter(|d| d.category == c && pos.is_none_or(|p| d.natural == p))
        .map(|d| (*d, d.point_value()))
        .collect();
    // Stable, so ties stay in catalogue order.
    v.sort_by(|a, b| a.1.total_cmp(&b.1));
    v
}

/// `priced_parts` split by natural slot: (upper, lower).
pub(super) fn by_slot(defs: &[&'static PartDef], c: Category) -> [Vec<Entry>; 2] {
    [priced_parts(defs, c, Some(LimbPos::Upper)), priced_parts(defs, c, Some(LimbPos::Lower))]
}

pub(super) fn heads(body: &Body) -> impl Iterator<Item = &Part> {
    body.parts.iter().filter(|p| p.category() == Category::Head)
}

pub(super) fn facts() -> &'static Facts {
    static FACTS: OnceLock<Facts> = OnceLock::new();
    FACTS.get_or_init(|| {
        let all = body::ALL_PARTS;
        let mut defs: Vec<(usize, f32, Option<Species>)> =
            all.iter().map(|d| (addr(d), d.point_value(), None)).collect();
        defs.sort_by_key(|e| e.0);
        let mut species = Vec::new();
        for s in Species::ALL {
            let b = s.body(&mut IdGen::default());
            let mut uniq: Vec<&'static PartDef> = Vec::new();
            for p in &b.parts {
                if !uniq.iter().any(|d| std::ptr::eq(*d, p.def)) {
                    uniq.push(p.def);
                }
                if let Ok(i) = defs.binary_search_by_key(&addr(p.def), |e| e.0) {
                    defs[i].2.get_or_insert(s);
                }
            }
            species.push(SpeciesFacts {
                species: s,
                points: b.total_points(),
                heads: heads(&b).count(),
                tier: s.tier(),
                smart_tier: b.intelligence_tier(),
                moves: b.moves(),
                fiery: b.net_affinity().get(crate::element::Element::Fire) > 0.0,
                has_rule: uniq.iter().any(|d| species_rule_extra(d) || keeps_part_out(d)),
                limbs: by_slot(&uniq, Category::Limb),
                appendages: by_slot(&uniq, Category::Appendage),
                extras: priced_parts(&uniq, Category::Extra, None),
                conversion: conversion_text(s, &uniq),
            });
        }
        // Creature batch 3: parts with a rule kept out of mutation
        // (`keeps_part_out`) are in no pool.
        let pool: Vec<&'static PartDef> = all.iter().copied().filter(|d| !keeps_part_out(d)).collect();
        let all = &pool[..];
        let mut extras = priced_parts(all, Category::Extra, None);
        // A tier 3 species' own rule (stitching, head-taking,
        // shapeshifting) belongs to that species: never in the shared
        // pool mutation adds or swaps from (tier 3 batch item 12).
        extras.retain(|(d, _)| !mutation_extras::is_mutation_only(d) && !species_rule_extra(d));
        // Creature batch 3: extras with a new batch 3 rule leave the normal
        // pool for the rare one (`MUTATION_ONLY_EXTRA_WEIGHT`).
        let (b3_rare, extras): (Vec<Entry>, Vec<Entry>) = extras.into_iter().partition(|(d, _)| is_rare_rule_extra(d));
        let mut mutation_extras = priced_parts(mutation_extras::MUTATION_ONLY_EXTRAS, Category::Extra, None);
        mutation_extras.extend(b3_rare);
        mutation_extras.sort_by(|a, b| a.1.total_cmp(&b.1));
        Facts {
            species,
            heads: priced_parts(all, Category::Head, None),
            structurals: priced_parts(all, Category::Structural, None),
            limbs: by_slot(all, Category::Limb),
            appendages: by_slot(all, Category::Appendage),
            extras,
            mutation_extras,
            defs,
        }
    })
}

/// Whether a part carries a tier 3 species' rule (the lich's stitching
/// kit, the dullahan's neck stump, the rakshasa's skin).
pub(super) fn species_rule_extra(d: &PartDef) -> bool {
    has_pool(d, MutationPool::SpeciesRule)
}

/// Whether a part carries a rule in this mutation pool (`ExtraEffect::facts`).
pub(super) fn has_pool(d: &PartDef, pool: MutationPool) -> bool {
    d.extra.iter().any(|e| e.facts().pool == pool)
}

/// Creature batch 3: whether a part carries a rule that mutation rolls at
/// the rare weight like the mutation-only extras (and none kept out).
pub(crate) fn is_rare_rule_extra(d: &PartDef) -> bool {
    has_pool(d, MutationPool::Rare) && !keeps_part_out(d)
}

/// Creature batch 3: whether a part carries a rule kept out of mutation:
/// never added, swapped in or rolled, and its species is never a
/// conversion donor.
pub(crate) fn keeps_part_out(d: &PartDef) -> bool {
    has_pool(d, MutationPool::KeptOut)
}

impl Facts {
    pub(super) fn of(&self, species: Species) -> &SpeciesFacts {
        let i = Species::ALL.iter().position(|s| *s == species).expect("every species is in Species::ALL");
        &self.species[i]
    }

    /// A catalogue part's entry in `defs`.
    pub(super) fn def(&self, def: &'static PartDef) -> Option<&(usize, f32, Option<Species>)> {
        self.defs.binary_search_by_key(&addr(def), |e| e.0).ok().map(|i| &self.defs[i])
    }

    /// A part's point value, without working it out again for catalogue
    /// parts.
    pub(super) fn points(&self, def: &'static PartDef) -> f32 {
        self.def(def).map_or_else(|| def.point_value(), |e| e.1)
    }

    /// The first species that has this part.
    pub(super) fn owner(&self, def: &'static PartDef) -> Option<Species> {
        self.def(def).and_then(|e| e.2)
    }
}

/// The two extras pools mutation rolls from: (catalogue extras,
/// mutation-only extras). For tests.
#[cfg(test)]
pub(crate) fn extra_pools() -> (&'static [Entry], &'static [Entry]) {
    let f = facts();
    (&f.extras, &f.mutation_extras)
}

/// The extras a creature converted to this species may add. For tests.
#[cfg(test)]
pub(crate) fn donor_extras(species: Species) -> Vec<&'static PartDef> {
    facts().of(species).extras.iter().map(|e| e.0).collect()
}

/// The first species that has a catalogue part.
pub fn part_owner(def: &'static PartDef) -> Option<Species> {
    facts().owner(def)
}

/// Whether a name is one `intern` has stored: a generated type's name.
pub fn is_interned(name: &str) -> bool {
    NAMES.lock().unwrap_or_else(|e| e.into_inner()).as_ref().is_some_and(|set| set.contains(name))
}

/// Whether a species is born at intelligence tier 3 (the dragon and the
/// tier 3 batch): it may only be the floor's loner (tier 3 batch item 12).
pub fn natural_tier3(species: Species) -> bool {
    facts().of(species).smart_tier >= 3
}

/// The point value of an unmutated species.
pub fn species_points(species: Species) -> f32 {
    facts().of(species).points
}

/// A random template for a budget: any species worth 30% to 100% of it
/// (Chig) that `home` takes; on deep floors, where that is more than any is
/// worth, any near the strongest. If none fits, the closest one below
/// (GUESS), or the cheapest species if even that is over budget. A `Home::Half`
/// picks from its two groups, the ones at home in its terrain more often,
/// and among everyone if none of them fits; a `Home::Kin` likewise falls
/// back on its wider group.
pub fn pick_template(budget: f32, home: Home, rng: &mut Rng) -> Species {
    // Brood young (spiderlings, hatchlings) only come from a parent.
    let mut all: Vec<&SpeciesFacts> =
        facts().species.iter().filter(|f| !crate::creatures::young::is_young(f.species)).collect();
    if let Home::Only(group) = home {
        all.retain(|f| f.species.group() == group);
    }
    let strongest = all.iter().map(|f| f.points).fold(0.0, f32::max);
    let least = (TEMPLATE_MIN_SHARE * budget).min(DEEP_MIN_SHARE * strongest);
    let fits = |f: &&&SpeciesFacts| f.points >= least && f.points <= budget;
    let some = match home {
        Home::Anyone | Home::Only(_) => Vec::new(),
        Home::Half(groups, at_home) => all
            .iter()
            .filter(fits)
            .filter(|f| groups.contains(&f.species.group()))
            .flat_map(|f| std::iter::repeat_n(f.species, at_home.map_or(1, |h| h.weight(f.moves, f.fiery))))
            .collect(),
        Home::Kin(kin, group) => {
            let some = all.iter().filter(fits).filter(|f| kin.has(f.species)).map(|f| f.species).collect();
            all.retain(|f| f.species.group() == group);
            some
        }
    };
    if !some.is_empty() {
        return some[rng.index(some.len())];
    }
    let n = all.iter().filter(fits).count();
    if n > 0 {
        return all.iter().filter(fits).nth(rng.index(n)).expect("counted").species;
    }
    let below = all.iter().filter(|f| f.points <= budget).max_by(|a, b| a.points.total_cmp(&b.points));
    let cheapest = all.iter().min_by(|a, b| a.points.total_cmp(&b.points));
    below.or(cheapest).map(|f| f.species).expect("there are species")
}

/// A template is worth at least this share of its type's budget (Chig).
pub const TEMPLATE_MIN_SHARE: f32 = 0.3;
/// Where the budget is too big for that, this share of the strongest species'
/// worth is enough: one species would be all there is otherwise. GUESS.
const DEEP_MIN_SHARE: f32 = 0.75;

// ---- Mutation ----

/// Mutation stops after this many tries in a row found nothing that fits
/// (floors handoff, section 8). GUESS.
pub const MAX_FAILED_TRIES: u32 = 20;
/// A smaller remainder cannot buy a swap or a part: every part that
/// costs anything costs at least this (`PartDef::point_value` rounds to
/// 0.5). The only parts worth less are the extras that are nothing but a
/// rule for creatures (a stitching kit), worth 0.
pub(super) const CHEAPEST_CHANGE: f32 = 0.5;
/// Each head after the first multiplies the chance of rolling another
/// head by this (Chig: 12 heads is about 1 in 2,000, which is 0.5^11).
pub const HEAD_HALVING: f64 = 0.5;
/// An added head is the creature's own kind of head this often, in
/// percent, so a "two-headed rat" usually has two rat heads; otherwise it
/// is any head in the catalogue. GUESS.
pub const OWN_HEAD_CHANCE: i32 = 50;
/// Starting acceptance is bought in steps of this much. GUESS.
pub const ACCEPTANCE_STEP: f32 = 0.25;
/// The most acceptance a part can start with. Under 1.0 on purpose: full
/// acceptance grants an appendage's bonus when it is earned in play, and a
/// creature should not start past that point. Starting acceptance never
/// grants the 50% acceptance slot (it comes only from crossing 50% in
/// play). GUESS.
pub const START_ACCEPTANCE_MAX: f32 = 0.75;

/// What a part's starting acceptance costs, in points: the share of its
/// point value its efficiency bonus adds (GUESS). A 1-point part at 50%
/// acceptance has a +10% bonus, so it costs 0.1 points.
pub fn acceptance_cost(part: &Part) -> f32 {
    part.def.point_value() * part.acceptance_bonus()
}

/// The points of budget a body has used: its parts plus its starting
/// acceptance. For checks and the balance sim.
#[cfg_attr(not(test), allow(dead_code))]
pub fn budget_spent(body: &Body) -> f32 {
    body.total_points() + body.parts.iter().map(acceptance_cost).sum::<f32>()
}
