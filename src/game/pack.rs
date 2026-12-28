//! Items on the floor and in the pack, and equipping them.

use super::*;

impl Game {
    /// Loose parts on a tile, in the order `Source::Floor` indexes them.
    pub fn items_at(&self, pos: (i32, i32)) -> Vec<&Part> {
        self.floor.iter().filter(|(p, _)| *p == pos).map(|(_, part)| part).collect()
    }

    /// Gear on a tile, in the order `GearSource::Floor` indexes them.
    pub fn gear_at(&self, pos: (i32, i32)) -> Vec<&Gear> {
        self.floor_gear.iter().filter(|(p, _)| *p == pos).map(|(_, g)| g).collect()
    }

    /// The player's inventory capacity (`Body::carry_capacity`).
    pub fn capacity(&self) -> usize {
        self.player().body.carry_capacity() + self.thieving_crop_slots() // player stealth: thieving crop
    }

    /// Inventory slots in use: spare parts and gear stacks alike.
    pub fn carried(&self) -> usize {
        self.inventory.len() + self.gear.len() + self.consumables.len()
    }

    /// The loose part a source points at, without taking it.
    pub fn peek_part(&self, source: Source) -> Option<&Part> {
        match source {
            Source::Inventory(i) => self.inventory.get(i),
            Source::Floor(i) => self.items_at(self.player().pos).get(i).copied(),
        }
    }

    /// The gear a source points at, without taking it.
    pub(super) fn peek_gear(&self, source: GearSource) -> Option<&Gear> {
        match source {
            GearSource::Inventory(i) => self.gear.get(i),
            GearSource::Floor(i) => self.gear_at(self.player().pos).into_iter().nth(i),
        }
    }

    /// Remove gear from the inventory or the player's tile.
    pub(super) fn take_gear(&mut self, source: GearSource) -> Result<Gear, String> {
        match source {
            GearSource::Inventory(i) => {
                if i < self.gear.len() {
                    Ok(self.gear.remove(i))
                } else {
                    Err("You don't have that.".to_string())
                }
            }
            GearSource::Floor(i) => {
                let idx = nth_at(&self.floor_gear, self.player().pos, i).ok_or("That isn't here.")?;
                if self.floor_gear[idx].1.is_compass() {
                    // Only `pick_up` shows what it is.
                    return Err("It won't do as a weapon.".to_string());
                }
                Ok(self.floor_gear.remove(idx).1)
            }
        }
    }

    /// Undo `take_gear` after a refused equip.
    pub(super) fn return_gear(&mut self, source: GearSource, g: Gear) {
        match source {
            GearSource::Inventory(i) => self.gear.insert(i.min(self.gear.len()), g),
            GearSource::Floor(_) => self.floor_gear.push((self.player().pos, g)),
        }
    }

    /// Put gear into the inventory (ammo joins a matching stack without
    /// needing a slot) if there is room, else on the player's tile.
    /// Returns true if it went into the inventory.
    pub(super) fn stash_gear(&mut self, g: Gear) -> bool {
        if let Some(stack) = self.gear.iter_mut().find(|s| s.stacks_with(&g)) {
            stack.count += g.count;
            return true;
        }
        if self.carried() < self.capacity() {
            self.gear.push(g);
            true
        } else {
            let pos = self.player().pos;
            self.floor_gear.push((pos, g));
            false
        }
    }

    /// After any player action: gear the hands can no longer hold (a hand
    /// moved to a lower slot or swapped away) goes to the inventory or the
    /// floor, then anything over the inventory capacity drops.
    pub(super) fn settle_player(&mut self) {
        // Item generation: whatever is now worn or held is identified.
        self.learn_equipped();
        self.note_limbs(0);
        for g in self.actors[0].body.check_grips() {
            let label = g.label();
            let to = if self.stash_gear(g) { "into your pack" } else { "on the floor" };
            self.message(format!("Your hands can't hold the {label} any more: it goes {to}."));
        }
        self.settle_inventory();
    }

    /// Work out which of the player's limbs are disabled
    /// (`Body::refresh_disabled`) and log any change. Called wherever their
    /// HP or shape may have changed. A creature (`idx`, which a cut may
    /// have removed) only has its alien parts to look after, in silence.
    pub(crate) fn note_limbs(&mut self, idx: usize) {
        if idx != 0 || self.state != RunState::Playing {
            if let Some(a) = self.actors.get_mut(idx).filter(|a| !a.is_player()) {
                a.body.refresh_disabled();
                self.note_broken_parts(idx);
            }
            return;
        }
        let (stopped, started) = self.actors[0].body.refresh_disabled();
        if !stopped.is_empty() {
            self.cue_warning(cues::Warning::Disabled);
        }
        for (ids, one, many) in [(stopped, "is disabled", "are disabled"), (started, "works again", "work again")] {
            let names: Vec<&str> =
                ids.iter().filter_map(|id| self.actors[0].body.part(*id)).map(|p| p.name()).collect();
            let line = match names.as_slice() {
                [] => continue,
                [name] => format!("Your {name} {one}."),
                [most @ .., last] => format!("Your {} and {last} {many}.", most.join(", ")),
            };
            self.message(line);
        }
        self.read_alien_parts();
    }

    /// Drop what no longer fits in the inventory, newest gear first, then
    /// newest parts (GUESS).
    pub(super) fn settle_inventory(&mut self) {
        let pos = self.player().pos;
        let mut dropped = Vec::new();
        while self.carried() > self.capacity() {
            if let Some(g) = self.gear.pop() {
                dropped.push(g.label());
                self.floor_gear.push((pos, g));
            } else if let Some(p) = self.inventory.pop() {
                dropped.push(p.name().to_string());
                self.floor.push((pos, p));
            } else if let Some(c) = self.consumables.pop() {
                dropped.push(self.lore.name(&c));
                self.drop_consumable_at(pos, c);
            } else {
                break;
            }
        }
        if !dropped.is_empty() {
            self.message(format!("You can't carry it all any more and drop: {}.", dropped.join(", ")));
        }
    }

    /// Take gear off the player's body by id: held gear, a launcher's
    /// loaded ammo, or worn armour.
    pub(super) fn take_equipped(&mut self, id: GearId) -> Option<Gear> {
        let body = &mut self.actors[0].body;
        if let Some(g) = body.release(id) {
            return Some(g);
        }
        for grip in body.grips.iter_mut() {
            if grip.gear.loaded.as_ref().is_some_and(|l| l.id == id) {
                return grip.gear.loaded.take().map(|b| *b);
            }
        }
        body.take_worn(id)
    }

    /// The parts of the player's body that a piece of gear could go on
    /// with `Action::Equip`: hands for weapons and launchers, parts of the
    /// right category for armour, hands holding a matching launcher for
    /// ammo. Empty if the source is gone.
    pub fn equip_targets(&self, source: GearSource) -> Vec<PartId> {
        let Some(g) = self.peek_gear(source) else { return Vec::new() };
        let body = &self.player().body;
        if g.def.holdable() {
            return body.hands().into_iter().filter(|h| body.hands_for(*h, g.size()).is_ok()).collect();
        }
        if g.armour().is_some() {
            return body.parts.iter().filter(|p| body.wear_check(p.id, g).is_ok()).map(|p| p.id).collect();
        }
        if let Some(ammo) = item_ranged::ammo_def(g) {
            return body
                .grips
                .iter()
                .filter(|grip| body.grip_works(grip) && grip.gear.def.launcher.is_some_and(|l| l.ammo == ammo.kind))
                .map(|grip| grip.hands[0])
                .collect();
        }
        Vec::new()
    }

    /// Stash gear that an equip pushed out and say where it went.
    pub(super) fn stash_freed(&mut self, g: Gear) {
        let l = g.label();
        let to = if self.stash_gear(g) { "into your pack" } else { "on the floor" };
        self.message(format!("The {l} goes {to}."));
    }

    /// Undo `take_gear` for an equip the body refused, giving the refusal.
    pub(super) fn equip_refused(&mut self, source: GearSource, g: Gear, why: &str) -> String {
        self.return_gear(source, g);
        format!("You can't: {why}.")
    }

    /// `Action::Equip`.
    pub(super) fn equip(&mut self, source: GearSource, on: PartId) -> Result<(), String> {
        let g = self.take_gear(source)?;
        let label = g.label();
        let on_name = self.player().body.part(on).map_or("", |p| p.name());
        let sound = cues::equip_sound(&g);
        if g.def.holdable() {
            let id = g.id;
            let freed = self.actors[0].body.hold(on, g).map_err(|(g, why)| self.equip_refused(source, g, why))?;
            let n = self.player().body.grip_with(id).map_or(1, |g| g.hands.len());
            let hands = if n == 1 { format!("your {on_name}") } else { format!("{n} hands") };
            self.message(format!("You take the {label} in {hands}."));
            self.cue_own(Sound::Handling(sound));
            for f in freed {
                self.stash_freed(f);
            }
        } else if g.def.armour.is_some() {
            let old = self.actors[0].body.wear(on, g).map_err(|(g, why)| self.equip_refused(source, g, why))?;
            self.message(format!("You put the {label} on your {on_name}."));
            self.cue_own(Sound::Handling(sound));
            if let Some(old) = old {
                self.stash_freed(old);
            }
        } else if let Some(ammo) = item_ranged::ammo_def(&g) {
            let body = &mut self.actors[0].body;
            let grip = body
                .grips
                .iter_mut()
                .find(|grip| grip.hands[0] == on && grip.gear.def.launcher.is_some_and(|l| l.ammo == ammo.kind));
            let Some(grip) = grip else {
                self.return_gear(source, g);
                return Err(format!("You can't: that hand holds nothing that shoots {}.", ammo.kind.plural()));
            };
            let launcher = grip.gear.name();
            // Loading again also does a crossbow's reload.
            grip.gear.reloading = false;
            let old = match grip.gear.loaded.take() {
                Some(mut l) if l.stacks_with(&g) => {
                    l.count += g.count;
                    grip.gear.loaded = Some(l);
                    None
                }
                old => {
                    grip.gear.loaded = Some(Box::new(g));
                    old
                }
            };
            self.message(format!("You load the {label} into your {launcher}."));
            self.cue_own(Sound::Handling(Handling::Reload));
            if let Some(old) = old {
                self.stash_freed(*old);
            }
        } else {
            self.return_gear(source, g);
            return Err("You can't equip that.".to_string());
        }
        Ok(())
    }
}
