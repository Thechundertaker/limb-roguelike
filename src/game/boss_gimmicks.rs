//! What makes each boss fight its own (boss floors handoff, 2026-12-25).
//! Every type of creature has one gimmick and an arena that goes with it
//! (`mapgen::arenas`); the table is Chig's ("24. these are good"). Numbers
//! marked GUESS are proposals Chig has not confirmed.
//!
//! Hooks: `fill_boss_floor` (`start_gimmick`), `boss_gate_step` (its line in
//! the log), `tick_floor` (`gimmick_tick`), `step_or_bump` (`work_on_arena`)
//! and the ones named in each gimmick's file.

pub mod fury;
pub mod marks;
pub mod summons;

use self::marks::Blow;
use super::boss_floor::Phase;
use super::*;
use crate::mapgen::arenas::Arena;
use crate::mapgen::colosseum::ARENA;

/// The first turn of the fight a blow can be marked on. GUESS.
const FIRST_BLOW: u32 = 3;

/// The gimmick of the boss on the floor and what it remembers.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
pub enum Gimmick {
    #[default]
    None,
    /// Arthropods: the arena's eggs hatch one by one (`summons`).
    Nest { hatchling: Species },
    /// Undead: it rises once more, and calls up the `left` dead of its
    /// graveyard one by one (`summons`).
    Graveyard { dead: Species, left: u32 },
    /// Mundane animals: faster and wilder with each of the `lost` parts it
    /// lost (`fury`).
    Fury { lost: u32 },
    /// Dinosaurs, dragons and serpents, celestials: a `blow` marked one turn
    /// ahead, the next at turn `ready` of the fight at the earliest (`marks`).
    Marks { blow: marks::Blow, ready: u32 },
}

impl Gimmick {
    /// The log line that says what to look out for, as the gate shuts.
    fn notice(&self) -> Option<&'static str> {
        match self {
            Gimmick::None => None,
            Gimmick::Nest { .. } => {
                Some("Eggs ring the pit, and they will hatch one by one. Walk into an egg to smash it.")
            }
            Gimmick::Graveyard { .. } => Some("The dead stir under the tombs. One death will not be enough."),
            Gimmick::Marks { blow: Blow::Charge, .. } => {
                Some("The ground shakes. Watch for its charge, and let it run into a wall.")
            }
            Gimmick::Marks { blow: Blow::Breath, .. } => {
                Some("The air smells of its breath. When it breathes in, get aside or behind something.")
            }
            Gimmick::Marks { blow: Blow::Stars, .. } => {
                Some("Stars hang low over the temple. Keep off the tiles that light up.")
            }
            Gimmick::Fury { .. } => Some("Bars all round. Every part it loses will make it faster and wilder."),
        }
    }
}

impl Game {
    /// Set up the gimmick of the boss that was just put on the floor.
    pub(super) fn start_gimmick(&mut self, species: Species) {
        let gimmick = match Arena::of(species.group()) {
            Arena::Plain => Gimmick::None,
            Arena::NestPit => Gimmick::Nest { hatchling: self.roll_summoned(species) },
            Arena::Graveyard => Gimmick::Graveyard { dead: self.roll_summoned(species), left: summons::GRAVEYARD_DEAD },
            Arena::FightingPit => Gimmick::Fury { lost: 0 },
            Arena::BoneRing => Gimmick::Marks { blow: Blow::Charge, ready: FIRST_BLOW },
            Arena::HoardHall => Gimmick::Marks { blow: Blow::Breath, ready: FIRST_BLOW },
            Arena::OpenTemple => Gimmick::Marks { blow: Blow::Stars, ready: FIRST_BLOW },
        };
        if let Some(boss) = &mut self.boss {
            boss.gimmick = gimmick;
        }
    }

    /// The gimmick, while the gate is shut.
    fn gimmick(&self) -> Option<&Gimmick> {
        self.boss.as_ref().filter(|b| b.phase == Phase::Fighting).map(|b| &b.gimmick)
    }

    /// Say what to look out for.
    pub(super) fn tell_gimmick(&mut self) {
        if let Some(line) = self.gimmick().and_then(Gimmick::notice) {
            self.message(line.to_string());
        }
    }

    /// Once per player turn.
    pub(super) fn gimmick_tick(&mut self) {
        let Some(boss) = self.boss.as_mut().filter(|b| b.phase == Phase::Fighting) else { return };
        boss.turns += 1;
        let turn = boss.turns;
        match boss.gimmick {
            Gimmick::Nest { hatchling } if turn.is_multiple_of(summons::HATCH_EVERY) => self.hatch_egg(hatchling),
            Gimmick::Graveyard { dead, left: 1.. } if turn.is_multiple_of(summons::DEAD_EVERY) => self.call_dead(dead),
            Gimmick::Marks { blow, ready } => self.blow_tick(blow, ready),
            _ => {}
        }
    }

    /// The player walks into something of the arena's that gives way: true
    /// if they spent the turn on it.
    pub(super) fn work_on_arena(&mut self, at: (i32, i32)) -> bool {
        match self.map.tile(at.0, at.1) {
            Tile::Egg => self.smash_egg(at),
            _ => return false,
        }
        true
    }

    /// Something solid of the arena's is gone: its tile is floor now.
    fn open_arena_tile(&mut self, at: (i32, i32)) {
        self.map.set(at.0, at.1, Tile::Floor);
        if let Some(room) = self.rooms.get_mut(ARENA) {
            room.add(at);
        }
    }

    /// What the gimmick does to this creature now, for whoever looks at it.
    pub fn gimmick_lines(&self, a: &Actor) -> Vec<String> {
        self.fury_line(a).into_iter().collect()
    }
}
