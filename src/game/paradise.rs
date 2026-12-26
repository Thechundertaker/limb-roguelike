//! Paradise's rule (Chig, 2026-12-26): its creatures are calm until the
//! player's side hurts one of them or takes the treasure of their room. Then
//! everyone who belongs to that room comes for the player, and the other rooms
//! stay calm. The guardian, the loner and followers are never calm.
//! What is decided is Chig's; numbers marked GUESS are not.

use super::ai_act::IDLE_STEP_CHANCE;
use super::hive::ALARM_TURNS;
use super::special_rooms::{prize_bases, SpecialKind};
use super::*;

/// Rooms with a treasure of their own, as far as the floor has rooms for it
/// (Chig).
pub const TREASURES: usize = 4;
/// Quality steps a treasure is above what the floor rolls (Chig).
const TREASURE_BETTER: usize = 1;

/// What belongs to a calm room: taking it turns the room.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub enum Goods {
    /// Gear left in the open.
    Gear(GearId),
    /// A vault's prize.
    Prize,
    /// The mulch and the organs of a nest.
    Mulch,
    Organ,
}

/// Something that belongs to a room, and where it lies.
#[derive(Clone, Debug, PartialEq, serde::Serialize, serde::Deserialize)]
pub struct Treasure {
    pub room: usize,
    pub at: (i32, i32),
    pub goods: Goods,
}

/// Paradise's state for the floor.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct CalmWorld {
    pub treasures: Vec<Treasure>,
    /// Rooms that have turned on the player: refill creatures there aren't calm.
    turned: Vec<usize>,
}

impl Actor {
    /// Whether it leaves everyone alone until its room turns.
    pub fn is_calm(&self) -> bool {
        self.rules.calm && !self.allied()
    }
}

impl Game {
    /// Hook in `spawn_kind`: whether a creature of this role starts out calm.
    pub(super) fn starts_calm(&self, role: Role, room: Option<usize>) -> bool {
        self.theme == Theme::Paradise
            && matches!(role, Role::Low | Role::Medium | Role::Backfill | Role::Guard)
            && room.is_some_and(|r| !self.rules.calm.turned.contains(&r))
    }

    /// Hook at the top of `enemy_act`: a calm creature strolls about its room.
    /// True if that was its turn.
    pub(super) fn act_while_calm(&mut self, idx: usize) -> bool {
        if !self.actors[idx].is_calm() {
            return false;
        }
        self.mute = false;
        self.actors[idx].mind.target = None;
        let room = self.actors[idx].mind.room.and_then(|r| self.rooms.get(r)).copied();
        if room.is_some_and(|r| !r.contains(self.actors[idx].pos)) {
            // Pushed out of it.
            let home = self.actors[idx].mind.home;
            self.step_toward(idx, home);
        } else if self.rng.percent(IDLE_STEP_CHANCE) {
            self.random_step_in(idx, room);
        }
        true
    }

    /// The room to turn if `by` hurts `victim`: that of a calm creature that
    /// the player's side hurts. Ask before the blow, which may kill it.
    pub(super) fn calm_room(&self, by: &Actor, victim: &Actor) -> Option<usize> {
        let ours = by.is_player() || by.allied();
        (ours && victim.is_calm()).then_some(victim.mind.room).flatten()
    }

    /// Everyone who belongs to `room` stops being calm and comes for the player.
    pub(crate) fn turn_room(&mut self, room: usize) {
        if !self.rules.calm.turned.contains(&room) {
            self.rules.calm.turned.push(room);
        }
        let mut any = false;
        for a in self.actors.iter_mut().skip(1) {
            if a.mind.room != Some(room) || !a.is_calm() {
                continue;
            }
            a.rules.calm = false;
            // A refill creature never leaves its room (Chig).
            if !a.mind.bound {
                a.rules.alarmed = ALARM_TURNS;
            }
            any = true;
        }
        if any {
            let was = std::mem::replace(&mut self.mute, false);
            self.message("The peace breaks: everyone who belongs to that room turns on you!".to_string());
            self.cue_own(Sound::Place(Place::ParadiseTurns));
            self.mute = was;
        }
    }

    /// Lay out the treasures, once the rest of the floor is in place: each in
    /// the middle of a room with calm creatures.
    pub(super) fn place_treasures(&mut self) {
        if self.theme != Theme::Paradise {
            return;
        }
        let calm = |r: &usize| self.actors.iter().any(|a| a.is_calm() && a.mind.room == Some(*r));
        let mut rooms: Vec<usize> = self.plain_rooms().into_iter().filter(calm).collect();
        for _ in 0..TREASURES.min(rooms.len()) {
            let room = rooms.remove(self.rng.index(rooms.len()));
            let Some(at) = self.middle_tiles(room, 1).first().copied() else { continue };
            let def = self.pick(&prize_bases());
            let g = self.roll_better_gear(def, TREASURE_BETTER);
            self.rules.calm.treasures.push(Treasure { room, at, goods: Goods::Gear(g.id) });
            self.floor_gear.push((at, g));
        }
    }

    /// The vaults and nests of a Paradise are guarded by calm creatures too:
    /// what lies in them belongs to their rooms.
    pub(super) fn claim_special_goods(&mut self) {
        if self.theme != Theme::Paradise {
            return;
        }
        let mut found = Vec::new();
        for s in &self.special {
            let mut own = |at, goods| found.push(Treasure { room: s.room, at, goods });
            s.prizes.iter().for_each(|(at, _)| own(*at, Goods::Prize));
            if s.kind == SpecialKind::Nest {
                let here = |at: &(i32, i32)| self.rooms[s.room].contains(*at);
                self.mulch_piles.iter().filter(|(at, _)| here(at)).for_each(|(at, _)| own(*at, Goods::Mulch));
                let organs = self.floor_consumables.iter().filter(|(at, c)| here(at) && !c.is_potion());
                organs.for_each(|(at, _)| own(*at, Goods::Organ));
            }
        }
        self.rules.calm.treasures.append(&mut found);
    }

    fn still_lies(&self, t: &Treasure) -> bool {
        match t.goods {
            Goods::Gear(id) => self.floor_gear.iter().any(|(at, g)| *at == t.at && g.id == id),
            Goods::Prize => self.special.iter().any(|s| s.prizes.iter().any(|(at, _)| *at == t.at)),
            Goods::Mulch => self.mulch_at(t.at) > 0,
            Goods::Organ => self.floor_consumables.iter().any(|(at, c)| *at == t.at && !c.is_potion()),
        }
    }

    /// Hook after the player's action: whatever is gone from under the player
    /// they took, by any way of taking things. What somebody else took, or
    /// what crumbled, turns nobody.
    pub(super) fn notice_theft(&mut self) {
        if self.rules.calm.treasures.is_empty() {
            return;
        }
        let me = self.player().pos;
        let (left, gone): (Vec<Treasure>, Vec<Treasure>) =
            std::mem::take(&mut self.rules.calm.treasures).into_iter().partition(|t| self.still_lies(t));
        self.rules.calm.treasures = left;
        for t in gone.into_iter().filter(|t| t.at == me) {
            self.turn_room(t.room);
        }
    }

    /// The treasures left in the open that turn a calm room if taken: where
    /// each lies.
    pub fn open_treasures(&self) -> impl Iterator<Item = ((i32, i32), &Gear)> {
        self.rules.calm.treasures.iter().filter_map(|t| {
            let Goods::Gear(id) = t.goods else { return None };
            self.floor_gear.iter().find(|(at, g)| *at == t.at && g.id == id).map(|(at, g)| (*at, g))
        })
    }

    /// What the player is told of what lies on this tile, if taking it would
    /// turn anyone.
    pub fn treasure_warning(&self, at: (i32, i32)) -> Option<&'static str> {
        let t = self.rules.calm.treasures.iter().find(|t| t.at == at && self.still_lies(t))?;
        let owned = self.actors.iter().any(|a| a.is_calm() && a.mind.room == Some(t.room));
        owned.then_some("It belongs to the calm ones of this room. Take it, and they turn on you.")
    }

    /// Ids of the creatures in the player's sight that aren't calm.
    pub fn restless_enemies(&self) -> Vec<u32> {
        let mut seen = self.visible_enemies();
        seen.retain(|id| self.actor(*id).is_some_and(|a| !a.is_at_peace()));
        seen
    }
}
