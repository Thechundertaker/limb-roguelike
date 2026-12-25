//! Placing creatures and the gear they carry.

use super::*;

impl Game {
    /// Spawn a tier 1 creature in the arena, out of the player's reach.
    pub(super) fn spawn_arena_enemy(&mut self) {
        // Brood young never spawn on their own (creature batch 2).
        let choices: Vec<Species> =
            Species::ALL.iter().copied().filter(|s| s.tier() <= 1 && !creatures::young::is_young(*s)).collect();
        let species = self.pick(&choices);
        let player_pos = self.player().pos;
        let mut candidates = Vec::new();
        for y in 0..self.map.height {
            for x in 0..self.map.width {
                if self.map.is_walkable(x, y)
                    && !self.occupied((x, y))
                    && distance((x, y), player_pos) >= SPAWN_MIN_DISTANCE
                {
                    candidates.push((x, y));
                }
            }
        }
        if candidates.is_empty() {
            return;
        }
        let pos = self.pick(&candidates);
        self.add_enemy(species, pos);
    }

    /// A random piece of gear. Ammo stacks come with `AMMO_STACK` in them.
    /// A random worked item for the floor (item generation: everything
    /// lying on a floor is worked, Chig 22), made on this floor.
    pub(super) fn random_gear(&mut self) -> Gear {
        let def = item_roll::random_base(&mut self.rng);
        let g = self.roll_gear(def, item_roll::Make::Worked, None);
        self.feed_gear(g)
    }

    /// Roll an item of base `def` made on this floor.
    pub(crate) fn roll_gear(
        &mut self,
        def: &'static items::GearDef,
        make: item_roll::Make,
        source: Option<Species>,
    ) -> Gear {
        let ctx =
            item_roll::RollCtx { floor: self.depth, make, source, families: item_roll::present_families(), better: 0 };
        let roll = item_roll::roll_item(&mut self.rng, def, &ctx);
        Gear::rolled(self.ids.next(), def, roll)
    }

    /// A random creature item for a creature of species `own` (Chig 22):
    /// its material comes from a random creature type of the floor (GUESS),
    /// or `own` when the floor has none (the arena).
    pub(super) fn creature_gear(&mut self, own: Species) -> Gear {
        let def = item_roll::random_base(&mut self.rng);
        let source = if self.kinds.is_empty() { own } else { self.kinds[self.rng.index(self.kinds.len())].species };
        self.roll_gear(def, item_roll::Make::Creature, Some(source))
    }

    /// Maybe swap one room item for a unique (`UNIQUE_CHANCE` a floor from
    /// `UNIQUE_FLOOR`, one of each per run, never on enemies).
    pub(crate) fn maybe_unique(&mut self) -> Option<Gear> {
        if self.depth < item_roll::UNIQUE_FLOOR || !self.rng.percent(item_roll::UNIQUE_CHANCE) {
            return None;
        }
        self.take_unique()
    }

    /// One of the uniques the run hasn't had yet.
    pub(super) fn take_unique(&mut self) -> Option<Gear> {
        let open: Vec<usize> = (0..item_roll::UNIQUES.len())
            .filter(|i| !self.uniques_found.contains(&item_roll::UNIQUES[*i].name))
            .collect();
        if open.is_empty() {
            return None;
        }
        let u = &item_roll::UNIQUES[open[self.rng.index(open.len())]];
        self.uniques_found.push(u.name);
        Some(item_roll::unique_gear(self.ids.next(), u, self.depth))
    }

    /// Put `n` random pieces of gear on random floor tiles.
    pub(super) fn scatter_gear(&mut self, n: usize) {
        let tiles: Vec<(i32, i32)> = (0..self.map.height)
            .flat_map(|y| (0..self.map.width).map(move |x| (x, y)))
            .filter(|&(x, y)| self.map.is_walkable(x, y))
            .collect();
        if tiles.is_empty() {
            return;
        }
        for _ in 0..n {
            let pos = self.pick(&tiles);
            let g = self.random_gear();
            self.floor_gear.push((pos, g));
        }
    }

    /// Maybe give a new animal gear (`ENEMY_GEAR_CHANCE`): a weapon or a
    /// launcher in its hands if it has hands for one, else armour on one of
    /// its parts. Animals with no hands can only get armour (assumption).
    /// It tries a few random items and gives up if none fit. A launcher
    /// comes with a stack of its ammo, returned as what the creature
    /// carries: a full stack for tier 1, which never loads it and drops it
    /// on death (Chig), and `ENEMY_AMMO` shots for tier 2 and up.
    pub(super) fn arm_enemy(&mut self, species: Species, body: &mut Body) -> Vec<Gear> {
        if self.is_garrison(body) {
            return self.arm_garrison(species, body);
        }
        if !self.rng.percent(self.enemy_gear_chance) {
            return Vec::new();
        }
        (0..6).find_map(|_| self.try_gear(species, body)).unwrap_or_default()
    }

    /// Roll one item and give it to the creature if it fits: what goes in
    /// its pack then, None if it didn't fit.
    pub(super) fn try_gear(&mut self, species: Species, body: &mut Body) -> Option<Vec<Gear>> {
        let g = self.creature_gear(species);
        self.fit_gear(g, body)
    }

    /// Have a creature hold, wear or pack this piece of gear: what goes in
    /// its pack then, None if it can't use it.
    pub(super) fn fit_gear(&mut self, g: Gear, body: &mut Body) -> Option<Vec<Gear>> {
        let mut pack = Vec::new();
        if g.def.holdable() {
            let hand = body.hands().into_iter().find(|h| body.hands_for(*h, g.size()).is_ok())?;
            let launcher = g.launcher();
            if body.hold(hand, g).is_ok() {
                if let Some(l) = launcher {
                    let def = items::ALL_GEAR.iter().copied().find(|d| d.ammo.is_some_and(|a| a.kind == l.ammo));
                    if let Some(def) = def {
                        let mut ammo = Gear::new(self.ids.next(), def);
                        if body.intelligence_tier() >= 2 {
                            ammo.count = self.rng.range(ai::ENEMY_AMMO.0, ai::ENEMY_AMMO.1) as u32;
                        }
                        pack.push(ammo);
                    }
                }
                return Some(pack);
            }
        } else if item_ranged::thrown_only(&g) {
            // Item generation: throwing stars, bolas, nets go in the pack.
            if body.hands().is_empty() {
                return None;
            }
            pack.push(g);
            return Some(pack);
        } else if g.armour().is_some() {
            let fits: Vec<PartId> = body.parts.iter().filter(|p| body.can_wear_free(p.id, &g)).map(|p| p.id).collect();
            if fits.is_empty() {
                return None;
            }
            let part = self.pick(&fits);
            if body.wear(part, g).is_ok() {
                return Some(pack);
            }
        }
        None
    }

    /// Consistency audit, finding 23 (Chig: a monster may drop a held item
    /// when holding it makes it weaker): the creature at `idx` drops, on
    /// its own tile, every held weapon that is worse than its bare hands
    /// (`weapons_to_shed`), and fights with the hands instead. Costs it no
    /// time.
    pub(crate) fn drop_weak_weapons(&mut self, idx: usize) {
        let a = &self.actors[idx];
        // Not while dug in or passing for gear: nothing gives it away.
        if a.is_player() || a.body.grips.is_empty() || self.is_hidden(a) {
            return;
        }
        let foe_adjacent =
            self.actors.iter().any(|o| o.id != a.id && distance(o.pos, a.pos) <= 1 && self.hostile(a, o));
        let weak = weapons_to_shed(&a.body, &a.mind.pack, foe_adjacent);
        let pos = a.pos;
        for id in weak {
            let Some(g) = self.actors[idx].body.release(id) else { continue };
            if !self.unseen(idx) {
                self.message(format!("{} drops its {}: it fights better without it.", self.subject(idx), g.name()));
            }
            self.floor_gear.push((pos, g));
        }
    }

    pub(super) fn add_enemy(&mut self, species: Species, pos: (i32, i32)) -> u32 {
        let body = species.body(&mut self.ids);
        // Creature batch 3: a golem, elemental or jotun picks its element.
        let (body, label) = self.element_on_spawn(species, body);
        let id = self.add_creature(species, body, pos);
        if let Some(a) = self.actors.last_mut().filter(|_| label.is_some()) {
            a.label = label;
        }
        id
    }

    /// Add a creature with a ready-made body: it may get gear
    /// (`arm_enemy`), and its points and threat colour come from the body.
    pub(super) fn add_creature(&mut self, species: Species, mut body: Body, pos: (i32, i32)) -> u32 {
        let mut pack = self.arm_enemy(species, &mut body);
        self.feed_creature_gear(&mut body, &mut pack);
        // Finding 23: a weapon worse than the hand it was put in is left
        // lying under the creature instead. One that hides (burrows, or
        // passes for gear) keeps it in its pack: nothing marks its tile.
        let hides = crate::creatures::rules_b2::digs_in(&body) || crate::creatures::rules_b2::looks_like_gear(&body);
        for id in weapons_to_shed(&body, &pack, false) {
            match body.release(id) {
                Some(g) if hides => pack.push(g),
                Some(g) => self.floor_gear.push((pos, g)),
                None => {}
            }
        }
        self.place_creature(Some(species), body, pack, pos)
    }

    /// Put a creature on the map with the body and the gear it has: its
    /// points and threat colour come from them. An alien has no species.
    pub(super) fn place_creature(
        &mut self,
        species: Option<Species>,
        body: Body,
        pack: Vec<Gear>,
        pos: (i32, i32),
    ) -> u32 {
        // Item generation: worn and held gear adds its item points (Chig 12/19/21).
        let gear = body.gear_points();
        let points = body.total_points() + gear;
        let eff = body.total_effectiveness() + gear * crate::item_body::GEAR_EFFECTIVENESS_PER_POINT;
        let threat = threat_level(eff / self.floor_effectiveness.max(1.0));
        let id = self.next_actor_id;
        self.next_actor_id += 1;
        let mind = Mind { home: pos, pack, ..Mind::default() };
        self.actors.push(Actor { points, threat, mind, ..Actor::blank(id, species, pos, body) });
        self.rules_on_add(self.actors.len() - 1, id); // creature rules: mimics, given weapons, disguise
        id
    }

    /// Every run starts with a random piece of head armour on the root head
    /// (design changes 5; the pool is just the helmet for now).
    pub(super) fn give_starting_head_gear(&mut self) {
        let pool: Vec<&'static items::GearDef> =
            items::ALL_GEAR.iter().copied().filter(|d| d.armour.is_some_and(|a| a.fits == Category::Head)).collect();
        if pool.is_empty() {
            return;
        }
        let def = self.pick(&pool);
        // Rolled like floor gear on floor 1 (Chig 13).
        let gear = self.roll_gear(def, item_roll::Make::Worked, None);
        let body = &mut self.actors[0].body;
        let Some(head) = body.parts.first().filter(|p| p.category() == Category::Head).map(|p| p.id) else { return };
        let _ = body.wear(head, gear);
    }
}

impl Game {
    /// Remove every enemy and place one of `species` at `pos`.
    /// The creature is aggressive whatever its species rolled, so arena
    /// fights, tests and the balance sim always get a fight.
    pub fn place_only_enemy(&mut self, species: Species, pos: (i32, i32)) -> u32 {
        self.actors.truncate(1);
        let id = self.add_enemy(species, pos);
        if let Some(a) = self.actors.last_mut() {
            a.mind.fixed = Some(Temperament::Aggressive);
        }
        id
    }

    /// Add one more enemy of `species` at `pos` beside those already
    /// there, with its species' rolled temperament (tests set
    /// `mind.fixed` for another). Returns its id.
    #[cfg(test)]
    pub fn add_test_enemy(&mut self, species: Species, pos: (i32, i32)) -> u32 {
        self.add_enemy(species, pos)
    }

    /// `add_test_enemy` with a ready-made body.
    #[cfg(test)]
    pub fn add_test_creature(&mut self, species: Species, body: Body, pos: (i32, i32)) -> u32 {
        self.add_creature(species, body, pos)
    }
}
