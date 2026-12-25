//! What only a graft room's table does to a body: a swap that keeps the old
//! part's acceptance, and changing the type of an empty slot. The table
//! itself is `game::graft_room`.

use super::*;

impl Part {
    /// Take over the acceptance of `from`, the part this one replaces, and
    /// its acceptance slot, in the same place and with what it holds.
    /// Returns what that slot holds.
    pub(super) fn take_acceptance(&mut self, from: &Part) -> Option<PartId> {
        let before = self.max_hp();
        self.acceptance = from.acceptance;
        // The part gains the extra max HP too, as in `add_acceptance`.
        self.hp += self.max_hp() - before;
        self.accepted_slot = from.accepted_slot;
        let i = from.slot_origins.iter().position(|o| *o == SlotOrigin::Accepted)?;
        self.push_slot_at(from.slot_kinds[i], SlotOrigin::Accepted, from.slot_steps[i], from.slots[i]);
        from.slots[i]
    }
}

impl Body {
    /// Why no careful graft can replace this part, whatever goes on, if so.
    pub fn careful_refusal(&self, old: PartId) -> Option<&'static str> {
        let Some(p) = self.part(old) else { return Some("no such part") };
        if p.category() == Category::Extra {
            return Some("extras have no acceptance to keep");
        }
        if p.is_alien() {
            return Some(ALIEN_HOLDS);
        }
        // Go by the slot too: a part that evolved keeps its slot at 0%.
        (p.acceptance <= 0.0 && !p.accepted_slot).then_some("it has no acceptance to keep yet")
    }

    /// `swap`, but the new part keeps all the old one's acceptance and its
    /// acceptance slot with what is in it (Chig). Refused where nothing
    /// would carry over, or the new part would find no slot.
    pub fn careful_swap(&mut self, old: PartId, new: Part) -> Result<Vec<Part>, &'static str> {
        if let Some(why) = self.careful_refusal(old) {
            return Err(why);
        }
        // A root part has no slot to say so, and `swap` takes anything there.
        if let Some(kind) = self.part(old).map(Part::category).filter(|k| *k != new.category()) {
            return Err(kind.only_takes());
        }
        let id = new.id;
        let mut trial = self.clone();
        let loose = trial.replace(old, new, true)?;
        if trial.part(id).is_none() {
            return Err("its slot goes with it, so the new head would have nowhere to go");
        }
        *self = trial;
        Ok(loose)
    }

    /// Why a slot can't be reshaped, if so.
    pub fn reshape_refusal(&self, holder: PartId, slot: usize) -> Option<&'static str> {
        let Some(p) = self.part(holder).filter(|p| slot < p.slots.len()) else { return Some("no such slot") };
        if p.slot_kinds[slot] == Category::Extra {
            return Some("extra slots can't be reshaped");
        }
        if p.slots[slot].is_some() {
            return Some("that slot is taken");
        }
        // Never empty, but it belongs to its head.
        (p.slot_origins[slot] == SlotOrigin::Regrown).then_some("that slot belongs to its head")
    }

    /// Whether a part's holder is a torso. A head there reaches it by the
    /// same step as a torso of its own (`Step::Core`), so what is
    /// remembered beyond that step may be the holder's.
    fn hangs_from_torso(&self, part: PartId) -> bool {
        self.parent(part).is_some_and(|h| h.category() == Category::Structural)
    }

    /// How many slots the body remembers for what used to grow in an empty
    /// slot. `reshape_slot` forgets them.
    pub fn remembered_beyond(&self, holder: PartId, slot: usize) -> usize {
        let (Some(p), Some(memory)) = (self.part(holder), &self.memory) else { return 0 };
        let Some(at) = self.positions().remove(&holder).filter(|_| slot < p.slots.len()) else { return 0 };
        let step = p.position_step(slot);
        if step == Step::Core && self.hangs_from_torso(holder) {
            return 0;
        }
        memory.iter().filter(|(pos, _)| step_beyond(pos, &at) == Some(step)).map(|(_, slots)| slots.len()).sum()
    }

    /// Turn an empty slot into one of type `kind`, for good: the body
    /// remembers it. A limb's own slot becomes a slot of the body, or it
    /// would leave with the limb. What used to grow in the slot is
    /// forgotten: a head shouldn't get back the slots bought on an arm.
    pub fn reshape_slot(&mut self, holder: PartId, slot: usize, kind: Category) -> Result<(), &'static str> {
        if let Some(why) = self.reshape_refusal(holder, slot) {
            return Err(why);
        }
        if !BUYABLE_SLOTS.contains(&kind) {
            return Err("no slot can be made into an extra slot");
        }
        let position = self.positions().remove(&holder);
        let on_torso = self.hangs_from_torso(holder);
        let p = self.part_mut(holder).ok_or("no such part")?;
        if p.slot_kinds[slot] == kind {
            return Err("it is that type already");
        }
        let steps = |p: &Part| (0..p.slots.len()).map(|i| p.position_step(i)).collect::<Vec<Step>>();
        let before = steps(p);
        let own_step = p.slot_steps[slot];
        p.slot_kinds[slot] = kind;
        if p.slot_origins[slot] == SlotOrigin::Own {
            p.slot_origins[slot] = SlotOrigin::Layout;
            p.slot_steps[slot] = p.next_step(SlotOrigin::Layout);
        }
        let after = steps(p);
        if let (Some(position), Some(memory)) = (position, self.memory.as_mut()) {
            if let Some(r) = memory.get_mut(&position).and_then(|m| m.iter_mut().find(|r| r.step == own_step)) {
                r.kind = kind;
            }
            let moves = (0..before.len())
                .filter(|&i| i == slot || before[i] != after[i])
                .filter(|&i| !(on_torso && before[i] == Step::Core))
                .map(|i| (before[i], (i != slot).then_some(after[i])))
                .collect();
            move_memory(memory, &position, &moves);
        }
        self.sync_memory();
        Ok(())
    }
}

/// The step after `at` in a position that goes on from there.
fn step_beyond(pos: &Position, at: &Position) -> Option<Step> {
    pos.strip_prefix(at.as_slice()).and_then(|rest| rest.first().copied())
}

/// Memory beyond `at` follows its slot: what lay through each step of
/// `moves` now lies through the step it maps to, or is forgotten (None).
/// Reshaping a slot of a head can change which one is its core.
fn move_memory(
    memory: &mut HashMap<Position, Vec<RememberedSlot>>,
    at: &Position,
    moves: &HashMap<Step, Option<Step>>,
) {
    let old = std::mem::take(memory);
    memory.extend(old.into_iter().filter_map(|(mut pos, slots)| {
        if let Some(to) = step_beyond(&pos, at).and_then(|step| moves.get(&step)) {
            pos[at.len()] = (*to)?;
        }
        Some((pos, slots))
    }));
}
