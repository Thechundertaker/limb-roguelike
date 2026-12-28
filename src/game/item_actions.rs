//! The player's steps, attacks and actions with items.

use super::*;

impl Game {
    /// Step to the next tile, or attack who stands there.
    pub(super) fn step_or_bump(&mut self, dx: i32, dy: i32) -> Result<Option<i32>, String> {
        let me = self.player().pos;
        let target = (me.0 + dx, me.1 + dy);
        if let Some(enemy) = self.actor_at(target).map(|a| a.id) {
            // Prison: the chains of a prisoner.
            if let Some(r) = self.work_on_chains(enemy) {
                return r;
            }
            // Allies: bumping one swaps places.
            if let Some(r) = self.ally_swap(enemy) {
                return r;
            }
            if !self.bump(0, self.index_of(enemy).unwrap()) {
                return Err(self.no_bump_reason());
            }
            return Ok(Some(self.swing_cost()));
        }
        // Something of a boss's arena that gives way.
        if self.work_on_arena(target) {
            return Ok(Some(TURN));
        }
        if self.work_on_machine(target) {
            return Ok(Some(TURN));
        }
        if self.read_camera(target) {
            // It has had its say, and nothing was refused.
            return Err(String::new());
        }
        if !self.can_step(0, target) {
            return Err(self.step_refusal(target));
        }
        self.actors[0].pos = target;
        self.cue_step();
        self.gather_mulch();
        let here = self.items_at(target).len();
        let gear: Vec<String> = self.gear_at(target).iter().map(|g| g.label()).collect();
        if here > 0 || !gear.is_empty() {
            let mut what = Vec::new();
            if here > 0 {
                what.push(format!("{here} loose part{}", if here == 1 { "" } else { "s" }));
            }
            if gear.len() > 3 {
                what.push(format!("{} pieces of gear", gear.len()));
            } else {
                what.extend(gear);
            }
            self.message(format!("Here: {}. G picks up, Tab grafts and equips.", what.join(", ")));
        }
        if self.map.tile(target.0, target.1) == Tile::Stairs {
            // Say how to use the stairs, or why they won't open.
            self.message(self.stairs_line());
        }
        self.special_step();
        Ok(Some(TURN))
    }

    /// One chosen attack, aimed at a part or not.
    pub(super) fn aimed_attack(
        &mut self,
        target: u32,
        attack: usize,
        aim: Option<PartId>,
    ) -> Result<Option<i32>, String> {
        let def = self.index_of(target).ok_or("Nothing there.")?;
        // Item hits: a reach weapon strikes 2 tiles off.
        if !self.attack_in_reach(0, def, attack) {
            return Err("That is out of reach.".to_string());
        }
        let source = self.player().body.attacks().get(attack).map(|a| a.source);
        let source = source.ok_or("You no longer have that attack.")?;
        if let Some(why) = self.oath_refusal(source) {
            return Err(why);
        }
        if aim.is_some_and(|id| self.actors[def].body.part(id).is_none()) {
            return Err("That part is gone.".to_string());
        }
        if let Some(why) = self.aim_refusal(def, aim) {
            return Err(why);
        }
        self.attack(0, def, attack, aim);
        Ok(Some(self.swing_cost()))
    }

    /// Pick up everything on this tile that fits.
    pub(super) fn pick_up(&mut self) -> Result<Option<i32>, String> {
        // A vault's prize first; the rest of the tile next time.
        if let Some(r) = self.take_prize() {
            return r;
        }
        if self.pocket_the_compass() {
            return Ok(Some(TURN));
        }
        let pos = self.player().pos;
        if self.items_at(pos).is_empty() && self.gear_at(pos).is_empty() && self.consumables_at(pos).is_empty() {
            return Err("There is nothing here.".to_string());
        }
        if !self.player().body.can_carry() {
            return Err(
                "You have nothing to carry with. Graft and equip straight from the floor instead (Tab).".to_string()
            );
        }
        let mut taken = Vec::new();
        let mut i = 0;
        while i < self.floor.len() && self.carried() < self.capacity() {
            if self.floor[i].0 == pos {
                let (_, part) = self.floor.remove(i);
                taken.push(part.name().to_string());
                self.inventory.push(part);
            } else {
                i += 1;
            }
        }
        let mut i = 0;
        while i < self.floor_gear.len() {
            let fits =
                self.carried() < self.capacity() || self.gear.iter().any(|g| g.stacks_with(&self.floor_gear[i].1));
            if self.floor_gear[i].0 == pos && fits {
                let (_, g) = self.floor_gear.remove(i);
                taken.push(g.label());
                self.stash_gear(g);
            } else {
                i += 1;
            }
        }
        let mut i = 0;
        while i < self.floor_consumables.len() {
            if self.floor_consumables[i].0 != pos {
                i += 1;
                continue;
            }
            let c = self.floor_consumables.remove(i).1;
            // A partial fit takes what fits and leaves the rest.
            let left = self.stash_consumable(c).err();
            let took = c.count - left.map_or(0, |l| l.count);
            if took > 0 {
                taken.push(self.lore.name(&crate::consumables::Consumable { count: took, ..c }));
            }
            if let Some(back) = left {
                self.floor_consumables.insert(i, (pos, back));
                i += 1;
            }
        }
        if taken.is_empty() {
            return Err("Your inventory is full.".to_string());
        }
        self.message(format!("You pick up: {}.", taken.join(", ")));
        self.cue_own(Sound::Handling(Handling::Handle));
        Ok(Some(PICKUP_COST))
    }

    /// Take gear off, into the pack if it fits.
    pub(super) fn unequip(&mut self, gear: GearId) -> Result<Option<i32>, String> {
        let g = self.take_equipped(gear).ok_or("You aren't using that.")?;
        let label = g.label();
        self.cue_own(Sound::Handling(cues::equip_sound(&g)));
        let to = if self.stash_gear(g) { "into your pack" } else { "onto the floor" };
        self.message(format!("You put the {label} {to}."));
        Ok(Some(UNEQUIP_COST))
    }

    /// Put something down on this tile.
    pub(super) fn drop_thing(&mut self, thing: Thing) -> Result<Option<i32>, String> {
        let pos = self.player().pos;
        match thing {
            Thing::Part(Source::Inventory(i)) => {
                let part = self.take_source(Source::Inventory(i))?;
                self.message(format!("You drop the {}.", part.name()));
                self.floor.push((pos, part));
            }
            Thing::Gear(GearSource::Inventory(i)) => {
                let g = self.take_gear(GearSource::Inventory(i))?;
                self.message(format!("You drop the {}.", g.label()));
                self.floor_gear.push((pos, g));
            }
            Thing::Equipped(id) => {
                let g = self.take_equipped(id).ok_or("You aren't using that.")?;
                self.message(format!("You drop the {}.", g.label()));
                self.floor_gear.push((pos, g));
            }
            Thing::Consumable(ConsumableSource::Inventory(i)) => {
                if i >= self.consumables.len() {
                    return Err("You don't have that.".to_string());
                }
                let c = self.consumables.remove(i);
                self.message(format!("You drop the {}.", self.lore.name(&c)));
                self.drop_consumable_at(pos, c);
            }
            Thing::Part(Source::Floor(_))
            | Thing::Gear(GearSource::Floor(_))
            | Thing::Consumable(ConsumableSource::Floor(_)) => return Err("That is already on the floor.".to_string()),
        }
        self.cue_own(Sound::Handling(Handling::Handle));
        Ok(Some(DROP_COST))
    }
}
