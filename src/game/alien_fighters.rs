//! The run's aliens on a floor (`creatures::alien_builder` builds them): how
//! one gets there, what it carries, and its core. It has no species. Its name
//! is in its own language, so only a tier 4 mind reads it (`alien_script`).

use super::alien_sounds::Strange;
use super::alien_speech::Remark;
use super::final_offer::SERGEANT;
use super::*;
use crate::alien_script::Weight;
use crate::creatures::alien_builder::{aliens_of_run, Alien};
use crate::creatures::conqueror_builder::Conqueror;
use crate::names::Name;

/// The map's letter for an alien, which nothing else uses.
pub(super) const ALIEN_GLYPH: char = '&';
/// The fewest and the most pieces of gear an alien has. GUESS.
const ALIEN_GEAR: (i32, i32) = (2, 3);
/// Quality steps above the floor's rolls for its gear. GUESS.
const ALIEN_GEAR_STEPS: usize = 1;
/// Pieces tried before it makes do with fewer.
const GEAR_TRIES: usize = 60;

/// What marks an actor as an alien, or as something an alien shed.
#[derive(Clone, Copy, Debug, Default, PartialEq, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct AlienState {
    /// It is on the aliens' side: none of them fights another.
    pub sides_with_aliens: bool,
    /// An alien's name as itself would write it.
    #[serde(with = "crate::save::by_name")]
    pub own_name: Option<Name>,
    /// It is the Sergeant, waiting to be spoken to (`final_offer`).
    pub at_ease: bool,
    /// The player's turn it last said something on (`alien_speech`).
    pub spoke: Option<u64>,
}

impl AlienState {
    /// Whether it is one of the run's aliens, not just on their side.
    pub fn is_alien(&self) -> bool {
        self.own_name.is_some()
    }
}

impl Game {
    /// Put the run's alien number `which` on the tile `pos`, worth about
    /// `budget` points before its gear, and return its id. None if there is
    /// no such alien.
    pub fn add_alien(&mut self, which: usize, budget: f32, pos: (i32, i32)) -> Option<u32> {
        let alien = aliens_of_run(self.seed).into_iter().nth(which)?;
        self.place_alien(&alien, budget, pos)
    }

    /// Put one of the run's conquerors on the tile `pos`, like `add_alien`.
    pub fn add_conqueror(&mut self, who: Conqueror, budget: f32, pos: (i32, i32)) -> Option<u32> {
        let id = self.place_alien(&who.of_run(self.seed), budget, pos)?;
        self.actors.iter_mut().find(|a| a.id == id)?.body.prowess = who.prowess(self.depth);
        Some(id)
    }

    fn place_alien(&mut self, alien: &Alien, budget: f32, pos: (i32, i32)) -> Option<u32> {
        let (body, points) = alien.body(budget);
        let mut body = body.reissued(&mut self.ids);
        let tougher = points - body.total_points();
        let pack = self.arm_alien(&mut body);
        let id = self.place_creature(None, body, pack, pos);
        let bold = |a: &Actor| a.body.size_class() >= 5;
        let a = self.actors.iter_mut().find(|a| a.id == id)?;
        a.points += tougher;
        a.look = Some((ALIEN_GLYPH, bold(a)));
        a.mind.fixed = Some(Temperament::Aggressive);
        a.unfed = true; // aliens ignore feeding (Chig)
        a.rules.alien = AlienState { sides_with_aliens: true, own_name: Some(alien.name), ..Default::default() };
        self.read_alien_parts();
        Some(id)
    }

    /// Give an alien its gear: worked pieces it can use, none that it would
    /// fight better without. Returns what goes in its pack.
    fn arm_alien(&mut self, body: &mut Body) -> Vec<Gear> {
        let bases = special_rooms::prize_bases();
        let mut left = self.rng.range(ALIEN_GEAR.0, ALIEN_GEAR.1);
        let mut pack = Vec::new();
        for _ in 0..GEAR_TRIES {
            if left == 0 {
                break;
            }
            let base = self.pick(&bases);
            let gear = self.roll_better_gear(base, ALIEN_GEAR_STEPS);
            if gear.roll.cursed {
                continue;
            }
            let mut trial = body.clone();
            let Some(packed) = self.fit_gear(gear, &mut trial) else { continue };
            if weapons_to_shed(&trial, &packed, true).is_empty() {
                *body = trial;
                pack.extend(packed);
                left -= 1;
            }
        }
        pack
    }

    /// Name every alien as the player reads it now. Part of
    /// `read_alien_parts`.
    pub(super) fn read_alien_names(&mut self) {
        let reading = self.alien_reading();
        for i in 1..self.actors.len() {
            // The Sergeant is called that by everyone.
            let sergeant = self.actors[i].label == Some(SERGEANT);
            if let Some(name) = self.actors[i].rules.alien.own_name.filter(|_| !sergeant) {
                self.actors[i].label = Some(crate::mutate::intern(&reading.read(name, Weight::Light)));
            }
        }
    }

    /// Hook in `resolve_strike`: a hit that hurts an alien's core and doesn't
    /// kill it gives the core away (Chig).
    pub(super) fn shudder(&mut self, idx: usize, hit: PartId, spilled: Option<PartId>) {
        let body = &self.actors[idx].body;
        if body.is_alive() && [Some(hit), spilled].into_iter().flatten().any(|id| body.is_core(id)) {
            self.message(format!("The whole body of {} shudders.", self.object(idx)));
            self.cue_at(idx, Sound::Alien(Strange::Shudders));
            self.alien_remarks(idx, Remark::CoreHurt);
        }
    }
}

/// For tests outside `game`.
#[cfg(test)]
impl Game {
    pub fn test_add_young(&mut self, parent: usize, species: Species, pos: (i32, i32)) {
        self.add_young(parent, species, pos);
    }
}
