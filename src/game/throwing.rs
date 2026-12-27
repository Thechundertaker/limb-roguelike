//! Shooting and throwing.

use super::*;

impl Game {
    /// The hand that throws: the one with the best accuracy (GUESS: any
    /// hand can throw, even one that holds something).
    pub(super) fn throwing_hand(&self) -> Option<PartId> {
        let body = &self.player().body;
        body.hands().into_iter().max_by(|a, b| body.accuracy_from(*a).total_cmp(&body.accuracy_from(*b)))
    }

    /// The thrown attack for a part: its own attack's damage, or half its
    /// size (rounded up, min 1) blunt; size is the part's size; default
    /// throw range for that size.
    pub(super) fn part_throw(&self, hand: PartId, part: &Part) -> Attack {
        let (damage, kind) = match &part.def.attack {
            Some(a) => (a.damage, a.damage_type()),
            None => {
                let d = ((part.def.size + 1) / 2).max(1);
                ((d, d), DamageType::Blunt)
            }
        };
        Attack {
            source: hand,
            source_name: part.name(),
            verb: THROW_VERB,
            damage,
            size: part.def.size,
            accuracy: self.player().body.accuracy_from(hand).round() as i32,
            damage_type: kind,
            element: part.def.attack_element(),
            weapon: None,
            helpers: Vec::new(),
            range: Some(items::default_throw_range(part.def.size)),
        }
    }

    /// The thrown attack for a consumable: size 1, the default throw range
    /// for size 1. A potion deals no damage (it shatters: `Game::shatter`);
    /// an organ is a plain 1 damage blunt object. GUESS.
    pub(super) fn consumable_throw(&self, hand: PartId, c: &crate::consumables::Consumable) -> Attack {
        self.consumable_throw_by(self.player(), hand, c)
    }

    /// `consumable_throw` for any actor.
    pub(super) fn consumable_throw_by(&self, who: &Actor, hand: PartId, c: &crate::consumables::Consumable) -> Attack {
        let damage = if c.is_potion() { (0, 0) } else { (1, 1) };
        Attack {
            source: hand,
            source_name: crate::mutate::intern(&self.lore.name(c)),
            verb: THROW_VERB,
            damage,
            size: 1,
            accuracy: who.body.accuracy_from(hand).round() as i32,
            damage_type: DamageType::Blunt,
            element: None,
            weapon: None,
            helpers: Vec::new(),
            range: Some(items::default_throw_range(1)),
        }
    }

    /// The thrown attack for gear: `GearDef::thrown_damage`, the melee
    /// attack size if it has one (else its size class), its throw range
    /// and its melee accuracy bonus.
    pub(super) fn gear_throw(&self, hand: PartId, g: &Gear) -> Attack {
        self.gear_throw_by(self.player(), hand, g)
    }

    /// `gear_throw` for any actor.
    pub(super) fn gear_throw_by(&self, who: &Actor, hand: PartId, g: &Gear) -> Attack {
        let (damage, kind) = g.thrown_damage();
        let size = g.melee().map_or(g.size(), |m| m.size);
        let bonus = g.melee().map_or(0, |m| m.accuracy);
        Attack {
            source: hand,
            source_name: g.base_name(),
            verb: THROW_VERB,
            damage,
            size,
            accuracy: who.body.accuracy_from(hand).round() as i32 + bonus,
            damage_type: kind,
            element: g.attack_element(),
            weapon: Some(g.id),
            helpers: Vec::new(),
            range: Some(g.throw_range()),
        }
    }

    /// Every ranged attack the player can make right now: throwing each
    /// carried part and gear and each held item, firing each loaded
    /// launcher, and natural ranged attacks. Throwing needs a hand.
    pub fn shot_options(&self) -> Vec<ShotOption> {
        let body = &self.player().body;
        let mut out = Vec::new();
        for atk in body.ranged_attacks() {
            let (shot, label) = match atk.weapon.and_then(|w| body.grip_with(w)) {
                Some(grip) => (Shot::Fire(grip.gear.id), format!("{} {}", atk.verb, grip.gear.label())),
                // Abilities: a natural shot set to Disabled is not offered.
                None if !self.natural_shot_allowed(atk.source) => continue,
                None => (
                    Shot::Natural(atk.source),
                    format!(
                        "{} ({}){}",
                        body.attack_text(&atk, atk.verb),
                        atk.source_name,
                        self.charge_note(self.player(), atk.source)
                    ),
                ),
            };
            out.push(ShotOption { shot, label, attack: atk });
        }
        // Creature batch 3: telekinesis flings what lies within reach.
        out.extend(self.telekinesis_shot_options());
        if let Some(hand) = self.throwing_hand() {
            for grip in body.grips.iter().filter(|g| body.grip_works(g)) {
                let attack = self.gear_throw(grip.hands[0], &grip.gear);
                let shot = Shot::Throw(Thing::Equipped(grip.gear.id));
                out.push(ShotOption { shot, label: format!("throw your held {}", grip.gear.name()), attack });
            }
            for (i, g) in self.gear.iter().enumerate() {
                let attack = self.gear_throw(hand, g);
                let shot = Shot::Throw(Thing::Gear(GearSource::Inventory(i)));
                out.push(ShotOption { shot, label: format!("throw {}", g.label()), attack });
            }
            for (i, p) in self.inventory.iter().enumerate() {
                let attack = self.part_throw(hand, p);
                let shot = Shot::Throw(Thing::Part(Source::Inventory(i)));
                out.push(ShotOption { shot, label: format!("throw {}", p.name()), attack });
            }
            // Consumables: one from the stack, size 1, default range.
            for (i, c) in self.consumables.iter().enumerate() {
                let one = crate::consumables::Consumable { count: 1, ..*c };
                let attack = self.consumable_throw(hand, &one);
                let shot = Shot::Throw(Thing::Consumable(ConsumableSource::Inventory(i)));
                out.push(ShotOption { shot, label: format!("throw {}", self.lore.name(c)), attack });
            }
        }
        out
    }

    /// The hit chance of a ranged attack from the player at a creature,
    /// with range falloff, or why it can't be made (out of range, too
    /// close, not in sight).
    pub fn shot_chance(&self, attack: &Attack, target: u32) -> Result<i32, String> {
        let def = self.actor(target).ok_or("Nothing there.")?;
        // creature batch 2: a buried creature or a mimic is not a target.
        if self.out_of_sight(def) {
            return Err("Nothing there.".to_string());
        }
        let me = self.player();
        if let Some(why) = self.natural_unready(me, attack) {
            return Err(why);
        }
        let range = attack.range.unwrap_or(RangeDef { min: 1, max: 1, falloff: 0.0 });
        let d = distance(me.pos, def.pos);
        if d < range.min {
            return Err(format!("Too close (min {}).", range.min));
        }
        if d > range.max {
            return Err(format!("Out of range (max {}).", range.max));
        }
        if d > self.actor_vision(me) || !self.map.line_of_sight(me.pos, def.pos) {
            return Err("Not in sight.".to_string());
        }
        Ok(ranged_chance(self.chance(me, attack, def, None), range.falloff, d))
    }

    /// `Action::Shoot`.
    pub(super) fn shoot(&mut self, shot: Shot, target: u32) -> Result<(), String> {
        let opt = self.shot_options().into_iter().find(|o| o.shot == shot).ok_or("You can't make that shot.")?;
        if let Some(why) = self.oath_refusal(opt.attack.source) {
            return Err(why);
        }
        let chance = self.shot_chance(&opt.attack, target)?;
        let def = self.index_of(target).ok_or("Nothing there.")?;
        let def_name = self.actors[def].name();
        // Take the projectile out of the inventory, hands or launcher.
        let projectile = match shot {
            Shot::Natural(part) => return self.fire_natural(0, def, part),
            Shot::Throw(Thing::Part(Source::Inventory(i))) => Projectile::Part(self.take_source(Source::Inventory(i))?),
            Shot::Throw(Thing::Gear(GearSource::Inventory(i))) => {
                let stack = self.gear.get_mut(i).ok_or("You don't have that.")?;
                if stack.count > 1 {
                    stack.count -= 1;
                    let mut one = stack.clone();
                    one.count = 1;
                    one.id = self.ids.next();
                    Projectile::Gear(one)
                } else {
                    Projectile::Gear(self.gear.remove(i))
                }
            }
            Shot::Throw(Thing::Equipped(id)) => {
                Projectile::Gear(self.take_equipped(id).ok_or("You aren't holding that.")?)
            }
            Shot::Throw(Thing::Consumable(ConsumableSource::Inventory(i))) => {
                Projectile::Consumable(self.take_one_consumable(ConsumableSource::Inventory(i))?)
            }
            Shot::Fire(launcher) => Projectile::Gear(self.take_shot_ammo(0, launcher).ok_or("It isn't loaded.")?),
            Shot::Throw(_) => return Err("You can only throw what you carry or hold.".to_string()),
        };
        let what = match &projectile {
            Projectile::Part(p) => p.name().to_string(),
            Projectile::Gear(g) => g.label(),
            Projectile::Consumable(c) => self.lore.name(c),
        };
        let how = if matches!(shot, Shot::Fire(_)) { "loose" } else { "throw" };
        self.message(format!("You {how} the {what} at the {def_name}."));
        let target_id = self.actors[def].id;
        self.loose(0, def, &opt.attack, chance, Some(projectile));
        if let Shot::Fire(launcher) = shot {
            self.launcher_after_shot(PLAYER_ID, target_id, launcher, &opt.attack);
        }
        Ok(())
    }

    /// Send a ranged attack on its way from the actor at `att` to the one
    /// at `def`, through line of fire (`fly`). The projectile, if there is
    /// one, takes the damage it dealt and breaks at 0; otherwise it lands
    /// on the tile of whoever it hit, or next to the target on a miss.
    pub(super) fn loose(&mut self, att: usize, def: usize, atk: &Attack, chance: i32, projectile: Option<Projectile>) {
        let at = self.actors[def].pos;
        // Item hits: the thrown item in flight carries its affixes.
        let in_flight = match &projectile {
            Some(Projectile::Gear(g)) => Some(g.clone()),
            _ => None,
        };
        let was = std::mem::replace(&mut self.item_hits.thrown, in_flight);
        // Item generation: the ranged affixes of the thrown thing or the launcher.
        let flight = self.flight_of(att, atk, projectile.as_ref());
        let att_id = self.actors[att].id;
        let (hit_id, hit_at, dealt) = self.fly_from(att, def, atk, chance, flight);
        self.item_hits.thrown = was;
        let Some(p) = projectile else { return };
        // Consumables: a potion shatters on whoever it hit, or where it
        // lands on a miss (beside the target, never on it); an organ lands
        // like any thrown thing.
        if let Projectile::Consumable(c) = p {
            let land = match dealt {
                Some(_) => hit_at,
                None if c.is_potion() => self.landing_tile_beside(at),
                None => self.landing_tile(at),
            };
            self.shatter(att, land, c);
            return;
        }
        let land = match dealt {
            Some(_) => hit_at,
            None => self.landing_tile(at),
        };
        let taken = if flight.unbreaking { 0 } else { dealt.unwrap_or(0) };
        match p {
            Projectile::Part(mut part) => {
                part.hp -= taken;
                if part.is_alien() {
                    part.hp = part.hp.max(0);
                }
                // (A limb lost while disabled flies under 1 HP: only the
                // impact breaks it.)
                if taken > 0 && part.hp <= 0 && !part.is_alien() {
                    self.message(format!("The {} is destroyed by the impact.", part.name()));
                } else {
                    self.floor.push((land, part));
                }
            }
            Projectile::Consumable(_) => {}
            Projectile::Gear(mut g) => {
                g.durability -= taken;
                if g.durability <= 0 {
                    self.message(format!("The {} breaks.", g.name()));
                } else if let Some(g) = self.land_projectile(att_id, (hit_id, hit_at), dealt.is_some(), atk, flight, g)
                {
                    self.floor_gear.push((land, g));
                }
            }
        }
    }

    /// Where a missed projectile lands: a random floor tile next to the
    /// target or the target's own tile (GUESS).
    pub(super) fn landing_tile(&mut self, at: (i32, i32)) -> (i32, i32) {
        let mut tiles = vec![at];
        for (dx, dy) in DIRECTIONS {
            let t = (at.0 + dx, at.1 + dy);
            if !self.map.is_solid(t) {
                tiles.push(t);
            }
        }
        self.pick(&tiles)
    }

    /// Where a missed potion lands: a random floor tile next to the
    /// target, the target's own tile only if there is none.
    pub(super) fn landing_tile_beside(&mut self, at: (i32, i32)) -> (i32, i32) {
        let tiles: Vec<(i32, i32)> =
            DIRECTIONS.iter().map(|(dx, dy)| (at.0 + dx, at.1 + dy)).filter(|t| !self.map.is_solid(*t)).collect();
        if tiles.is_empty() {
            at
        } else {
            self.pick(&tiles)
        }
    }
}
