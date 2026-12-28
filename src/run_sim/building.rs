//! How the bot changes its body and gear.

use super::*;

/// What each loose part is worth on the body as it is (`best_graft`), so that
/// a heap of them isn't tried on again after every one that is mulched.
#[derive(Default)]
pub(super) struct TriedGrafts {
    /// All that a part's worth depends on: the body's parts, and how they are.
    body: Vec<(PartId, bool, u32, i32)>,
    worth: HashMap<PartId, Option<(f64, Action)>>,
}

/// The same graft with the part taken from where it is now.
fn from(source: Source, graft: Action) -> Action {
    match graft {
        Action::Graft { holder, slot, .. } => Action::Graft { holder, slot, source },
        Action::Replace { part, .. } => Action::Replace { part, source },
        other => other,
    }
}

impl Bot<'_> {
    /// Drink what is unknown or helps, use organs.
    pub(super) fn consumables(&self, g: &Game) -> Option<Action> {
        let body = &g.player().body;
        let here = g.consumables_at(g.player().pos);
        let all = (0..here.len())
            .map(|i| (ConsumableSource::Floor(i), *here[i]))
            .chain((0..g.consumables.len()).map(|i| (ConsumableSource::Inventory(i), g.consumables[i])));
        for (source, c) in all {
            match c.item {
                Item::Potion(k) => {
                    let known = g.lore.knows_potion(k);
                    let now = matches!(
                        k,
                        PotionKind::Mulch | PotionKind::Binding | PotionKind::Regrowth | PotionKind::Budding
                    );
                    // An unknown one is tried when healthy.
                    if (known && now) || (!known && Self::health(body) > 0.8) {
                        return Some(Action::Use { source, part: None });
                    }
                }
                Item::Organ { .. } => {
                    // On the torso, or the head.
                    let part = body
                        .redirect_part()
                        .map(|r| r.0)
                        .or_else(|| body.parts.iter().find(|p| p.category() == Category::Head).map(|p| p.id));
                    return Some(Action::Use { source, part });
                }
            }
        }
        None
    }

    /// The graft or swap that helps most, from the pack and the tile.
    pub(super) fn graft(&mut self, g: &Game) -> Option<Action> {
        let me = g.player();
        let here = g.items_at(me.pos);
        let spares: Vec<(Source, &body::Part)> = (0..here.len())
            .map(|i| (Source::Floor(i), here[i]))
            .chain((0..g.inventory.len()).map(|i| (Source::Inventory(i), &g.inventory[i])))
            .collect();
        let body = me.body.parts.iter().map(|p| (p.id, p.disabled, p.acceptance.to_bits(), p.max_hp())).collect();
        if self.tried_grafts.body != body {
            self.tried_grafts = TriedGrafts { body, worth: HashMap::new() };
        }
        for (source, part) in &spares {
            if !self.tried_grafts.worth.contains_key(&part.id) {
                let worth = self.best_graft(&me.body, part, *source);
                self.tried_grafts.worth.insert(part.id, worth);
            }
        }
        let uses = spares.into_iter().filter_map(|(source, part)| {
            let (gain, graft) = self.tried_grafts.worth.get(&part.id).copied().flatten()?;
            Some((gain, from(source, graft)))
        });
        // The first of the best.
        uses.reduce(|best, x| if x.0 > best.0 { x } else { best }).map(|b| b.1)
    }

    /// The best place on `body` for a loose part, and what it is worth there.
    pub(super) fn best_graft(&self, body: &Body, part: &body::Part, source: Source) -> Option<(f64, Action)> {
        let now = self.judge.power(body);
        let mut best: Option<(f64, Action)> = None;
        // What a graft is worth: how the body fights after it, or for a
        // simple player the points it adds.
        let gain_of = |b: &Body| {
            if self.style.simple {
                1.0 + (b.total_points() - body.total_points()) as f64 / 10.0
            } else {
                self.judge.power(b) / now
            }
        };
        let mut offer = |gain: f64, a: Action| {
            if best.is_none_or(|b| gain > b.0) {
                best = Some((gain, a));
            }
        };
        for h in &body.parts {
            for slot in 0..h.slots.len() {
                if h.slots[slot].is_some() || h.slot_kinds[slot] != part.category() || h.disabled {
                    continue;
                }
                let mut b = body.clone();
                if b.attach(h.id, slot, part.clone()).is_ok() {
                    let gain = gain_of(&b);
                    // Any extra is better than none.
                    if gain > 0.995 {
                        offer(gain.max(1.03), Action::Graft { holder: h.id, slot, source });
                    }
                }
            }
            // A leg is for a leg's place.
            let fits = !self.style.simple || h.def.natural == part.def.natural;
            if fits && h.category() == part.category() && h.armour.as_ref().is_none_or(|a| a.armour().is_none()) {
                if let Some(b) = body.preview_swap(h.id, part) {
                    let gain = gain_of(&b);
                    if gain > 1.06 {
                        offer(gain, Action::Replace { part: h.id, source });
                    }
                }
            }
        }
        best
    }

    /// An alien part onto the body: into an empty slot, else into a new one,
    /// else in place of an ordinary part, wherever it does least harm.
    pub(super) fn wear_alien(&self, g: &Game) -> Option<Action> {
        let body = &g.player().body;
        let carried = g.inventory.iter().enumerate().map(|(i, p)| (Source::Inventory(i), p));
        let here = g.items_at(g.player().pos);
        let lying = here.iter().enumerate().map(|(i, p)| (Source::Floor(i), *p));
        let (source, part) = carried.chain(lying).find(|(_, p)| p.is_alien())?;
        let kind = part.category();
        let best = |options: Vec<(Body, Action)>| {
            let powers = options.into_iter().map(|(b, action)| (self.judge.power(&b), action));
            powers.max_by(|a, b| a.0.total_cmp(&b.0)).map(|x| x.1)
        };
        let mut grafts = Vec::new();
        for h in body.parts.iter().filter(|h| !h.disabled) {
            for slot in (0..h.slots.len()).filter(|s| h.slots[*s].is_none() && h.slot_kinds[*s] == kind) {
                let mut b = body.clone();
                if b.attach(h.id, slot, part.clone()).is_ok() {
                    grafts.push((b, Action::Graft { holder: h.id, slot, source }));
                }
            }
        }
        if !grafts.is_empty() {
            return best(grafts);
        }
        let ordinary = || body.parts.iter().filter(|p| !p.is_alien());
        let slot = ordinary().filter_map(|p| body.slot_cost(p.id, kind).map(|cost| (cost, p.id))).min();
        if let Some((_, part)) = slot.filter(|s| s.0 <= g.mulch) {
            return Some(Action::GrowSlot { part, kind });
        }
        let swaps = ordinary()
            .filter(|p| p.category() == kind)
            .filter_map(|p| body.preview_swap(p.id, part).map(|b| (b, Action::Replace { part: p.id, source })));
        best(swaps.collect())
    }

    /// Wear or hold what makes the body stronger.
    pub(super) fn equip(&mut self, g: &Game) -> Option<Action> {
        let me = g.player();
        let here = g.gear_at(me.pos);
        let all: Vec<(GearSource, crate::items::Gear)> = (0..here.len())
            .map(|i| (GearSource::Floor(i), here[i].clone()))
            .chain((0..g.gear.len()).map(|i| (GearSource::Inventory(i), g.gear[i].clone())))
            .collect();
        for (source, x) in all {
            if self.tried_gear.contains(&x.id) {
                continue;
            }
            self.tried_gear.insert(x.id);
            let now = self.judge.power(&me.body);
            let mut best: Option<(f64, PartId)> = None;
            for on in g.equip_targets(source) {
                let mut b = me.body.clone();
                let ok = if x.def.holdable() { b.hold(on, x.clone()).is_ok() } else { b.wear(on, x.clone()).is_ok() };
                if !ok {
                    continue;
                }
                let gain = self.judge.power(&b) / now;
                if gain > 1.02 && best.is_none_or(|b| gain > b.0) {
                    best = Some((gain, on));
                }
            }
            if let Some((_, on)) = best {
                return Some(Action::Equip { source, on });
            }
        }
        None
    }

    /// Evolve, buy a slot or grow a part: whatever helps most for its
    /// price, keeping mulch back for healing.
    pub(super) fn grow(&mut self, g: &Game) -> Option<Action> {
        let body = &g.player().body;
        // About what healing half the body costs.
        let keep = (body.total_effectiveness() * 0.35) as u32;
        let free = g.mulch.saturating_sub(keep);
        self.weighed = Some((keep + 5, g.player_turns + 300));
        if free < 5 {
            return None;
        }
        if self.style.simple {
            let ready = body.parts.iter().filter(|p| p.acceptance >= 0.5 && p.evolve_refusal().is_none());
            let next = ready.filter_map(|p| p.upgrade_price().map(|c| (c, p.id))).min();
            let empty = body
                .parts
                .iter()
                .flat_map(|p| (0..p.slots.len()).filter(move |i| p.slots[*i].is_none()).map(move |i| (p, i)));
            let fill = empty.filter_map(|(p, i)| body::grow_cost(p.slot_kinds[i]).map(|c| (c, p.id, i))).min();
            self.weighed = Some((keep + 5, g.player_turns + 20));
            return match (fill, next) {
                (Some((cost, holder, slot)), _) if cost <= free => Some(Action::GrowPart { holder, slot }),
                (_, Some((cost, part))) if cost <= free => Some(Action::UpgradePart { part }),
                _ => {
                    // Another arm or leg, once there is plenty.
                    let torso = body.redirect_part()?.0;
                    let cost = body.slot_cost(torso, Category::Limb)?;
                    (cost + 100 <= free).then_some(Action::GrowSlot { part: torso, kind: Category::Limb })
                }
            };
        }
        let now = self.judge.power(body);
        let mut best: Option<(f64, u32, Action)> = None;
        let mut offer = |power: f64, cost: u32, a: Action| {
            // Gain for 100 mulch; the first points of price don't count.
            let rate = (power / now).ln() * 100.0 / (cost as f64 + 10.0);
            if rate > 0.02 && best.is_none_or(|b| rate > b.0) {
                best = Some((rate, cost, a));
            }
        };
        let mean = |powers: Vec<f64>| powers.iter().sum::<f64>() / powers.len().max(1) as f64;
        let cheapest =
            |kind| body.parts.iter().filter_map(|p| body.slot_cost(p.id, kind).map(|c| (c, p.id))).min().map(|x| x.1);
        for p in &body.parts {
            if let (Some(cost), None) = (p.upgrade_price(), p.evolve_refusal()) {
                let options = p.def.upgrade_options();
                let powers = options.iter().take(4).filter_map(|to| {
                    let mut b = body.clone();
                    b.upgrade(p.id, to).ok()?;
                    Some(self.judge.power(&b))
                });
                offer(mean(powers.collect()), cost, Action::UpgradePart { part: p.id });
            }
            for (slot, _) in p.slots.iter().enumerate().filter(|(_, s)| s.is_none()) {
                if let Some(cost) = body::grow_cost(p.slot_kinds[slot]) {
                    offer(self.grown(body, p.id, slot, &mean), cost, Action::GrowPart { holder: p.id, slot });
                }
            }
            for kind in [Category::Limb, Category::Appendage, Category::Head, Category::Structural] {
                // A hand or foot matters where it goes; the rest go where
                // the slot is cheapest.
                let here =
                    kind == Category::Appendage && p.category() == Category::Limb && body.children(p.id).is_empty();
                if p.free_slot(kind).is_some() || !here && (kind == Category::Appendage || cheapest(kind) != Some(p.id))
                {
                    continue;
                }
                if let Some(cost) = body.slot_cost(p.id, kind) {
                    let mut b = body.clone();
                    if b.grow_slot(p.id, kind).is_err() {
                        continue;
                    }
                    let Some(slot) = b.part(p.id).and_then(|p| p.free_slot(kind)) else { continue };
                    let part = body::grow_cost(kind).unwrap_or(0);
                    offer(self.grown(&b, p.id, slot, &mean), cost + part, Action::GrowSlot { part: p.id, kind });
                }
            }
        }
        // Too dear for now: save up for it.
        let Some((_, cost, action)) = best else {
            self.weighed = Some((u32::MAX, g.player_turns + 300));
            return None;
        };
        self.weighed = Some((keep + cost, g.player_turns + 300));
        (cost <= free).then_some(action)
    }

    /// Mean power with a random basic part grown into a slot.
    pub(super) fn grown(&self, body: &Body, holder: PartId, slot: usize, mean: &dyn Fn(Vec<f64>) -> f64) -> f64 {
        let kind = body.part(holder).map_or(Category::Extra, |p| p.slot_kinds[slot]);
        // A few of the many it could be.
        let all = body::basic_parts(kind);
        let powers = all.iter().step_by((all.len() / 3).max(1)).filter_map(|def| {
            let mut b = body.clone();
            let id = b.parts.iter().map(|p| p.id).max().unwrap_or(0) + 1000;
            b.attach(holder, slot, body::Part::new(id, def, LimbPos::Lower)).ok()?;
            Some(self.judge.power(&b))
        });
        mean(powers.collect())
    }
}
