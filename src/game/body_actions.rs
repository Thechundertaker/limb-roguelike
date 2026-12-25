//! The player's changes to their body: grafting, growing, healing, evolving.

use super::*;

impl Game {
    /// Graft a loose part into a slot.
    pub(super) fn graft(&mut self, holder: PartId, slot: usize, source: Source) -> Result<Option<i32>, String> {
        let body = &self.player().body;
        let occupant = body.part(holder).and_then(|h| h.slots.get(slot)).ok_or("There is no such slot.")?;
        if let Some(old) = *occupant {
            return self.player_action_cost(Action::Replace { part: old, source });
        }
        let part = self.take_source(source)?;
        let name = part.name();
        if let Some(why) = self.slot_mismatch(holder, slot, &part) {
            self.return_source(source, part);
            return Err(why);
        }
        if let Err(why) = self.actors[0].body.attach(holder, slot, part.clone()) {
            self.return_source(source, part);
            return Err(format!("You can't: {why}."));
        }
        let holder_name = self.player().body.part(holder).map_or("", |p| p.name());
        self.message(format!("You graft the {name} onto your {holder_name}."));
        self.cue_own(Sound::Change(Change::Graft));
        Ok(Some(ATTACH_COST))
    }

    /// Tear off a part and graft a loose one in its place.
    pub(super) fn swap_part(&mut self, part: PartId, source: Source) -> Result<Option<i32>, String> {
        let old_name = self.player().body.part(part).ok_or("That part is gone.")?.name();
        let cost = swap_cost(&self.player().body); // the part that makes it quick may be the one coming off
        let takes = if cost == TURN { "1 turn".to_string() } else { format!("{} turns", cost / TURN) };
        let (new, new_name) = self.swap_in(part, source, Body::swap)?;
        if self.player().body.part(new).is_some() {
            self.message(format!("You tear off your {old_name} and graft on the {new_name}. ({takes})"));
        } else {
            // A regrown head's slot goes with it (`Body::swap`).
            self.message(format!(
                "You tear off your {old_name}. Its slot withers away with it, so the {new_name} has nowhere to go. ({takes})"
            ));
        }
        Ok(Some(cost))
    }

    /// Put a loose part in the place of one of the player's with `swap`, and
    /// stash what comes off. Returns the new part's id and name. A refusal
    /// leaves everything where it was.
    pub(super) fn swap_in(
        &mut self,
        part: PartId,
        source: Source,
        swap: fn(&mut Body, PartId, Part) -> Result<Vec<Part>, &'static str>,
    ) -> Result<(PartId, &'static str), String> {
        let new = self.take_source(source)?;
        if let Some((holder, slot)) = self.player().body.holder_of(part) {
            if let Some(why) = self.slot_mismatch(holder, slot, &new) {
                self.return_source(source, new);
                return Err(why);
            }
        }
        match swap(&mut self.actors[0].body, part, new.clone()) {
            Ok(loose) => {
                self.cue_own(Sound::Change(Change::Swap));
                for p in loose {
                    self.stash(p);
                }
                Ok((new.id, new.name()))
            }
            Err(why) => {
                self.return_source(source, new);
                Err(format!("You can't: {why}."))
            }
        }
    }

    /// Move a limb between upper and lower. Free.
    pub(super) fn set_limb_pos(&mut self, part: PartId, pos: LimbPos) -> Result<Option<i32>, String> {
        let p = self.actors[0].body.part_mut(part).ok_or("That part is gone.")?;
        if p.category() != Category::Limb {
            return Err("Only limbs have upper and lower positions.".to_string());
        }
        p.pos = pos;
        let name = p.name();
        self.message(format!("Your {name} is now in {} slot.", floors::with_article(pos.name())));
        Ok(None)
    }

    /// Heal one part with mulch.
    pub(super) fn heal_part(&mut self, part: PartId) -> Result<Option<i32>, String> {
        let p = self.player().body.part(part).ok_or("That part is gone.")?;
        let name = p.name();
        if p.hp >= p.max_hp() {
            return Err(format!("Your {name} is already at full HP."));
        }
        if self.rot_blocks_mulch(0, part) {
            return Err(format!("Your {name} is rotting; mulch won't take until the rot is gone."));
        }
        let cost = p.heal_cost();
        if self.mulch < cost {
            return Err(format!("Healing your {name} needs {cost} mulch; you have {}.", self.mulch));
        }
        self.mulch -= cost;
        self.actors[0].body.heal(part);
        self.message(format!("You pack {cost} mulch into your {name}. It heals to full."));
        self.cue_own(Sound::Change(Change::Heal));
        Ok(Some(HEAL_COST))
    }

    /// Grow a new slot with mulch.
    pub(super) fn buy_slot(&mut self, part: PartId, kind: Category) -> Result<Option<i32>, String> {
        let p = self.player().body.part(part).ok_or("That part is gone.")?;
        let name = p.name();
        let category = p.category();
        let cost = self.player().body.slot_cost(part, kind).ok_or_else(|| match category {
            Category::Appendage => format!("Appendages can't grow slots, so your {name} can't."),
            Category::Extra => format!("Extras can't grow slots, so your {name} can't."),
            _ if kind == Category::Extra => "Extra slots can't be bought; they come from acceptance.".to_string(),
            _ => format!("Your {name} can't grow a slot."),
        })?;
        if self.mulch < cost {
            return Err(format!(
                "A new {} slot on your {name} needs {cost} mulch; you have {}.",
                kind.name(),
                self.mulch
            ));
        }
        self.actors[0].body.grow_slot(part, kind).map_err(|why| format!("You can't: {why}."))?;
        self.mulch -= cost;
        self.message(format!("You feed {cost} mulch to your {name}. It grows a new {} slot.", kind.name()));
        self.cue_own(Sound::Change(Change::Grow));
        Ok(Some(GROW_SLOT_COST))
    }

    /// Heal every hurt part that takes mulch.
    pub(super) fn heal_every_part(&mut self) -> Result<Option<i32>, String> {
        let damaged = self.player().body.damaged_parts().len();
        if damaged == 0 {
            return Err("Every part of you is already at full HP.".to_string());
        }
        // Rotting parts can't be healed with mulch (elements handoff).
        let parts = self.heal_all_parts();
        if parts.is_empty() {
            return Err("Your only hurt parts are rotting; mulch won't take until the rot is gone.".to_string());
        }
        let skipped = damaged - parts.len();
        let cost = self.heal_all_cost_now();
        if self.mulch < cost {
            return Err(format!("Healing every part needs {cost} mulch; you have {}.", self.mulch));
        }
        let n = parts.len();
        self.mulch -= cost;
        for p in parts {
            self.actors[0].body.heal(p);
        }
        let what = if n == 1 { "your one hurt part".to_string() } else { format!("all {n} hurt parts") };
        let rot = match skipped {
            0 => String::new(),
            1 => " Your rotting part takes none.".to_string(),
            n => format!(" Your {n} rotting parts take none."),
        };
        self.message(format!("You spread {cost} mulch over {what}. They heal to full.{rot}"));
        self.cue_own(Sound::Change(Change::Heal));
        Ok(Some(HEAL_ALL_COST))
    }

    /// Grow a random basic part in an empty slot.
    pub(super) fn grow_part(&mut self, holder: PartId, slot: usize) -> Result<Option<i32>, String> {
        let body = &self.player().body;
        let holder_name = body.part(holder).ok_or("That part is gone.")?.name();
        let kind = match body.part(holder).and_then(|h| h.slots.get(slot).map(|o| (o, h.slot_kinds[slot]))) {
            None => return Err("There is no such slot.".to_string()),
            Some((Some(_), _)) => return Err("That slot is taken.".to_string()),
            Some((None, kind)) => kind,
        };
        let options = body::basic_parts(kind);
        let Some(cost) = body::grow_cost(kind) else {
            return Err(format!("No basic part can grow in {} slot.", kind.with_article()));
        };
        if self.mulch < cost {
            return Err(format!("Growing a part here needs {cost} mulch; you have {}.", self.mulch));
        }
        let def = self.pick(&options);
        let part = Part::grown(self.ids.next(), def);
        self.actors[0].body.attach(holder, slot, part).map_err(|why| format!("You can't: {why}."))?;
        self.mulch -= cost;
        self.message(format!(
            "You feed {cost} mulch to your {holder_name}. {} grows out of it.",
            capitalised(&floors::with_article(def.name))
        ));
        self.cue_own(Sound::Change(Change::Grow));
        Ok(Some(GROW_PART_COST))
    }

    /// Evolve a part into a random one of its upgrades.
    pub(super) fn evolve_part(&mut self, part: PartId) -> Result<Option<i32>, String> {
        let cost = self.evolve_cost(part)?;
        let options = self.player().body.part(part).map(|p| p.def.upgrade_options()).unwrap_or_default();
        let to = self.pick(&options);
        self.evolve_into(part, to, cost)?;
        Ok(Some(UPGRADE_PART_COST))
    }

    /// The mulch it takes to evolve a part of the player's, or why it can't.
    pub fn evolve_cost(&self, part: PartId) -> Result<u32, String> {
        let p = self.player().body.part(part).ok_or("That part is gone.")?;
        let name = p.name();
        let Some(cost) = p.upgrade_price() else {
            return Err(format!("Your {name} can't be upgraded any further."));
        };
        if let Some(why) = p.evolve_refusal() {
            return Err(format!("Evolving your {name} {why}."));
        }
        if self.mulch < cost {
            return Err(format!("Upgrading your {name} needs {cost} mulch; you have {}.", self.mulch));
        }
        Ok(cost)
    }

    /// Evolve a part into `to`, one of its upgrades, for `cost` mulch.
    pub(super) fn evolve_into(&mut self, part: PartId, to: &'static body::PartDef, cost: u32) -> Result<(), String> {
        let name = self.player().body.part(part).ok_or("That part is gone.")?.name();
        let loose = self.actors[0].body.upgrade(part, to).map_err(|why| format!("You can't: {why}."))?;
        self.mulch -= cost;
        self.message(format!(
            "You feed {cost} mulch to your {name}. It reshapes into {}.",
            floors::with_article(to.name)
        ));
        self.cue_own(Sound::Change(Change::Evolve));
        for p in loose {
            self.message(format!("Your {} falls off.", p.name()));
            self.stash(p);
        }
        Ok(())
    }

    /// Turn a loose part into mulch.
    pub(super) fn mulch_part(&mut self, source: Source) -> Result<Option<i32>, String> {
        if let Some(p) = self.peek_part(source).filter(|p| p.is_alien()) {
            return Err(format!("The {} won't rot: it gives no mulch.", p.name()));
        }
        let mut part = self.take_source(source)?;
        let amount = part.spare_mulch_value();
        for a in part.take_worn() {
            self.message(format!("You take the {} off it first.", a.label()));
            self.stash_gear(a);
        }
        self.mulch += amount;
        self.message(format!("You mulch the {} into {amount} mulch.", part.name()));
        self.cue_own(Sound::Handling(Handling::Mulch));
        Ok(Some(MULCH_PART_COST))
    }
}
