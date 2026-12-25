//! What alien parts sense and hide: seeing through walls
//! (`SeesThroughWalls`), knowing where every creature is (`SensesAll`),
//! never being blinded (`BlindProof`) and going unseen from afar
//! (`HardToSee`).
//!
//! What is sensed is known, not seen: like the stairs' view it shows on the
//! map and a creature comes for it, but nobody can aim at it.

use super::*;
use crate::status::StatusKind;

impl Body {
    /// How far off the body knows of a creature that walls hide: 0 for
    /// nearly every body, everywhere with an antenna.
    pub fn sense_range(&self) -> i32 {
        let sense = |e| match e {
            ExtraEffect::SeesThroughWalls(n) => n,
            ExtraEffect::SensesAll => i32::MAX,
            _ => 0,
        };
        self.parts.iter().flat_map(|p| p.working_effects()).map(sense).max().unwrap_or(0)
    }

    /// Never Blinded.
    pub fn blind_proof(&self) -> bool {
        self.parts.iter().flat_map(|p| p.working_effects()).any(|e| e == ExtraEffect::BlindProof)
    }

    /// Whether eyes `tiles` off miss the body altogether.
    fn unseen_from(&self, tiles: i32) -> bool {
        let hides = |e| if let ExtraEffect::HardToSee(n) = e { Some(n) } else { None };
        self.parts.iter().flat_map(|p| p.working_effects()).filter_map(hides).min().is_some_and(|n| tiles > n)
    }
}

impl Game {
    /// Whether the player misses the creature `a` even with its tile in view:
    /// it hides (`is_hidden`), or is too far off to make out.
    pub fn out_of_sight(&self, a: &Actor) -> bool {
        self.is_hidden(a) || !a.is_player() && a.body.unseen_from(distance(a.pos, self.player().pos))
    }

    /// Whether the actor at `idx` is too far from the one at `other` to make
    /// it out. One that senses it knows it is there all the same.
    pub(super) fn too_far_to_see(&self, idx: usize, other: usize) -> bool {
        let (a, b) = (&self.actors[idx], &self.actors[other]);
        let d = distance(a.pos, b.pos);
        b.body.unseen_from(d) && d > a.body.sense_range()
    }

    /// Whether the creature at `idx` knows of the actor at `other` without
    /// seeing it.
    pub(super) fn senses(&self, idx: usize, other: usize) -> bool {
        distance(self.actors[idx].pos, self.actors[other].pos) <= self.actors[idx].body.sense_range()
    }

    /// Hook in `inflict`: a blind-proof body shrugs off blinding. True if it
    /// did.
    pub(super) fn shrugs_blindness(&mut self, victim: usize, kind: StatusKind) -> bool {
        if kind != StatusKind::Blinded || !self.actors[victim].body.blind_proof() {
            return false;
        }
        if !self.unseen(victim) {
            let a = &self.actors[victim];
            let shrugs = if a.is_player() { "shrug" } else { "shrugs" };
            self.message(format!("{} {shrugs} off the blinding.", self.subject(victim)));
        }
        true
    }

    /// Hook in `update_fov`: the tiles the player sees through walls are in
    /// view.
    pub(super) fn show_through_walls(&mut self) {
        let see = |e| if let ExtraEffect::SeesThroughWalls(n) = e { Some(n) } else { None };
        let me = self.player();
        let Some(n) = me.body.parts.iter().flat_map(|p| p.working_effects()).filter_map(see).max() else { return };
        let (at, n) = (me.pos, n.min(self.actor_vision(me)));
        for y in at.1 - n..=at.1 + n {
            for x in at.0 - n..=at.0 + n {
                self.show_tile((x, y));
            }
        }
    }

    /// Hook in `update_fov`, after what is in view was marked as explored:
    /// the creatures the player senses are in view, and only they.
    pub(super) fn show_sensed(&mut self) {
        let range = self.player().body.sense_range();
        if range == 0 {
            return;
        }
        let me = self.player().pos;
        let sensed: Vec<(i32, i32)> =
            self.actors[1..].iter().filter(|a| !a.swallowed() && distance(a.pos, me) <= range).map(|a| a.pos).collect();
        for pos in sensed {
            self.show_tile(pos);
        }
    }

    fn show_tile(&mut self, pos: (i32, i32)) {
        if let Some(v) = self.map.index(pos).and_then(|i| self.visible.get_mut(i)) {
            *v = true;
        }
    }
}

/// For tests outside `game`.
#[cfg(test)]
impl Game {
    pub fn can_target_for_test(&self, idx: usize, t: usize) -> bool {
        self.can_target(idx, t)
    }
}
