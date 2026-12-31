//! Springs (Sacred Grove, single-type floors handoff): two or three a
//! floor. A spring heals the first hurt one to step in, the player or a
//! creature, like a mending potion of the floor's strength, and is plain
//! shallow water from then on (Chig). Creatures don't seek one out.
//! GUESS: someone with nothing to heal leaves it as it is, except that the
//! player drains the springs of a boss's arena (`boss_gimmicks::springs`).

use super::*;

impl Game {
    /// Hook in `settle_terrain`: the actor at `idx` just stepped onto its
    /// tile.
    pub(crate) fn spring_heals(&mut self, idx: usize) {
        let a = &self.actors[idx];
        let (x, y) = a.pos;
        if self.map.tile(x, y) != Tile::Spring {
            return;
        }
        if !a.body.parts.iter().any(|p| p.hp < p.max_hp()) {
            if self.drains_springs(idx) {
                self.change_tile((x, y), Tile::Shallow);
                self.message("You stir up the spring until it runs dry.".to_string());
                self.cue_at(idx, Sound::Place(Place::Spring));
            }
            return;
        }
        self.change_tile((x, y), Tile::Shallow);
        if !self.unseen(idx) {
            self.message(format!("The spring heals {}, and runs dry.", self.object(idx)));
            self.cue_at(idx, Sound::Place(Place::Spring));
        }
        self.mend_parts(idx, crate::consumables::potency(self.depth));
        self.note_limbs(idx);
    }

    /// What a spring does, for whoever points at one.
    pub(super) fn spring_note(&self) -> String {
        let n = crate::consumables::potency(self.depth);
        let parts = if n == 1 { "most hurt part".to_string() } else { format!("{n} most hurt parts") };
        format!("Heals the {parts} of the first wounded creature (or you) to step in, then runs dry.")
    }
}
