//! Creature batch 3, mundane animals: the two new rules.
//!
//! - Tongue pull (`ExtraEffect::TonguePull`, the chameleon): the part's
//!   natural ranged attack, on a hit from 2 or more tiles away, drags
//!   the target along the line to the tile next to the user, if that
//!   tile is free. A held or swallowed target stays put.
//! - Fear-proof (`ExtraEffect::FearProof`, the honey badger): never
//!   Frightened, neither by a timed status nor by a fear aura.
//!
//! The tongue is an ordinary natural ranged attack, so creatures pick it
//! like any shot (`enemy_try_ranged`) and a player who grafts it fires it
//! from the shot menu or its ability key (`AbilityKind::Ranged`).
//!
//! Hooks (one line each in the shared code):
//! - `Game::fire_natural`: `b3t_after_shot` (a tongue's hit drags).
//! - `Game::inflict`: `b3t_shrugs_fear` (fright is shrugged off).
//! - `Game::aura_power`: `b3t_fear_proof` (fear auras don't reach it).

use super::status_fx::{capitalised, owned_text};
use super::*;
use crate::status::StatusKind;

/// The reach of the tongue pull on part `part`, if it has one.
pub fn b3t_tongue_reach(body: &Body, part: PartId) -> Option<i32> {
    body.part(part)?.extras().find_map(|e| match e {
        ExtraEffect::TonguePull(r) => Some(r),
        _ => None,
    })
}

/// Whether the body is never Frightened (`ExtraEffect::FearProof`).
pub fn b3t_fear_proof(body: &Body) -> bool {
    body.parts.iter().any(|p| p.extras().any(|e| e == ExtraEffect::FearProof))
}

impl Game {
    /// Hook at the end of `fire_natural`: a tongue that hit (`hit`, the
    /// id of whoever the shot landed on) from 2 or more tiles away drags
    /// its target to the tile next to the user, one step from the user
    /// toward the target, if that tile is open floor with nobody on it.
    /// Logged either way.
    pub(super) fn b3t_after_shot(&mut self, att_id: u32, part: PartId, hit: Option<u32>) {
        if self.state != RunState::Playing {
            return;
        }
        let Some(a) = self.index_of(att_id) else { return };
        if b3t_tongue_reach(&self.actors[a].body, part).is_none() {
            return;
        }
        let Some(v) = hit.and_then(|id| self.index_of(id)) else { return };
        let (from, at) = (self.actors[a].pos, self.actors[v].pos);
        if distance(from, at) <= 1 {
            return;
        }
        let to = (from.0 + (at.0 - from.0).signum(), from.1 + (at.1 - from.1).signum());
        let part_name = self.actors[a].body.part(part).map_or("tongue", |p| p.name());
        let tongue = capitalised(&owned_text(self.actors[a].is_player(), self.actors[a].name(), part_name));
        let whom = self.object(v);
        let victim = &self.actors[v];
        let held = !victim.rules.grab.held.is_empty() || victim.swallowed();
        let free = self.can_stand(v, to) && !self.occupied(to) && self.may_enter(v, to);
        if held || !free {
            self.message(format!("{tongue} can't drag {whom} in."));
            return;
        }
        self.actors[v].pos = to;
        self.message(format!("{tongue} drags {whom} in."));
        // Grips the dragged one held on others no longer reach.
        self.refresh_grips();
        if v == 0 {
            self.update_fov();
        }
    }

    /// Hook at the top of `inflict`: a fear-proof body shrugs off fright.
    /// True if it did.
    pub(super) fn b3t_shrugs_fear(&mut self, victim: usize, kind: StatusKind) -> bool {
        if kind != StatusKind::Frightened || !b3t_fear_proof(&self.actors[victim].body) {
            return false;
        }
        let a = &self.actors[victim];
        let line = if a.is_player() {
            "You shrug off the fear.".to_string()
        } else {
            format!("The {} shrugs off the fear.", a.name())
        };
        if !self.unseen(victim) {
            self.message(line);
        }
        true
    }
}
