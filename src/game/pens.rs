//! The Menagerie's rule (single-type floors handoff): every pen holds a
//! different animal (Chig). The floor rolls more types than the usual six,
//! as many as it finds free letters for, and once each has a pen they come
//! again, never in rooms next to each other. The guardian and the refill
//! creatures come from the first six.

use super::floors::{LOW_MUTATION_SHARES, MAIN_KINDS};
use super::*;
use crate::mutate::Kind;

/// The roles further types get, over and over: three low and two medium, as
/// among the first six. GUESS.
const PEN_ROLES: [(Role, f32); 5] = [
    (Role::Low, LOW_MUTATION_SHARES[0]),
    (Role::Medium, 1.0),
    (Role::Low, LOW_MUTATION_SHARES[1]),
    (Role::Medium, 1.0),
    (Role::Low, LOW_MUTATION_SHARES[2]),
];

/// Add types to a Menagerie's, each with a letter of its own, until none of
/// `PEN_ROLES` finds a free one.
pub(super) fn add_pen_kinds(kinds: &mut Vec<Kind>, (low, medium): (f32, f32), theme: Theme, rng: &mut Rng) {
    let mut taken: Vec<char> = kinds.iter().map(Kind::letter).collect();
    let mut failed = 0;
    for (role, share) in PEN_ROLES.into_iter().cycle() {
        if failed == PEN_ROLES.len() {
            break;
        }
        let budget = if role == Role::Low { low } else { medium };
        let kind = crate::mutate::make_kind_with(role, budget, share, false, &taken, theme.home(), rng);
        if taken.contains(&kind.letter()) || crate::mutate::is_smart(&kind) {
            failed += 1;
            continue;
        }
        failed = 0;
        taken.push(kind.letter());
        kinds.push(kind);
    }
}

impl Game {
    /// The species already placed in `room` and in the rooms round it: those
    /// with no more than a wall between, at a corner too.
    fn pen_neighbours(&self, room: usize) -> Vec<Species> {
        let r = self.rooms[room];
        let near = |o: &Room| {
            let gap = crate::mapgen::WALL;
            o.x <= r.x + r.w + gap && r.x <= o.x + o.w + gap && o.y <= r.y + r.h + gap && r.y <= o.y + o.h + gap
        };
        let close: Vec<bool> = self.rooms.iter().map(near).collect();
        self.actors.iter().filter(|a| a.mind.room.is_some_and(|o| close[o])).filter_map(|a| a.species).collect()
    }

    /// Those of `kinds` (indices into `Game::kinds`) that may live in `room`:
    /// in a Menagerie the ones with the fewest pens that aren't next door,
    /// elsewhere all of them.
    pub(super) fn kinds_for_pen(&self, room: usize, kinds: Vec<usize>) -> Vec<usize> {
        if self.theme != Theme::Menagerie {
            return kinds;
        }
        let next_door = self.pen_neighbours(room);
        let pens = |k: &usize| {
            let s = Some(self.kinds[*k].species);
            let mut rooms: Vec<usize> =
                self.actors.iter().filter(|a| a.species == s).filter_map(|a| a.mind.room).collect();
            rooms.sort_unstable();
            rooms.dedup();
            rooms.len()
        };
        let free: Vec<usize> = kinds.iter().copied().filter(|k| !next_door.contains(&self.kinds[*k].species)).collect();
        let Some(fewest) = free.iter().map(pens).min() else { return kinds };
        free.into_iter().filter(|k| pens(k) == fewest).collect()
    }

    /// A Menagerie's vault guard for `room` where no letter is left for a type
    /// of its own: one of the floor's animals from further off, mutated up to
    /// the guard's budget. None if `guard` has a letter of its own.
    pub(super) fn pen_guard(&mut self, room: usize, guard: &Kind, budget: f32) -> Option<Kind> {
        if self.theme != Theme::Menagerie || !self.kinds.iter().any(|k| k.letter() == guard.letter()) {
            return None;
        }
        let known: Vec<usize> =
            (0..self.kinds.len()).filter(|k| matches!(self.kinds[*k].role, Role::Low | Role::Medium)).collect();
        let fit = self.kinds_for_pen(room, known);
        for _ in 0..crate::mutate::REROLLS {
            let k = self.pick(&fit);
            let guard = crate::mutate::mutate_further(&self.kinds[k], budget, &mut self.rng);
            if !crate::mutate::is_smart(&guard) {
                return Some(Kind { role: Role::Guard, ..guard });
            }
        }
        None
    }

    /// The types the guardian of this floor may come from (the first six).
    pub(super) fn guardian_kinds(&self) -> Vec<Kind> {
        let main: Vec<usize> = (0..self.kinds.len().min(MAIN_KINDS)).collect();
        let kinds = match self.stairs_room {
            Some(r) => self.kinds_for_pen(r, main),
            None => main,
        };
        kinds.into_iter().map(|k| self.kinds[k].clone()).collect()
    }
}
