//! Spending a mutation budget on one body.

use super::*;

/// The weight of "another head" when an added part's category is rolled,
/// against 1 each for a limb, an appendage and an extra:
/// `FIRST_HEAD_WEIGHT` with one head, halved for every head after the
/// first.
pub fn head_weight(heads: usize) -> f64 {
    FIRST_HEAD_WEIGHT * HEAD_HALVING.powi(heads.saturating_sub(1) as i32)
}

/// Roll the category of an added part for a body with this many heads.
pub(super) fn roll_added_category(heads: usize, rng: &mut Rng) -> Category {
    let head = head_weight(heads);
    let x = unit(rng) * (head + 3.0);
    if x < head {
        Category::Head
    } else if x < head + 1.0 {
        Category::Limb
    } else if x < head + 2.0 {
        Category::Appendage
    } else {
        Category::Extra
    }
}

/// Each mutation-only extra's weight in the extras pool, against 1 for
/// each catalogue extra (extras pass, section 4: rarer than catalogue
/// extras). GUESS.
pub const MUTATION_ONLY_EXTRA_WEIGHT: f64 = 0.25;

/// Pick from `normal` (weight 1 each) and `rare` (weight
/// `MUTATION_ONLY_EXTRA_WEIGHT` each) with `x` uniform in 0..1.
pub(crate) fn weighted_extra_pick(normal: &[Entry], rare: &[Entry], x: f64) -> Option<Entry> {
    let n = normal.len() as f64;
    let total = n + MUTATION_ONLY_EXTRA_WEIGHT * rare.len() as f64;
    if total <= 0.0 {
        return None;
    }
    let at = x * total;
    if at < n {
        return Some(normal[(at as usize).min(normal.len() - 1)]);
    }
    if rare.is_empty() {
        return normal.last().copied();
    }
    let i = ((at - n) / MUTATION_ONLY_EXTRA_WEIGHT) as usize;
    Some(rare[i.min(rare.len() - 1)])
}

/// Uniform in 0..1.
pub(super) fn unit(rng: &mut Rng) -> f64 {
    (rng.next_u64() >> 11) as f64 / (1u64 << 53) as f64
}

/// The entries of a list sorted by points that are worth more than
/// `above` and at most `max`.
pub(super) fn priced(list: &[Entry], above: f32, max: f32) -> &[Entry] {
    let lo = list.partition_point(|e| e.1 <= above);
    let hi = list.partition_point(|e| e.1 <= max);
    &list[lo..hi.max(lo)]
}

/// A body being mutated.
pub(super) struct Work {
    pub(super) species: Species,
    pub(super) body: Body,
    pub(super) ids: IdGen,
    pub(super) history: History,
    pub(super) budget: f32,
    /// The body's part points, kept as a running total (always a multiple
    /// of 0.5, so the sums are exact).
    pub(super) points: f32,
    /// What the body's starting acceptance cost.
    pub(super) acceptance: f32,
    /// Whether a full conversion is allowed (never for the backfill type,
    /// which is meant to be barely mutated).
    pub(super) may_convert: bool,
}

impl Work {
    pub(super) fn left(&self) -> f32 {
        self.budget - self.points - self.acceptance
    }

    pub(super) fn ids_of(&self, f: impl Fn(&Part) -> bool) -> Vec<PartId> {
        self.body.parts.iter().filter(|p| f(p)).map(|p| p.id).collect()
    }

    /// Spend the budget: swaps, added parts and maybe a conversion until
    /// nothing more fits, then starting acceptance with the change.
    pub(super) fn run(&mut self, rng: &mut Rng) {
        let mut failed = 0;
        while failed < MAX_FAILED_TRIES && self.left() >= CHEAPEST_CHANGE {
            // Equal weight between the kinds of mutation open right now
            // (GUESS). Only an untouched template may be converted: a
            // conversion replaces the whole body. A converted creature
            // only adds parts (Chig: "leftover budget then fills with
            // extra parts from the donor").
            let convert = self.may_convert && self.history.is_empty() && !self.donors().is_empty();
            let swap = self.history.donor.is_none();
            // Element pick (elemental damage handoff, section 8), open
            // while some part could still take the creature's element.
            let element = self.element_open();
            let kinds = 1 + convert as usize + swap as usize + element as usize;
            let roll = rng.index(kinds);
            let done = if roll == 0 {
                self.add(rng)
            } else if roll == 1 && swap {
                self.swap(rng)
            } else if roll == kinds - 1 && element {
                self.element_pick(rng)
            } else {
                self.convert(rng)
            };
            failed = if done { 0 } else { failed + 1 };
        }
        self.accept(rng);
        // Starting acceptance raises max HP: every part starts whole.
        for p in self.body.parts.iter_mut() {
            p.hp = p.max_hp();
        }
        debug_assert_eq!(self.points, self.body.total_points() + surcharge(&self.history));
    }

    /// Part swap: one part (never the root head) becomes a better part of
    /// the same category from anywhere in the catalogue, for the point
    /// difference. Limbs and appendages keep their job: an arm becomes
    /// another arm, a foot another foot.
    pub(super) fn swap(&mut self, rng: &mut Rng) -> bool {
        let f = facts();
        if self.body.parts.len() < 2 {
            return false;
        }
        let part = &self.body.parts[1 + rng.index(self.body.parts.len() - 1)];
        let (id, from) = (part.id, part.def);
        let pos = pos_index(part.pos);
        let list = match part.category() {
            Category::Head => &f.heads,
            Category::Structural => &f.structurals,
            Category::Limb => &f.limbs[pos],
            Category::Appendage => &f.appendages[pos],
            Category::Extra => &f.extras,
        };
        let now = f.points(from);
        let found = if part.category() == Category::Extra {
            let max = now + self.left();
            self.choose_extra(priced(list, now, max), priced(&f.mutation_extras, now, max), rng)
        } else {
            self.choose(priced(list, now, now + self.left()), rng)
        };
        let Some((to, _)) = found else { return false };
        // A part element pick converted keeps the creature's element, if
        // the incoming part may take it (`part_convertible`); else it comes
        // as it is (the points below go by the part it really is).
        let was_elemented = self.history.elemented.iter().any(|(p, _)| *p == id);
        let (to, keeps_element) = match self.history.element {
            Some(e) if was_elemented && (to.element == Some(e) || part_convertible(&self.body, id, to, Some(e))) => {
                (body::elemented(to, e), true)
            }
            _ => (to, false),
        };
        // The real cost is the body's new total: swapping away one of two
        // parts that share a leap or a burrow (paid for once per body,
        // `points::body_points`) costs the part difference and the share
        // the pair no longer splits.
        let after =
            body_points(self.body.parts.iter().map(|p| if p.id == id { to } else { p.def })) + surcharge(&self.history);
        let accept = self.accept_delta(id, to);
        if after - self.points + accept > self.left() {
            return false;
        }
        self.body.replace_def(id, to);
        self.points = after;
        self.acceptance += accept;
        // A part that came in without the element is no longer an
        // element pick's.
        if was_elemented && !keeps_element {
            self.history.elemented.retain(|(p, _)| *p != id);
        }
        // An added part that is then swapped is still just an added part,
        // and a part swapped twice remembers what it first was.
        if !self.history.added.contains(&id) && !self.history.swapped.iter().any(|(p, _)| *p == id) {
            self.history.swapped.push((id, from));
        }
        true
    }

    /// One of `options` at random. An extra the body already has is left
    /// out, so no creature has the same extra twice (GUESS).
    pub(super) fn choose(&self, options: &[Entry], rng: &mut Rng) -> Option<Entry> {
        let fresh;
        let options = if options.first().is_some_and(|(d, _)| d.category == Category::Extra) {
            fresh = self.fresh(options);
            &fresh[..]
        } else {
            options
        };
        (!options.is_empty()).then(|| options[rng.index(options.len())])
    }

    /// The entries of a list that the body has no part of yet.
    pub(super) fn fresh(&self, list: &[Entry]) -> Vec<Entry> {
        list.iter().copied().filter(|(d, _)| !self.body.parts.iter().any(|p| std::ptr::eq(p.def, *d))).collect()
    }

    /// One extra from the normal pool or the mutation-only pool: each
    /// normal entry has weight 1, each mutation-only entry
    /// `MUTATION_ONLY_EXTRA_WEIGHT`. Extras the body already has are left
    /// out, as in `choose`.
    pub(super) fn choose_extra(&self, normal: &[Entry], rare: &[Entry], rng: &mut Rng) -> Option<Entry> {
        weighted_extra_pick(&self.fresh(normal), &self.fresh(rare), unit(rng))
    }

    /// Added part: a new slot grown and filled, for the part's points
    /// (the slot is free). Where it goes (GUESS): a head on a torso or the
    /// root head, a limb on a torso, an appendage on a limb that has none
    /// (on any limb once they all have one), an extra on a head or torso.
    /// A new limb comes bare; its end piece is a later appendage roll.
    /// A converted creature only adds its donor's kinds of part and more
    /// of its own head.
    pub(super) fn add(&mut self, rng: &mut Rng) -> bool {
        let f = facts();
        let left = self.left();
        let donor = self.history.donor.map(|d| f.of(d));
        let heads = heads(&self.body).count();
        let root = self.body.parts[0].id;
        let pick_of = |v: Vec<PartId>, rng: &mut Rng| (!v.is_empty()).then(|| v[rng.index(v.len())]);
        let (holder, def, _) = match roll_added_category(heads, rng) {
            Category::Head => {
                let own = self.body.parts[0].def;
                let entry = if donor.is_some() || rng.percent(OWN_HEAD_CHANCE) {
                    Some((own, f.points(own))).filter(|e| e.1 <= left)
                } else {
                    self.choose(priced(&f.heads, 0.0, left), rng)
                };
                let Some((def, points)) = entry else { return false };
                let mut holders = self.ids_of(|p| p.category() == Category::Structural);
                holders.push(root);
                (holders[rng.index(holders.len())], def, points)
            }
            Category::Limb => {
                let Some(holder) = pick_of(self.ids_of(|p| p.category() == Category::Structural), rng) else {
                    return false;
                };
                // Arms and legs are one pool: either may grow on a torso.
                let pos = rng.index(2);
                let lists = donor.map_or(&f.limbs, |d| &d.limbs);
                let found = self
                    .choose(priced(&lists[pos], 0.0, left), rng)
                    .or_else(|| self.choose(priced(&lists[1 - pos], 0.0, left), rng));
                let Some((def, points)) = found else { return false };
                (holder, def, points)
            }
            Category::Appendage => {
                let limbs = self.ids_of(|p| p.category() == Category::Limb);
                let bare: Vec<PartId> = limbs
                    .iter()
                    .copied()
                    .filter(|l| {
                        !self
                            .body
                            .children(*l)
                            .iter()
                            .any(|c| self.body.part(*c).is_some_and(|p| p.category() == Category::Appendage))
                    })
                    .collect();
                let Some(holder) = pick_of(if bare.is_empty() { limbs } else { bare }, rng) else { return false };
                let pos = pos_index(self.body.part(holder).expect("just listed").pos);
                let lists = donor.map_or(&f.appendages, |d| &d.appendages);
                let Some((def, points)) = self.choose(priced(&lists[pos], 0.0, left), rng) else { return false };
                (holder, def, points)
            }
            _ => {
                let holders = self.ids_of(|p| matches!(p.category(), Category::Head | Category::Structural));
                // A converted creature only adds its donor's extras, so
                // never a mutation-only one.
                let found = match donor {
                    Some(d) => self.choose(priced(&d.extras, 0.0, left), rng),
                    None => self.choose_extra(priced(&f.extras, 0.0, left), priced(&f.mutation_extras, 0.0, left), rng),
                };
                let Some((def, points)) = found else { return false };
                (holders[rng.index(holders.len())], def, points)
            }
        };
        // The real cost is the body's new total: a second part with the
        // body's leap or burrow adds less (`points::body_points`), and the
        // body's element total is rounded once, so an elemental part may
        // add a little more or less than its own value.
        let after =
            body_points(self.body.parts.iter().map(|p| p.def).chain(std::iter::once(def))) + surcharge(&self.history);
        if after - self.points > left {
            return false;
        }
        // As a part that came off a body: a head without its torso slot,
        // a limb with its natural end slot.
        let id = self.body.add(Part::grown(self.ids.next(), def), Some(holder));
        self.points = self.body.total_points() + surcharge(&self.history);
        self.history.added.push(id);
        true
    }

    /// The species this template could be converted to right now, with
    /// the cost of each: a higher tier, worth more, within budget.
    pub(super) fn donors(&self) -> Vec<(Species, f32)> {
        let f = facts();
        let me = f.of(self.species);
        // A conversion gives back what starting acceptance cost (a guardian's).
        let left = self.left() + self.acceptance;
        f.species
            .iter()
            // Never a tier 3 species whose body carries its own rule (a
            // lich, a dullahan, a rakshasa): those parts and rules belong
            // to that species (tier 3 batch item 12).
            // (Creature batch 3: nor a headless, hollow body, which has no
            // head to put the template's heads in place of.)
            .filter(|d| d.tier > me.tier && !crate::creatures::young::is_young(d.species) && !d.has_rule && d.heads > 0)
            .map(|d| (d.species, conversion_cost(self.species, d.species)))
            .filter(|(_, cost)| *cost > 0.0 && *cost + CONVERSION_SURCHARGE <= left)
            .collect()
    }

    /// Full conversion: the donor's body with the template's heads on it
    /// (a "dragon rat" is a rat head on a dragon's torso, legs and wings),
    /// for the point difference. The heads are raised to the size of the
    /// donor's own head, so they suit the new torso.
    pub(super) fn convert(&mut self, rng: &mut Rng) -> bool {
        let donors = self.donors();
        if donors.is_empty() {
            return false;
        }
        let donor = donors[rng.index(donors.len())].0;
        let (body, ids) = converted_body(&self.body, donor);
        self.body = body;
        self.ids = ids;
        self.history.donor = Some(donor);
        self.points = self.body.total_points() + surcharge(&self.history);
        // The donor's body is all new parts: the old starting acceptance
        // (a guardian's) goes with the old body.
        self.acceptance = 0.0;
        true
    }

    /// How much more a part's starting acceptance (a guardian's) costs once
    /// the part is `to`: acceptance is priced by the part's points.
    pub(super) fn accept_delta(&self, id: PartId, to: &'static PartDef) -> f32 {
        self.body.part(id).map_or(0.0, |p| to.point_value() * p.acceptance_bonus() - acceptance_cost(p))
    }

    /// Whether element pick has a part to work on: before the first pick
    /// any part may take some element; after it, some part must not have
    /// the creature's element yet.
    pub(super) fn element_open(&self) -> bool {
        match self.history.element {
            None => self.body.parts.iter().any(|p| part_convertible(&self.body, p.id, p.def, None)),
            Some(e) => self.body.parts.iter().any(|p| part_convertible(&self.body, p.id, p.def, Some(e))),
        }
    }

    /// Element pick (elemental damage handoff, section 8). The first pick
    /// chooses the creature's element (`roll_element`) and converts the
    /// root head to it; each later pick converts one more part, preferring
    /// parts with no element. A converted part is an `body::elemented`
    /// copy, for the point difference.
    pub(super) fn element_pick(&mut self, rng: &mut Rng) -> bool {
        let e = self.history.element.unwrap_or_else(|| roll_element(rng));
        let root = &self.body.parts[0];
        let target = if self.history.element.is_none() && part_convertible(&self.body, root.id, root.def, Some(e)) {
            Some(root.id)
        } else {
            let open = |bare: bool| {
                self.ids_of(|p| {
                    part_convertible(&self.body, p.id, p.def, Some(e)) && (p.def.element.is_none() || !bare)
                })
            };
            let bare = open(true);
            let pool = if bare.is_empty() { open(false) } else { bare };
            (!pool.is_empty()).then(|| pool[rng.index(pool.len())])
        };
        let Some(id) = target else { return false };
        let from = self.body.part(id).expect("just listed").def;
        let to = body::elemented(from, e);
        let after =
            body_points(self.body.parts.iter().map(|p| if p.id == id { to } else { p.def })) + surcharge(&self.history);
        let accept = self.accept_delta(id, to);
        if after - self.points + accept > self.left() {
            return false;
        }
        self.body.replace_def(id, to);
        self.points = after;
        self.acceptance += accept;
        self.history.element = Some(e);
        if !self.history.elemented.iter().any(|(p, _)| *p == id) {
            self.history.elemented.push((id, from));
        }
        true
    }

    /// Starting acceptance: what is left of the budget raises random
    /// parts' acceptance a step at a time until no step fits. Extras
    /// never have acceptance.
    pub(super) fn accept(&mut self, rng: &mut Rng) {
        let f = facts();
        // Kept clear of the budget by more than rounding error.
        const MARGIN: f32 = 1e-3;
        loop {
            let left = self.left() - MARGIN;
            let step = |p: &Part| f.points(p.def) * body::ACCEPTANCE_MAX_BONUS * ACCEPTANCE_STEP;
            let open: Vec<usize> = (0..self.body.parts.len())
                .filter(|&i| {
                    let p = &self.body.parts[i];
                    p.category() != Category::Extra
                        && p.acceptance + ACCEPTANCE_STEP <= START_ACCEPTANCE_MAX + 1e-6
                        && step(p) <= left
                })
                .collect();
            if open.is_empty() {
                return;
            }
            let part = &mut self.body.parts[open[rng.index(open.len())]];
            let before = acceptance_cost(part);
            part.acceptance += ACCEPTANCE_STEP;
            self.acceptance += acceptance_cost(part) - before;
        }
    }
}
