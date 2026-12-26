//! Oddities: six plates in the floor, one for each element. Every few turns
//! the boss turns to the element of the plate that is lit, and the next plate
//! lights up.
//!
//! Hooks: `gimmick_tick`.

use super::*;

/// Turns of the fight from one element to the next. GUESS.
pub const TURN_EVERY: u32 = 6;

/// A plate in the floor, for the map and whoever points at it.
pub struct PlateSeen {
    pub at: (i32, i32),
    pub element: Element,
    /// Turns until the boss turns to it, on the lit one.
    pub lit: Option<u32>,
}

impl Game {
    /// The arena's plates, each with an element, in the order the boss goes
    /// through them: its own comes last.
    pub(super) fn lay_plates(&mut self, boss: u32) -> Gimmick {
        let own = self.actor(boss).and_then(|a| a.body.main_element());
        let mut elements = self.shuffled(Element::ALL.to_vec());
        elements.sort_by_key(|e| Some(*e) == own);
        let at = self.shuffled(self.map.tiles_of(Tile::Plate));
        Gimmick::Plates { plates: at.into_iter().zip(elements).collect(), next: 0 }
    }

    pub(in crate::game) fn shuffled<T>(&mut self, mut from: Vec<T>) -> Vec<T> {
        let mut out = Vec::new();
        while !from.is_empty() {
            out.push(from.swap_remove(self.rng.index(from.len())));
        }
        out
    }

    pub(super) fn change_element(&mut self) {
        let Some(fight) = self.boss.as_mut() else { return };
        let id = fight.id;
        let Gimmick::Plates { plates, next } = &mut fight.gimmick else { return };
        let Some((_, e)) = plates.get(*next).copied() else { return };
        *next = (*next + 1) % plates.len();
        // (Dead for now: it will rise again.)
        let Some(idx) = self.index_of(id) else { return };
        let was = self.actors[idx].name();
        crate::mutate::turn_body(&mut self.actors[idx].body, e);
        self.rename_boss(idx, e);
        self.message(format!("A plate flares, and the {was} turns to {}!", e.name().to_lowercase()));
        self.cue_at(idx, Sound::Place(Place::Spring));
    }

    /// Its type's name with the new element in it, and its own after that.
    fn rename_boss(&mut self, idx: usize, e: Element) {
        let Some(kind) = self.kinds.first().filter(|k| k.role == Role::FloorBoss) else { return };
        let name = crate::mutate::kind_of_element(kind.species, &kind.proto, &kind.history, e).1;
        let a = &mut self.actors[idx];
        a.label = Some(name);
        if let Some((given, _)) = a.given {
            a.given = Some((given, crate::mutate::intern(&format!("{name} {given}"))));
        }
    }

    /// The plates in view while the fight is on.
    pub fn plates_seen(&self) -> Vec<PlateSeen> {
        let Some(Gimmick::Plates { plates, next }) = self.gimmick() else { return Vec::new() };
        let turn = self.boss.as_ref().map_or(0, |b| b.turns);
        let left = TURN_EVERY - turn % TURN_EVERY;
        let seen = plates.iter().enumerate().filter(|(_, (at, _))| self.in_view(*at));
        seen.map(|(i, (at, element))| PlateSeen { at: *at, element: *element, lit: (i == *next).then_some(left) })
            .collect()
    }

    /// For whoever points at a plate.
    pub fn plate_note(&self, at: (i32, i32)) -> Option<String> {
        let p = self.plates_seen().into_iter().find(|p| p.at == at)?;
        let e = p.element.name();
        Some(match p.lit {
            Some(turns) => format!("{e}, lit: the boss turns to {} in {}.", e.to_lowercase(), turns_text(turns)),
            None => format!("{e}. It lights up before the boss turns to it."),
        })
    }
}
