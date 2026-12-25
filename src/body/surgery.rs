//! Taking parts off, putting them on and damaging them.

use super::*;

impl Body {
    /// Remove one part (unlinking it from its holder) without pruning.
    pub(super) fn take(&mut self, id: PartId) -> Option<Part> {
        if let Some((h, i)) = self.holder_of(id) {
            self.part_mut(h).unwrap().slots[i] = None;
        }
        let idx = self.parts.iter().position(|p| p.id == id)?;
        Some(self.parts.remove(idx))
    }

    /// Keep only the connected group of parts with the most heads (ties go
    /// to the bigger group) and return everything else as loose parts. With
    /// no head left, every part is returned and the body is dead.
    pub(super) fn prune(&mut self) -> Vec<Part> {
        let ids: Vec<PartId> = self.parts.iter().map(|p| p.id).collect();
        let mut group_of: HashMap<PartId, usize> = HashMap::new();
        let mut groups: Vec<Vec<PartId>> = Vec::new();
        for &start in &ids {
            if group_of.contains_key(&start) {
                continue;
            }
            let g = groups.len();
            let mut members = vec![start];
            group_of.insert(start, g);
            let mut i = 0;
            while i < members.len() {
                let cur = members[i];
                for n in self.neighbours(cur) {
                    if self.part(n).is_some() && !group_of.contains_key(&n) {
                        group_of.insert(n, g);
                        members.push(n);
                    }
                }
                i += 1;
            }
            groups.push(members);
        }
        let heads = |g: &Vec<PartId>| g.iter().filter(|id| self.part(**id).is_some_and(|p| self.lives_by(p))).count();
        // A group with a real head wins over one held only by a hollow
        // part (batch 3): otherwise a lone grafted hollow extra, cut loose
        // from its head (an upgrade to a head with no extra slot), tied
        // with the head and kept the body, and the head fell off.
        let real_heads = |g: &Vec<PartId>| {
            g.iter().filter(|id| self.part(**id).is_some_and(|p| p.hp > 0 && p.category() == Category::Head)).count()
        };
        let keep = groups
            .iter()
            .enumerate()
            .filter(|(_, g)| heads(g) > 0)
            .max_by_key(|(_, g)| (real_heads(g), heads(g), g.len()))
            .map(|(i, _)| i);
        let (kept, dropped): (Vec<Part>, Vec<Part>) =
            std::mem::take(&mut self.parts).into_iter().partition(|p| Some(group_of[&p.id]) == keep);
        self.parts = kept;
        dropped.into_iter().map(Part::loose).collect()
    }

    /// Sever a part: it and anything no longer connected to a head fall off.
    /// Returns the loose parts, severed part first.
    pub fn sever(&mut self, id: PartId) -> Vec<Part> {
        let Some(part) = self.take(id) else { return Vec::new() };
        let mut out = vec![part.loose()];
        out.extend(self.prune());
        self.drop_regrown_slots();
        self.refresh_alien_parts();
        out
    }

    /// Destroy a part that ran out of HP (`is_spent`): it is gone for good (no loose
    /// part, no mulch). Anything no longer connected to a head falls off
    /// intact and is returned.
    pub fn destroy(&mut self, id: PartId) -> Vec<Part> {
        if self.take(id).is_none() {
            return Vec::new();
        }
        let out = self.prune();
        self.drop_regrown_slots();
        self.refresh_alien_parts();
        out
    }

    /// A loose limb under 1 HP (one the player lost while it was disabled)
    /// going onto a body whose limbs don't hold on comes back to 1 HP, or
    /// the first scratch would destroy it.
    pub(super) fn revive_grafted(&self, part: &mut Part) {
        if !self.limbs_hold {
            part.hp = part.hp.max(1);
        }
    }

    /// Put a loose part into an empty slot.
    pub fn attach(&mut self, holder: PartId, slot: usize, part: Part) -> Result<(), &'static str> {
        if self.part(part.id).is_some() {
            return Err("that part is already on you");
        }
        let mut part = part.emptied();
        self.revive_grafted(&mut part);
        let h = self.part_mut(holder).ok_or("no such part")?;
        match h.slots.get(slot) {
            None => return Err("no such slot"),
            Some(Some(_)) => return Err("that slot is taken"),
            Some(None) => {}
        }
        let kind = h.slot_kinds[slot];
        if kind != part.category() {
            return Err(kind.only_takes());
        }
        h.slots[slot] = Some(part.id);
        self.parts.push(part);
        self.sync_memory();
        self.refresh_alien_parts();
        Ok(())
    }

    /// Replace a part with a loose one. The new part must match the type of
    /// the slot the old one sat in (any part can replace the root). The old
    /// part's children move onto the new part's free slots of their own
    /// category; the old part and anything left unconnected come back as
    /// loose parts. Refused if it would leave the body without a head.
    ///
    /// A regrown head's own slot on the torso (`SlotOrigin::Regrown`) goes
    /// with the head (Chig 2026-12-15 22:38), so the new part can't take
    /// its place: it goes into a free head slot on the same holder if
    /// there is one, and otherwise is not grafted at all and comes back
    /// first among the loose parts ("falls off", as in `upgrade`), the old
    /// head's children with it.
    pub fn swap(&mut self, old: PartId, new: Part) -> Result<Vec<Part>, &'static str> {
        self.replace(old, new, false)
    }

    /// `swap`, and with `careful` the new part takes over the old one's
    /// acceptance (`Part::take_acceptance`; see `Body::careful_swap`).
    pub(super) fn replace(&mut self, old: PartId, new: Part, careful: bool) -> Result<Vec<Part>, &'static str> {
        if self.part(new.id).is_some() {
            return Err("that part is already on you");
        }
        if self.part(old).is_some_and(Part::is_alien) {
            return Err(ALIEN_HOLDS);
        }
        let mut new = new.emptied();
        self.revive_grafted(&mut new);
        let mut trial = self.clone();
        let holder = trial.holder_of(old);
        // The new part takes over the old one's position, so it gets the
        // slots remembered there before the children move over.
        let regrown_slot =
            holder.is_some_and(|(h, i)| trial.part(h).is_some_and(|p| p.slot_origins[i] == SlotOrigin::Regrown));
        if let (false, Some(memory), Some(pos)) = (regrown_slot, &trial.memory, trial.positions().get(&old)) {
            if let Some(remembered) = memory.get(pos) {
                new.restore_slots(remembered);
            }
        }
        let old_steps: HashMap<PartId, Step> = trial
            .part(old)
            .map(|p| (0..p.slots.len()).filter_map(|i| p.slots[i].map(|c| (c, p.slot_step(i)))).collect())
            .unwrap_or_default();
        if let Some(kind) = holder.and_then(|(h, i)| trial.slot_kind(h, i)) {
            if kind != new.category() {
                return Err(kind.only_takes());
            }
        }
        // The root has no slot, but a root head sits in a head slot all
        // the same: only another head can replace it (design changes 5).
        if holder.is_none()
            && trial.part(old).is_some_and(|p| p.category() == Category::Head)
            && new.category() != Category::Head
        {
            return Err(Category::Head.only_takes());
        }

        let mut children = trial.children(old);
        if careful {
            // Before the children move: what sits in the acceptance slot
            // needs that slot to go to.
            let kept = trial.part(old).and_then(|from| new.take_acceptance(from));
            children.retain(|c| Some(*c) != kept);
        }
        // Children leading to a head get the new part's slots first, then
        // bigger branches, so as little as possible falls off.
        children.sort_by_key(|c| {
            let branch = trial.branch(*c);
            let heads =
                branch.iter().filter(|id| trial.part(**id).is_some_and(|p| p.category() == Category::Head)).count();
            std::cmp::Reverse((heads, branch.len()))
        });
        let old_part = trial.take(old).ok_or("no such part")?.loose();
        // The regrown slot goes with the old head; the new part needs
        // another free slot of its kind on the same holder.
        let holder = match holder {
            Some((h, _)) if regrown_slot => {
                trial.drop_regrown_slots();
                match trial.part(h).and_then(|p| p.free_slot(new.category())) {
                    Some(i) => Some((h, i)),
                    None => {
                        let mut loose = vec![new, old_part];
                        loose.extend(trial.prune());
                        trial.drop_regrown_slots();
                        if !trial.is_alive() {
                            return Err("that would leave you without a head");
                        }
                        trial.sync_memory();
                        trial.refresh_alien_parts();
                        *self = trial;
                        return Ok(loose);
                    }
                }
            }
            other => other,
        };
        for c in children {
            let Some(kind) = trial.part(c).map(|p| p.category()) else { continue };
            // Same slot as before if the new part has it, so the child
            // keeps its position; otherwise any free slot of its kind.
            if let Some(i) = new.slot_for_child(old_steps.get(&c).copied(), kind) {
                new.slots[i] = Some(c);
            }
        }
        let new_id = new.id;
        if let Some((h, i)) = holder {
            trial.part_mut(h).unwrap().slots[i] = Some(new_id);
        }
        trial.parts.push(new);
        let mut loose = vec![old_part];
        loose.extend(trial.prune());
        if !trial.is_alive() {
            return Err("that would leave you without a head");
        }
        if trial.part(new_id).is_none() {
            return Err("the new part could not hold on to your head");
        }
        trial.drop_regrown_slots();
        trial.sync_memory();
        trial.refresh_alien_parts();
        *self = trial;
        Ok(loose)
    }

    /// The info-panel stats of one of this body's parts, with every bonus
    /// from where it sits. Empty if there is no such part.
    pub fn part_stats(&self, id: PartId) -> Vec<PartStat> {
        self.part(id).map(|p| part_stats_in(p, Some(self))).unwrap_or_default()
    }

    /// What the body would be after `swap(old, new)`, without changing
    /// it, for the swap comparison. None if the swap would be refused.
    pub fn preview_swap(&self, old: PartId, new: &Part) -> Option<Body> {
        self.preview(|b| b.swap(old, new.clone()))
    }

    /// `preview_swap` for a careful graft (`Body::careful_swap`).
    pub fn preview_careful_swap(&self, old: PartId, new: &Part) -> Option<Body> {
        self.preview(|b| b.careful_swap(old, new.clone()))
    }

    fn preview(&self, swap: impl FnOnce(&mut Body) -> Result<Vec<Part>, &'static str>) -> Option<Body> {
        let mut trial = self.clone();
        swap(&mut trial).ok()?;
        trial.refresh_disabled();
        Some(trial)
    }

    /// A part and everything hanging off it.
    pub fn branch(&self, id: PartId) -> Vec<PartId> {
        let mut out = vec![id];
        let mut i = 0;
        while i < out.len() {
            out.extend(self.children(out[i]));
            i += 1;
        }
        out
    }

    /// Damage a part. Returns true if that destroys it (`is_spent`).
    pub fn damage(&mut self, id: PartId, amount: i32) -> bool {
        if let Some(p) = self.part_mut(id) {
            p.hp -= amount;
        }
        self.refresh_alien_parts();
        self.is_spent(id)
    }
}
