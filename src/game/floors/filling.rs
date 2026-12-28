//! Filling a new floor with creatures, gear and seals.

use super::*;

impl Game {
    /// What a room's group is bought from on this floor: the room budget, or
    /// in a Hive or a Wolf Den a share of it.
    pub(in crate::game) fn group_budget(&self) -> f32 {
        room_budget(self.depth) * group_share(self.theme)
    }

    /// Fill the floor: one encounter per room (none in the start room,
    /// GUESS, nor in one with a prisoner), the loner alone in one, the guardian in the stairs room, and
    /// gear in a third of the rooms. Special rooms get only their rocks
    /// here (`special_rooms` fills them), and what they would have held of
    /// the floor's loot goes to other rooms (Chig: normal loot unchanged).
    pub(super) fn populate(&mut self, doors: &[mapgen::Door]) {
        let budget = self.group_budget();
        self.rules.hive_doors.clear();
        self.rules.calm = Default::default();
        if self.theme == Theme::Hive {
            self.rules.hive_doors = doors.iter().map(|d| (d.a, d.b)).collect();
        }
        let mut open: Vec<usize> = self
            .plain_rooms()
            .into_iter()
            .filter(|i| Some(*i) != self.arrival_room && Some(*i) != self.stairs_room && !self.holds_prisoner(*i))
            .collect();
        // In a Winding Deep it keeps to a side room, so that you may pass it
        // by (Chig).
        let mut aside = open.clone();
        if self.theme == Theme::WindingDeep {
            let ends = mapgen::dead_ends(self.rooms.len(), doors, &[]);
            aside.retain(|r| ends.contains(r));
        }
        let loner = self.kinds.iter().find(|k| k.role == Role::Loner).cloned().expect("a loner");
        let over_chasm = self.theme == Theme::Aerie && loner.proto.moves().flies;
        if over_chasm {
            aside = self.rooms_with_chasm(&open);
        }
        if self.theme == Theme::BrambleMaze {
            aside = self.longest_walk_to(&open).into_iter().collect();
        }
        let aside = if aside.is_empty() { &open } else { &aside };
        let loner_room = (!aside.is_empty()).then(|| self.pick(aside));
        let pool: Vec<usize> =
            (0..self.kinds.len()).filter(|i| matches!(self.kinds[*i].role, Role::Low | Role::Medium)).collect();
        if self.theme == Theme::Menagerie {
            // The loner first, so that no pen next to its own gets its kind.
            open.sort_by_key(|r| Some(*r) != loner_room);
        }
        for r in open {
            if Some(r) == loner_room {
                let out = if over_chasm { self.spawn_over_chasm(&loner, r) } else { None };
                let ids = out.map_or_else(|| self.spawn_group(&loner, r, 1), |id| vec![id]);
                for id in &ids {
                    self.give_name(*id, 0);
                    self.loose_hunter(*id);
                }
                self.form_pack(ids);
                continue;
            }
            let fit = self.kinds_for_pen(r, pool.clone());
            let kind = self.kinds[fit[self.rng.index(fit.len())]].clone();
            let copies = group_size(self.theme, budget, kind.points);
            let ids = self.spawn_group(&kind, r, copies);
            self.form_pack(ids);
        }
        if let Some(r) = self.stairs_room {
            let from = self.guardian_kinds();
            match roll_guardian(self.theme, &from, self.depth, &mut self.rng) {
                GuardianPlan::Mutant(kind) => {
                    for id in self.spawn_group(&kind, r, 1) {
                        self.give_name(id, 1);
                    }
                    self.kinds.push(kind);
                }
                GuardianPlan::Swarm(kind, copies) => {
                    let ids = self.spawn_group(&kind, r, copies);
                    self.name_pack(&ids, 1);
                }
                GuardianPlan::Court(ruler, worker, copies) => {
                    for id in self.spawn_group(&ruler, r, 1) {
                        self.give_name(id, 1);
                    }
                    self.spawn_group(&worker, r, copies);
                    self.kinds.extend([ruler, worker]);
                }
            }
        }
        self.place_gear();
        if let (Theme::DragonHoard, Some(r)) = (self.theme, self.stairs_room) {
            // Round the stairs, whose view shows it from the start.
            for pos in self.middle_tiles(r, HOARD_GEAR) {
                let g = self.random_gear();
                self.floor_gear.push((pos, g));
            }
        }
        self.scatter_rocks();
        self.place_consumables();
        self.place_islet_find();
        self.place_treasures();
        self.scatter_loose_limbs();
    }

    /// Gear: one piece each in a third of the rooms. From floor 5 a unique may
    /// take one room's place (item generation).
    pub(in crate::game) fn place_gear(&mut self) {
        let mut rooms = self.plain_rooms();
        let n = (self.rooms.len() / GEAR_ROOM_SHARE).max(1).min(rooms.len());
        let mut unique = self.maybe_unique();
        for _ in 0..n {
            let r = rooms.remove(self.rng.index(rooms.len()));
            let tiles: Vec<(i32, i32)> = self.floor_tiles(r).collect();
            let pos = self.pick(&tiles);
            let g = match unique.take() {
                Some(u) => u,
                None => self.random_gear(),
            };
            self.floor_gear.push((pos, g));
        }
    }

    /// Rocks: `ROCKS_PER_ROOM` in every room, each on a floor tile of its own
    /// (never the stairs, never the tile the player arrives on), away from
    /// the room's gear. A few are junk instead (`junk`).
    pub(in crate::game) fn scatter_rocks(&mut self) {
        let mut junk_dice = self.junk_dice();
        for r in 0..self.rooms.len() {
            let mut tiles: Vec<(i32, i32)> = self
                .floor_tiles(r)
                .filter(|t| *t != self.arrival && !self.floor_gear.iter().any(|(p, _)| p == t))
                .collect();
            for _ in 0..ROCKS_PER_ROOM.min(tiles.len()) {
                let pos = tiles.remove(self.rng.index(tiles.len()));
                let rock = self.rock_or_junk(&mut junk_dice);
                self.floor_gear.push((pos, rock));
            }
        }
    }

    /// One extra find on the floor's islet, if it has one, over water or a
    /// chasm (Chig: a bonus; GUESS: a piece of gear or a consumable, evenly).
    pub(super) fn place_islet_find(&mut self) {
        let Some(pos) = self.map.islets.first().copied() else { return };
        if self.rng.percent(50) {
            let g = self.random_gear();
            self.floor_gear.push((pos, g));
        } else {
            let c = self.random_floor_consumable();
            self.drop_consumable_at(pos, c);
        }
    }

    /// Consumables (handoff section 3): one each in at least a third of
    /// the rooms (rounded up), then each other room with a
    /// `CONSUMABLE_EXTRA_CHANCE` chance; independent of gear. Never on
    /// the stairs or the tile the player arrives on. None in the arena.
    pub(in crate::game) fn place_consumables(&mut self) {
        if self.arena {
            return;
        }
        let mut rooms = self.plain_rooms();
        let min = self.rooms.len().div_ceil(CONSUMABLE_ROOM_SHARE);
        // Special rooms roll for an extra too, but it lies elsewhere.
        let extra = (min..self.rooms.len()).filter(|_| self.rng.percent(CONSUMABLE_EXTRA_CHANCE)).count();
        let mut chosen = Vec::new();
        for _ in 0..(min + extra).min(rooms.len()) {
            chosen.push(rooms.remove(self.rng.index(rooms.len())));
        }
        let mut potions = 0;
        for r in chosen {
            let Some(pos) = self.find_tile(r) else { continue };
            let c = self.random_floor_consumable();
            potions += usize::from(c.is_potion());
            self.drop_consumable_at(pos, c);
        }
        // A Laboratory has as many potions again (Chig), in other rooms as
        // far as there are any.
        if self.theme == Theme::Laboratory {
            for _ in 0..potions {
                if rooms.is_empty() {
                    rooms = self.plain_rooms();
                }
                let r = rooms.remove(self.rng.index(rooms.len()));
                if let Some(pos) = self.find_tile(r) {
                    let c = self.random_potion();
                    self.drop_consumable_at(pos, c);
                }
            }
        }
    }

    /// A random floor tile of a room for a find, never the one the player
    /// arrives on.
    pub(in crate::game) fn find_tile(&mut self, room: usize) -> Option<(i32, i32)> {
        let tiles: Vec<(i32, i32)> = self.floor_tiles(room).filter(|t| *t != self.arrival).collect();
        (!tiles.is_empty()).then(|| self.pick(&tiles))
    }

    /// One random consumable for this floor at its potency: a potion
    /// (every kind equally likely) or an organ (a random kind from one of
    /// the floor's six main types), `POTION_WEIGHT` : `ORGAN_WEIGHT`.
    pub(crate) fn random_floor_consumable(&mut self) -> Consumable {
        use crate::consumables::{OrganKind, ORGAN_WEIGHT, POTION_WEIGHT};
        let p = crate::consumables::potency(self.depth);
        let species: Vec<Species> = self
            .kinds
            .iter()
            .filter(|k| k.role.is_main() && !matches!(k.role, Role::Guardian | Role::Guard))
            .map(|k| k.species)
            .collect();
        let organ =
            !species.is_empty() && self.rng.index((POTION_WEIGHT + ORGAN_WEIGHT) as usize) >= POTION_WEIGHT as usize;
        if organ {
            let s = self.pick(&species);
            let kind = self.pick(&OrganKind::ALL);
            Consumable::organ(kind, s, p)
        } else {
            self.random_potion()
        }
    }

    /// One random potion at this floor's potency (every kind equally likely).
    pub(crate) fn random_potion(&mut self) -> Consumable {
        let kinds = crate::consumables::PotionKind::all();
        let kind = self.pick(&kinds);
        Consumable::potion(kind, crate::consumables::potency(self.depth))
    }

    /// The rooms that are not special ones.
    pub(in crate::game) fn plain_rooms(&self) -> Vec<usize> {
        (0..self.rooms.len()).filter(|r| !self.special.iter().any(|s| s.room == *r)).collect()
    }

    /// The plain floor tiles of a room that can be walked to (not the
    /// stairs, water or an islet).
    pub(in crate::game) fn floor_tiles(&self, room: usize) -> impl Iterator<Item = (i32, i32)> + '_ {
        self.rooms[room]
            .tiles()
            .into_iter()
            .filter(|t| self.map.tile(t.0, t.1) == Tile::Floor && !self.map.islets.contains(t))
    }

    /// Tiles of a room a creature may start on: free floor (not the stairs),
    /// clouds, and tall plants, standing or not.
    pub(super) fn free_tiles(&self, room: usize) -> Vec<(i32, i32)> {
        let ground = |t: &(i32, i32)| {
            matches!(self.map.tile(t.0, t.1), Tile::Floor | Tile::Plants | Tile::Trampled | Tile::Cloud)
                && !self.map.islets.contains(t)
        };
        self.hiding_tiles(self.rooms[room].tiles().into_iter().filter(|t| ground(t) && !self.occupied(*t)).collect())
    }

    /// Which of the free `tiles` of a room its creatures start on: in
    /// Undergrowth the litter, deep in it first (Chig), else all of them.
    pub(super) fn hiding_tiles(&self, tiles: Vec<(i32, i32)>) -> Vec<(i32, i32)> {
        if self.theme != Theme::Undergrowth {
            return tiles;
        }
        let litter = |t: (i32, i32)| self.map.tile(t.0, t.1) == Tile::Plants;
        // Nobody sees in from further off than the next tile.
        let deep = |t: (i32, i32)| litter(t) && DIRECTIONS.iter().all(|(dx, dy)| !self.map.is_open(t.0 + dx, t.1 + dy));
        let some = |keep: &dyn Fn((i32, i32)) -> bool| {
            Some(tiles.iter().copied().filter(|t| keep(*t)).collect::<Vec<_>>()).filter(|v| !v.is_empty())
        };
        some(&deep).or_else(|| some(&litter)).unwrap_or(tiles)
    }

    /// Put up to `copies` of a type on random free tiles of a room (as
    /// many as fit). Returns their ids.
    pub(crate) fn spawn_group(&mut self, kind: &Kind, room: usize, copies: usize) -> Vec<u32> {
        let mut out = Vec::new();
        for _ in 0..copies {
            let tiles = self.free_tiles(room);
            if tiles.is_empty() {
                break;
            }
            let pos = self.pick(&tiles);
            out.push(self.spawn_kind(kind, pos, Some(room)));
        }
        out
    }

    /// Give creature `id` a personal name (Chig: floor loners and mutant
    /// guardians; a swarm guardian's copies go unnamed). Its own random stream,
    /// so no other roll moves, and no two living creatures share one.
    /// `which` is 0 for the loner and 1 for the guardian.
    pub(crate) fn give_name(&mut self, id: u32, which: u32) {
        let Some((given, _)) = self.new_name(id, which) else { return };
        let Some(a) = self.actors.iter().find(|a| a.id == id) else { return };
        let full = crate::mutate::intern(&format!("{} {given}", a.type_name()));
        if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
            a.given = Some((given, full));
        }
    }

    /// Name a swarm guardian as a whole: its copies share "Grishak's pack". One
    /// alone is no pack and goes unnamed. `which` is as for `give_name`.
    pub(in crate::game) fn name_pack(&mut self, ids: &[u32], which: u32) {
        let [first, _, ..] = ids else { return };
        let Some((given, voice)) = self.new_name(*first, which) else { return };
        let pack = crate::mutate::intern(&crate::names::pack_name(voice, given));
        for a in self.actors.iter_mut().filter(|a| ids.contains(&a.id)) {
            a.pack = Some(pack);
        }
    }

    /// A name that fits the creature `id` and that no other on the floor
    /// has, and its voice.
    pub(super) fn new_name(&self, id: u32, which: u32) -> Option<(crate::names::Name, crate::names::Voice)> {
        let taken: Vec<&str> = self.actors.iter().filter_map(|a| a.given.map(|g| g.0)).collect();
        let a = self.actors.iter().find(|a| a.id == id)?;
        let voice = crate::names::voice(a.species?, a.body.intelligence_tier() >= 3);
        let name = crate::names::unique(voice, self.seed, self.depth * 2 + which, &taken);
        Some((crate::mutate::intern(&name), voice))
    }

    /// Put a guardian seal on a body: on the torso, or the root head without one.
    pub(crate) fn add_seal(&mut self, body: &mut Body) {
        let holder =
            body.parts.iter().find(|p| p.category() == Category::Structural).or(body.parts.first()).map(|p| p.id);
        let seal = Part::new(self.ids.next(), &SEAL, LimbPos::Lower);
        body.add(seal, holder);
    }

    /// Spawn one copy of a type. The loner is always aggressive (Chig);
    /// guardian creatures carry a seal and guard the stairs room (GUESS);
    /// backfill creatures and a boss never leave their room (Chig).
    pub fn spawn_kind(&mut self, kind: &Kind, pos: (i32, i32), room: Option<usize>) -> u32 {
        // Creature batch 3: a golem, elemental or jotun picks its element.
        let picked = crate::mutate::random_element_kind(kind.species, &kind.proto, &kind.history, &mut self.rng);
        let proto = picked.as_ref().map_or(&kind.proto, |p| &p.0);
        let mut body = match &picked {
            Some(p) => p.0.reissued(&mut self.ids),
            None => kind.body(&mut self.ids),
        };
        if kind.role == Role::Guardian {
            self.add_seal(&mut body);
        }
        let mut boss_proto = None;
        if kind.role == Role::FloorBoss {
            self.wear_alien_parts(&mut body);
            // What it rises again as, alien parts and all.
            boss_proto = Some(body.clone());
            self.fortify_heads(&mut body);
        }
        let id = self.add_creature(kind.species, body, pos);
        let second_lives = self.has_second_lives();
        let statue = self.starts_as_statue(kind.species, kind.role);
        let calm = self.starts_calm(kind.role, room);
        let a = self.actors.last_mut().expect("just added");
        a.rules.statue = statue;
        a.rules.calm = calm;
        // The seal is not part of what the creature is worth.
        a.points = kind.points + picked.as_ref().map_or(0.0, |p| p.2);
        let name = picked.as_ref().map_or(kind.name, |p| p.1);
        a.label = (name != kind.species.name()).then_some(name);
        a.look = Some((kind.glyph, kind.bold));
        a.role = Some(kind.role);
        a.changes = kind.changes.clone();
        // (Creature batch 3: a creature that rises again keeps it too, and so
        // does everyone on a Battlefield, and a boss.)
        if proto.ash_heart().is_some()
            || super::super::grips_and_rising::rise_count(proto) > 0
            || second_lives
            || boss_proto.is_some()
        {
            a.proto = Some(std::sync::Arc::new(boss_proto.unwrap_or_else(|| proto.clone())));
        }
        a.mind.room = room;
        // Creature batch 2: burrowers start dug in (GUESS), but a calm one has
        // no reason to hide, and the player would walk into it.
        if !calm {
            self.start_dug_in(id);
        }
        let a = self.actors.last_mut().expect("just added");
        a.mind.fixed = fixed_temperament(kind.role);
        a.mind.bound = matches!(kind.role, Role::Backfill | Role::FloorBoss);
        let smart = a.body.intelligence_tier() >= 3;
        // Consumables: `CARRIER_CHANCE` of intelligence tier 3 creatures
        // carry one random potion at the floor's potency. Not in the
        // arena (the balance sim spawns there), like room consumables.
        if !self.arena && smart && self.rng.percent(crate::consumables::CARRIER_CHANCE) {
            let c = self.random_potion();
            self.actors.last_mut().expect("just added").potion = Some(c);
        }
        id
    }

    /// The room a tile is in, if any.
    pub fn room_at(&self, pos: (i32, i32)) -> Option<usize> {
        self.rooms.iter().position(|r| r.contains(pos))
    }

    /// Guardian seals left on the floor.
    pub fn seals(&self) -> usize {
        let risers = self.rules.rl3.risers.iter().map(|r| &r.actor); // creature batch 3: a guardian that will rise again
        self.actors.iter().skip(1).chain(risers).map(|a| a.body.parts.iter().filter(|p| p.is_seal()).count()).sum()
    }
}
