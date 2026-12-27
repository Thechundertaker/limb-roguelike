//! The claiming hand (`ConquerorRule::Claims`, Chig): a limb of the player's
//! that it knocks out fights for its owner. Every second turn it strikes the
//! body it grows on, with its own attack or what its hand holds, until it has
//! 1 HP again or is gone. Once the hand breaks, the player has their limbs
//! back at 1 HP, and the hand strikes its owner instead.
//!
//! Hooks: `conqueror_after_strike`, `note_broken_parts`, `tick_conqueror`.

use super::*;
use crate::body::ConquerorRule as Rule;
use crate::body::RuleSide;

/// The most limbs a hand has at once (Chig).
pub const MOST_CLAIMED: usize = 2;
/// A claimed limb, and the hand once broken, strikes every so many of the
/// owner's turns (Chig).
pub const CLAIM_EVERY: u64 = 2;

impl Game {
    /// The hand of the actor `owner` has struck the player: it takes the limbs
    /// that weren't `down` before.
    pub(super) fn claim_limbs(&mut self, owner: u32, down: &[PartId]) {
        let Some(o) = self.index_of(owner).filter(|_| self.state == RunState::Playing) else { return };
        let body = &self.actors[0].body;
        let fresh: Vec<PartId> = body
            .limbs_down()
            .into_iter()
            .filter(|id| !down.contains(id) && body.claimed_attack(*id).is_some())
            .collect();
        for limb in fresh {
            let claimed = &mut self.actors[o].rules.conqueror.claimed;
            if claimed.len() >= MOST_CLAIMED || claimed.contains(&limb) {
                continue;
            }
            claimed.push(limb);
            let what = self.conqueror_part_name(o, Rule::Claims);
            let name = self.actors[0].body.part(limb).map_or("limb", |p| p.name());
            self.message(format!("{what} claims your {name}!"));
            let line = "It will strike you every second turn until it is healed or gone.".to_string();
            self.tell_rule(o, Rule::Claims, line);
        }
    }

    /// The claiming hand of the actor at `idx` has broken: its limbs come back.
    pub(super) fn release_claimed(&mut self, idx: usize) {
        for limb in std::mem::take(&mut self.actors[idx].rules.conqueror.claimed) {
            if let Some(p) = self.actors[0].body.part_mut(limb) {
                p.hp = p.hp.max(1);
            }
        }
        self.note_limbs(0);
    }

    /// Once per turn of the owner's.
    pub(super) fn tick_claims(&mut self, idx: usize) {
        let body = &self.actors[0].body;
        let held = |id: &PartId| body.part(*id).is_some_and(|p| p.hp < 1);
        let claimed: Vec<PartId> =
            self.actors[idx].rules.conqueror.claimed.iter().copied().filter(|id| held(id)).collect();
        self.actors[idx].rules.conqueror.claimed = claimed.clone();
        if !self.turns_of(&self.actors[idx]).is_multiple_of(CLAIM_EVERY) {
            return;
        }
        let owner = self.actors[idx].id;
        for limb in claimed {
            self.claimed_limb_strikes(owner, limb);
        }
        // (A strike may have cost the player their life, or the owner its own.)
        if let Some(i) = self.index_of(owner).filter(|_| self.state == RunState::Playing) {
            self.broken_hand_strikes(i);
        }
    }

    fn claimed_limb_strikes(&mut self, owner: u32, limb: PartId) {
        let Some(o) = self.index_of(owner).filter(|_| self.state == RunState::Playing) else { return };
        let body = &self.actors[0].body;
        let Some(atk) = body.claimed_attack(limb) else { return };
        let name = body.part(limb).map_or("limb", |p| p.name());
        let spared: Vec<PartId> = std::iter::once(limb).chain(body.children(limb)).collect();
        let source = self.actors[o].name();
        let element = self.strike_element(&self.actors[0], &atk);
        let Some(target) = self.working_part_by_size(0, &spared) else { return };
        let roll = self.rng.range(atk.damage.0, atk.damage.1);
        let dmg = (roll - self.actors[0].body.protection(target)).max(self.least_damage());
        if dmg < 1 {
            self.message(format!("Your claimed {name} strikes you, but does no harm."));
            return;
        }
        self.harm_part(0, target, element, dmg, source, &format!("Your claimed {name} strikes"), false);
    }

    /// The broken hand of the actor at `idx` strikes its own body.
    fn broken_hand_strikes(&mut self, idx: usize) {
        let hand = self.actors[idx].body.conqueror_part(Rule::Claims).filter(|(_, side)| *side == RuleSide::Enemy);
        let Some((id, Some(damage))) = hand.map(|(p, _)| (p.id, p.def.attack.as_ref().map(|a| a.damage))) else {
            return;
        };
        let Some(target) = self.working_part_by_size(idx, &[id]) else { return };
        let roll = self.rng.range(damage.0, damage.1);
        let dmg = (roll - self.actors[idx].body.protection(target)).max(self.least_damage()).max(1);
        let quiet = self.unseen(idx);
        self.harm_part(idx, target, None, dmg, "its own hand", "The broken claiming hand strikes", quiet);
    }
}
