//! The Charnel House's rule (Chig, 2026-12-26): loose limbs lie about, and its
//! undead stitch them on as a zombie does (`natural_rules`), into any slot
//! they have free. The player may take them first.
//! What is decided is Chig's; numbers marked GUESS are not.

use super::*;
use crate::creatures::roster::Group;
use crate::mutate;
use crate::theme::Home;

/// Loose parts on a new floor (Chig: about ten).
pub const LOOSE_LIMBS: usize = 10;
/// What they are, evenly. GUESS: few undead have a slot free for a whole arm or
/// leg, more for a hand, a foot or an extra.
const LOOSE_KINDS: [Category; 3] = [Category::Limb, Category::Appendage, Category::Extra];

impl Game {
    /// Whether the creature at `idx` stitches on loose limbs because of where
    /// it is.
    pub(super) fn stitches_here(&self, idx: usize) -> bool {
        self.theme == Theme::CharnelHouse && self.actors[idx].species.is_some_and(|s| s.group() == Group::Undead)
    }

    /// Lay out the loose limbs, each in a room of its own as far as there are
    /// enough, away from the arrival and the stairs.
    pub(super) fn scatter_loose_limbs(&mut self) {
        if self.theme != Theme::CharnelHouse {
            return;
        }
        let ends = [self.arrival_room, self.stairs_room];
        let all: Vec<usize> = self.plain_rooms().into_iter().filter(|r| !ends.contains(&Some(*r))).collect();
        let mut rooms = Vec::new();
        for n in 0..LOOSE_LIMBS {
            if rooms.is_empty() {
                rooms.clone_from(&all);
            }
            if rooms.is_empty() {
                return;
            }
            let room = rooms.remove(self.rng.index(rooms.len()));
            self.lay_loose_limb(room, n);
        }
    }

    /// The `n`th loose limb of a floor, on a random tile of this room.
    pub(crate) fn lay_loose_limb(&mut self, room: usize, n: usize) {
        let Some(at) = self.find_tile(room) else { return };
        let Some(def) = self.undead_part(LOOSE_KINDS[n % LOOSE_KINDS.len()]) else { return };
        let part = Part::grown(self.ids.next(), def);
        self.floor.push((at, part));
    }

    /// A part of this kind of some undead that could live on this floor.
    fn undead_part(&mut self, kind: Category) -> Option<&'static body::PartDef> {
        let budget = floors::budgets(self.depth).1;
        // Some have no limbs at all: ask a few.
        (0..mutate::REROLLS).find_map(|_| {
            let from = mutate::pick_template(budget, Home::Only(Group::Undead), &mut self.rng);
            let body = from.body(&mut IdGen::default());
            let fits: Vec<_> = body.parts.iter().filter(|p| p.category() == kind && !p.left_alone()).collect();
            (!fits.is_empty()).then(|| fits[self.rng.index(fits.len())].def)
        })
    }
}
