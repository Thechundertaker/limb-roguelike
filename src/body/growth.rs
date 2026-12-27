//! Slots, acceptance, memory, healing and upgrades of a body.

use super::*;

impl Body {
    /// Mulch cost to buy one new slot of type `kind` on this part:
    /// `slot_base_cost(kind)` x 1.45^n x distance to head, rounded, where n
    /// is the number of slots of any type already bought on the part
    /// (Chig 2026-12-15). None for extra slots, appendages and extras
    /// (which cannot grow slots), or a part not in the body.
    pub fn slot_cost(&self, id: PartId, kind: Category) -> Option<u32> {
        let p = self.part(id)?;
        if matches!(p.category(), Category::Appendage | Category::Extra) {
            return None;
        }
        let base = slot_base_cost(kind)?;
        let cost = base * SLOT_COST_GROWTH.powi(p.bought_slots as i32) * self.distance_to_head(id) as f32;
        Some(cost.round() as u32)
    }

    /// The cheapest slot this part can buy right now, for the hint line.
    pub fn cheapest_slot_cost(&self, id: PartId) -> Option<u32> {
        BUYABLE_SLOTS.iter().filter_map(|k| self.slot_cost(id, *k)).min()
    }

    /// Add one empty slot of type `kind` to a part (the caller pays
    /// `slot_cost`). No randomness: the player picks the type from the
    /// slot menu. Extra slots can't be bought.
    pub fn grow_slot(&mut self, id: PartId, kind: Category) -> Result<(), &'static str> {
        self.add_layout_slot(id, kind, true)
    }

    /// Add one free empty slot of type `kind` (a budding potion): like
    /// `grow_slot`, but not bought, so it never raises the price of bought
    /// slots (now, or when a regrown part gets it back from memory).
    pub fn bud_slot(&mut self, id: PartId, kind: Category) -> Result<(), &'static str> {
        self.add_layout_slot(id, kind, false)
    }

    /// `grow_slot` (`bought`) and `bud_slot`.
    pub(super) fn add_layout_slot(&mut self, id: PartId, kind: Category, bought: bool) -> Result<(), &'static str> {
        let p = self.part_mut(id).ok_or("no such part")?;
        match p.category() {
            Category::Appendage => return Err("appendages cannot grow slots"),
            Category::Extra => return Err("extras cannot grow slots"),
            _ => {}
        }
        if kind == Category::Extra {
            return Err("extra slots can't be bought");
        }
        p.push_slot(kind, SlotOrigin::Layout, None);
        if bought {
            p.bought_slots += 1;
            *p.slot_bought.last_mut().unwrap() = true;
        }
        self.sync_memory();
        Ok(())
    }

    /// Combat events (dealing or taking damage) a part needs to go from 0
    /// to 100% acceptance: 20 x (effectiveness / 30) x distance to head.
    /// A human torso needs 20, an arm 40, a hand 60.
    pub fn events_to_accept(&self, id: PartId) -> f32 {
        let eff = self.part(id).map_or(BASE_EFFECTIVENESS, |p| p.effectiveness());
        (ACCEPTANCE_EVENTS * eff / BASE_EFFECTIVENESS * self.distance_to_head(id) as f32).max(1.0)
    }

    /// Record one combat event (the part dealt or took damage). Returns
    /// the parts this event filled to 100% acceptance (appendages then get
    /// their extra bonus). A part crossing 50% grows its acceptance slot
    /// (see `add_acceptance`); `Part::accepted_slot` tells. Extras never
    /// attack and gain no acceptance at all (Chig, 2026-12-11), so events
    /// on them do nothing. The rng is unused since acceptance slots stopped
    /// rolling their type; kept so callers stay put.
    ///
    /// Acceptance flows up from appendages (design changes 2026-12-11):
    /// while the part an appendage is attached to is below 100%, half of
    /// the appendage's gain goes to that part and the appendage keeps the
    /// other half. GUESS: the half is added to the parent's meter as is,
    /// not rescaled by the parent's own events needed.
    pub fn record_event(&mut self, id: PartId) -> Vec<PartId> {
        let mut filled = Vec::new();
        let Some(p) = self.part(id) else { return filled };
        // Heads gain nothing from combat events: only by mirroring the
        // bonus they grant (Chig, 2026-12-15).
        // A disabled part learns nothing.
        if p.acceptance >= 1.0 || p.disabled || matches!(p.category(), Category::Extra | Category::Head) {
            return filled;
        }
        let is_appendage = p.category() == Category::Appendage;
        let base = self.bonding_mult(id) / self.events_to_accept(id);
        // Intelligence: each head adds 2% per point of its intelligence to
        // the gain, and gains that same extra amount itself.
        let heads: Vec<(PartId, f32)> = self
            .parts
            .iter()
            .filter(|h| h.category() == Category::Head && h.hp > 0)
            .map(|h| (h.id, base * INTELLIGENCE_ACCEPTANCE * h.accepted(h.def.intel())))
            .collect();
        let mut gain = base + heads.iter().map(|(_, extra)| extra).sum::<f32>();
        if is_appendage {
            if let Some(parent) = self.parent(id).filter(|h| h.acceptance < 1.0).map(|h| h.id) {
                gain /= 2.0;
                if self.add_acceptance(parent, gain) {
                    filled.push(parent);
                }
            }
        }
        if self.add_acceptance(id, gain) {
            filled.insert(0, id);
        }
        for (head, extra) in heads {
            if self.add_acceptance(head, extra) {
                filled.push(head);
            }
        }
        // A head that thinks better may bring alien parts closer to whole.
        self.refresh_alien_parts();
        filled
    }

    /// Add to a part's acceptance meter; true if that filled it. Crossing
    /// `ACCEPTED_SLOT_AT` (50%) grants the part its one acceptance slot, an
    /// extra slot (Chig 2026-12-15), unless it is an appendage (they get
    /// their full-acceptance bonus instead) or already had one.
    pub(crate) fn add_acceptance(&mut self, id: PartId, gain: f32) -> bool {
        let Some(p) = self.part_mut(id) else { return false };
        if p.acceptance >= 1.0 || p.category() == Category::Extra {
            return false;
        }
        let before = p.max_hp();
        // Only crossing 50% here grants the slot: a creature that starts
        // past it (mutation's starting acceptance) never gets one.
        let below_half = p.acceptance < ACCEPTED_SLOT_AT - 1e-4;
        p.acceptance += gain;
        // Allow for float drift after many small steps.
        let full = p.acceptance >= 1.0 - 1e-4;
        if full {
            p.acceptance = 1.0;
        }
        // Max HP rises with acceptance; the part gains the extra HP too.
        p.hp += p.max_hp() - before;
        if below_half
            && p.acceptance >= ACCEPTED_SLOT_AT - 1e-4
            && !p.accepted_slot
            && p.category() != Category::Appendage
        {
            p.accepted_slot = true;
            p.push_slot(Category::Extra, SlotOrigin::Accepted, None);
        }
        full
    }

    /// Every part's position: the path to it from the display head, as
    /// steps through the tree (see `Step`).
    pub fn positions(&self) -> HashMap<PartId, Position> {
        let mut out = HashMap::new();
        let Some(start) = self.display_head() else { return out };
        let mut stack = vec![(start, None::<PartId>, Vec::new())];
        while let Some((cur, prev, path)) = stack.pop() {
            let Some(part) = self.part(cur) else { continue };
            let is_head = part.category() == Category::Head;
            let mut next: Vec<(PartId, Step)> = Vec::new();
            for (i, c) in part.slots.iter().enumerate() {
                if let Some(c) = *c {
                    next.push((c, part.position_step(i)));
                }
            }
            if let Some((h, _)) = self.holder_of(cur) {
                let to_torso = self.part(h).is_some_and(|p| p.category() == Category::Structural);
                next.push((h, if is_head && to_torso { Step::Core } else { Step::Up }));
            }
            for (n, step) in next {
                if Some(n) == prev {
                    continue;
                }
                let mut p = path.clone();
                p.push(step);
                stack.push((n, Some(cur), p));
            }
            out.insert(cur, path);
        }
        out
    }

    /// Remembered slot layout (player only): every part gets back the
    /// layout slots remembered for its position that it lacks, then every
    /// part's layout slots are remembered for its position. Losing a part
    /// never removes what is remembered for its position. Own and accepted
    /// slots belong to the part and are never remembered.
    pub(super) fn sync_memory(&mut self) {
        let Some(mut memory) = self.memory.take() else { return };
        let positions = self.positions();
        for p in self.parts.iter_mut() {
            let Some(pos) = positions.get(&p.id) else { continue };
            if let Some(remembered) = memory.get(pos) {
                p.restore_slots(remembered);
            }
            let entry = memory.entry(pos.clone()).or_default();
            for i in 0..p.slots.len() {
                if p.slot_origins[i] != SlotOrigin::Layout {
                    continue;
                }
                let (step, bought) = (p.slot_step(i), p.slot_bought[i]);
                match entry.iter_mut().find(|r| r.step == step) {
                    Some(r) => r.bought |= bought,
                    None => entry.push(RememberedSlot { step, kind: p.slot_kinds[i], bought }),
                }
            }
        }
        memory.retain(|_, v| !v.is_empty());
        self.memory = Some(memory);
    }

    /// Turn on the remembered slot layout (the player's body): every layout
    /// slot the body has now, its starting layout (Chig, 2026-12-11), is
    /// remembered, and so is every slot bought later.
    pub fn remember_slots(&mut self) {
        self.memory.get_or_insert_with(HashMap::new);
        self.sync_memory();
    }

    /// Whether layout slot `slot` of `holder` was bought with mulch (for
    /// its label).
    pub fn slot_bought(&self, holder: PartId, slot: usize) -> bool {
        self.part(holder).is_some_and(|p| p.slot_bought.get(slot) == Some(&true))
    }

    /// Efficiency bonus from acceptance: 0.2 x acceptance, so 0.0 to 0.2,
    /// and 0.3 for a fully accepted appendage.
    pub fn acceptance_bonus(&self, id: PartId) -> f32 {
        self.part(id).map_or(0.0, Part::acceptance_bonus)
    }

    /// The category a slot accepts (design: every slot is one of the four
    /// category types). None if there is no such part or slot.
    pub fn slot_kind(&self, holder: PartId, slot: usize) -> Option<Category> {
        self.part(holder)?.slot_kinds.get(slot).copied()
    }

    /// Mulch it costs to heal every damaged part to full: the sum of each
    /// part's `heal_cost` (design changes 5). The game prices
    /// `Action::HealAll` with `Game::heal_all_cost_now`, which leaves
    /// rotting parts out.
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn heal_all_cost(&self) -> u32 {
        self.parts.iter().map(Part::heal_cost).sum()
    }

    /// Parts below full HP.
    pub fn damaged_parts(&self) -> Vec<PartId> {
        self.parts.iter().filter(|p| p.can_mend()).map(|p| p.id).collect()
    }

    /// Heal every part to full HP (the caller pays `heal_all_cost`).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn heal_all(&mut self) {
        for p in self.parts.iter_mut().filter(|p| !p.broken) {
            p.hp = p.max_hp();
        }
    }

    /// Sum of every attached part's effectiveness (30 per human part): how
    /// strong a body is, for threat colours.
    pub fn total_effectiveness(&self) -> f32 {
        self.parts.iter().map(Part::effectiveness).sum()
    }

    /// Turn an attached part into another kind of the same category (the
    /// caller checks it is an upgrade option and pays `upgrade_cost`):
    /// "evolve" grafts the new kind loose into the same place (Chig
    /// 2026-12-15). The part keeps its id, armour, position, every layout
    /// slot and its acceptance slot with what they hold; its own slots
    /// become the new kind's own slots (`PartDef::own_slot`). An evolved
    /// regrown head is still that head, so its regrown slot on the torso
    /// stays. A child in an
    /// own slot the new kind lacks moves to a matching free slot (same
    /// place first) or falls off. HP keeps the same share of max HP
    /// (GUESS) and acceptance resets to 0 (design changes 5). Returns
    /// whatever fell off.
    pub fn upgrade(&mut self, id: PartId, to: &'static PartDef) -> Result<Vec<Part>, &'static str> {
        let p = self.part(id).ok_or("no such part")?;
        if to.category != p.category() {
            return Err("an upgrade keeps the part's category");
        }
        if p.is_alien() {
            return Err("it can't be evolved");
        }
        let share = p.hp.min(p.max_hp()) as f32 / p.max_hp().max(1) as f32;
        let (disabled, numbed) = (p.disabled, p.numbed);
        let mut trial = self.clone();
        let kinds: HashMap<PartId, Category> = trial.parts.iter().map(|q| (q.id, q.category())).collect();
        let part = trial.part_mut(id).unwrap();
        let mut fresh = Part::new(id, to, part.pos).loose();
        fresh.armour = part.armour.take();
        fresh.ring = part.ring.take();
        // Organ changes stay, but the new template is the part's value now
        // (an organ's element or size change goes with the old template).
        fresh.organ = OrganMods { value_def: None, ..std::mem::take(&mut part.organ) };
        fresh.bought_slots = part.bought_slots;
        fresh.accepted_slot = part.accepted_slot;
        let mut homeless = Vec::new();
        for i in 0..part.slots.len() {
            if part.slot_origins[i] == SlotOrigin::Own {
                if let Some(c) = part.slots[i] {
                    homeless.push((part.slot_steps[i], c));
                }
            } else {
                fresh.push_slot_at(part.slot_kinds[i], part.slot_origins[i], part.slot_steps[i], part.slots[i]);
                *fresh.slot_bought.last_mut().unwrap() = part.slot_bought[i];
            }
        }
        for (step, c) in homeless {
            if let Some(i) = fresh.slot_for_child(Some(step), kinds[&c]) {
                fresh.slots[i] = Some(c);
            }
        }
        // A disabled limb stays as far below 1 HP as it was: evolving it is
        // no cheap heal.
        let hp = (fresh.max_hp() as f32 * share).round() as i32;
        fresh.hp = if share > 0.0 { hp.clamp(1, fresh.max_hp()) } else { hp.min(0) };
        fresh.disabled = disabled;
        fresh.numbed = numbed;
        *part = fresh;
        let loose = trial.prune();
        if !trial.is_alive() {
            return Err("that would leave you without a head");
        }
        trial.drop_regrown_slots();
        trial.sync_memory();
        trial.refresh_alien_parts();
        *self = trial;
        Ok(loose)
    }

    /// Turn a part into another kind of the same category where it sits,
    /// for creature generation (`mutate`): unlike `swap` and `upgrade`
    /// nothing ever falls off, and the part gets the new kind's full
    /// template (own and layout slots). It keeps its id, position,
    /// acceptance and every slot outside its old template (grown by `add`,
    /// accepted); children in old template slots move to a matching new
    /// slot (same place first), and a child with no slot left gets a
    /// layout slot grown for it, as `add` grows. The part comes out at full
    /// HP.
    pub fn replace_def(&mut self, id: PartId, to: &'static PartDef) {
        let kinds: HashMap<PartId, Category> = self.parts.iter().map(|q| (q.id, q.category())).collect();
        let Some(part) = self.part_mut(id) else { return };
        debug_assert_eq!(part.category(), to.category, "a replaced part keeps its category");
        let mut fresh = Part::new(id, to, part.pos);
        fresh.acceptance = part.acceptance;
        fresh.bought_slots = part.bought_slots;
        fresh.accepted_slot = part.accepted_slot;
        fresh.armour = part.armour.take();
        fresh.ring = part.ring.take();
        // The old template's layout slots are Down(Layout, 0..n) (see
        // `Part::with_template_steps`); creature parts never lose slots.
        let template_layout = (0..part.def.slots.len()).filter(|&i| !part.def.own_slot(i)).count();
        let mut homeless = Vec::new();
        for i in 0..part.slots.len() {
            let template = match part.slot_steps[i] {
                Step::Down(SlotOrigin::Own, _) => true,
                Step::Down(SlotOrigin::Layout, n) => n < template_layout,
                _ => false,
            };
            if template {
                if let Some(c) = part.slots[i] {
                    homeless.push((part.slot_steps[i], c));
                }
            } else {
                fresh.push_slot(part.slot_kinds[i], part.slot_origins[i], part.slots[i]);
            }
        }
        for (step, c) in homeless {
            let kind = kinds[&c];
            match fresh.slot_for_child(Some(step), kind) {
                Some(i) => fresh.slots[i] = Some(c),
                None => {
                    fresh.push_slot(kind, SlotOrigin::Layout, Some(c));
                }
            }
        }
        fresh.hp = fresh.max_hp();
        *part = fresh;
    }

    /// Heal a part to full HP (the caller pays `heal_cost`).
    pub fn heal(&mut self, id: PartId) {
        if let Some(p) = self.part_mut(id) {
            p.hp = p.max_hp();
        }
        self.refresh_alien_parts();
    }

    /// Add a part, filling the holder's first empty slot of the part's
    /// category or growing a new slot of that category. Only body
    /// generation grows slots; the player needs an empty slot.
    pub fn add(&mut self, part: Part, holder: Option<PartId>) -> PartId {
        if let Some(h) = holder {
            self.link(h, &part, SlotOrigin::Layout);
        }
        let id = part.id;
        // Bodies are built a part at a time, by the thousand: only look for
        // alien parts when this one can matter to them.
        let matters = part.is_alien() || part.category() == Category::Head;
        self.parts.push(part);
        if matters {
            self.refresh_alien_parts();
        }
        id
    }

    /// Put `part` (not yet in `parts`) in the holder's first empty slot of
    /// its category, or in a new slot of that category and `origin`.
    pub(super) fn link(&mut self, holder: PartId, part: &Part, origin: SlotOrigin) {
        let (id, kind) = (part.id, part.category());
        let holder = self.part_mut(holder).expect("holder in body");
        match holder.free_slot(kind) {
            Some(i) => holder.slots[i] = Some(id),
            None => {
                holder.push_slot(kind, origin, Some(id));
            }
        }
    }

    /// Add a head regrown by regrowth stumps to the player (`tick_regrowing_heads`): it
    /// fills the holder's first empty head slot, or the holder grows a
    /// slot for it that belongs to that head (`SlotOrigin::Regrown`): not
    /// part of the layout, never remembered, gone when the head comes off
    /// (Chig 2026-12-15 22:38).
    pub fn add_regrown(&mut self, part: Part, holder: PartId) -> PartId {
        self.link(holder, &part, SlotOrigin::Regrown);
        let id = part.id;
        self.parts.push(part);
        self.refresh_alien_parts();
        id
    }

    /// Remove every regrown-head slot (`SlotOrigin::Regrown`) that no
    /// longer holds a part of this body, and forget anything remembered
    /// for positions reached through a regrown slot that is gone (a slot
    /// bought on the regrown head, say), so nothing brings it back. Called
    /// after every way a part leaves a body: `sever`, `destroy`, `swap`,
    /// `upgrade` (all removal goes through `take` and `prune`).
    pub(super) fn drop_regrown_slots(&mut self) {
        let live: HashSet<PartId> = self.parts.iter().map(|p| p.id).collect();
        for p in self.parts.iter_mut() {
            for i in (0..p.slots.len()).rev() {
                if p.slot_origins[i] == SlotOrigin::Regrown && !p.slots[i].is_some_and(|c| live.contains(&c)) {
                    p.remove_slot(i);
                }
            }
        }
        // The memory is gone through every time, not only when a slot was
        // removed just now: a regrown slot also goes when the part it is
        // on leaves the body (the torso swapped, cut off or destroyed).
        let Some(mut memory) = self.memory.take() else { return };
        let through_regrown =
            |pos: &Position| pos.iter().rposition(|s| matches!(s, Step::Down(SlotOrigin::Regrown, _)));
        let live: HashSet<Position> = self
            .positions()
            .into_values()
            .filter_map(|pos| through_regrown(&pos).map(|k| pos[..=k].to_vec()))
            .collect();
        memory.retain(|pos, _| through_regrown(pos).is_none_or(|k| live.contains(&pos[..=k])));
        self.memory = Some(memory);
    }
}
