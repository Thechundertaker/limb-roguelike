//! What the affixes on alien parts do that nothing else did before: a second
//! strike (`StrikesTwice`), hits that pass through (`PassesThrough`), pulling
//! a target closer (`PullsCloser`), more mulch from kills (`MulchFromKills`)
//! and quick swaps (`QuickSwaps`). The affixes are in `body/alien_affixes.rs`.

use super::strange_strikes::on_part_or_limb;
use super::*;

/// The most hits in a hundred that pass through one body, however many
/// parts let them. GUESS.
const MOST_PASS_THROUGH: i32 = 40;

/// An effect's amount summed over the working parts of a body.
fn total(body: &Body, amount: fn(ExtraEffect) -> i32) -> i32 {
    body.parts.iter().flat_map(|p| p.working_effects()).map(amount).sum()
}

impl Game {
    /// Hook after each melee attack: the part that struck may strike the
    /// same target once more. Never a held weapon, and never a third time.
    pub(super) fn strike_twice(&mut self, att_id: u32, def_id: u32, atk: &Attack, aim: Option<PartId>, chance: i32) {
        if atk.weapon.is_some() || self.state != RunState::Playing {
            return;
        }
        let (Some(att), Some(def)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
        let Some(part) = self.actors[att].body.part(atk.source) else { return };
        let again = part.working_effects().map(|e| if let ExtraEffect::StrikesTwice(x) = e { x } else { 0 }).sum();
        if again == 0 || distance(self.actors[att].pos, self.actors[def].pos) > 1 || self.actors[def].swallowed() {
            return;
        }
        if !self.rng.percent(again) {
            return;
        }
        let line = format!("{} strikes again.", self.actors[att].owned(atk.source_name));
        self.message(line);
        let aim = aim.filter(|id| self.actors[def].body.part(*id).is_some());
        let before = self.melee_before(att, def);
        let dealt = self.strike(att, def, atk, aim, chance);
        self.after_melee(before, atk, dealt);
    }

    /// Hook in `rules_before_hit`: a hit that would land may pass through a
    /// body with phasing parts (logged; it is then a miss).
    pub(super) fn hit_phases_through(&mut self, att: usize, def: usize, atk: &Attack) -> bool {
        let chance = total(&self.actors[def].body, |e| if let ExtraEffect::PassesThrough(x) = e { x } else { 0 });
        let chance = chance.min(MOST_PASS_THROUGH);
        if chance == 0 || !self.rng.percent(chance) {
            return false;
        }
        self.tell_passes_through(att, def, atk, chance);
        true
    }

    /// Hook in `rules_after_hit`: a hit by a magnetic part, or by what grows
    /// on the end of a magnetic limb, pulls its target a tile closer.
    pub(super) fn pull_closer(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        let (Some(a), Some(d)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
        if !on_part_or_limb(&self.actors[a].body, atk.source, ExtraEffect::PullsCloser) {
            return;
        }
        let (from, at) = (self.actors[a].pos, self.actors[d].pos);
        let to = (at.0 + (from.0 - at.0).signum(), at.1 + (from.1 - at.1).signum());
        let held = !self.actors[d].rules.grab.held.is_empty() || self.actors[d].swallowed();
        let free = self.can_stand(d, to) && !self.occupied(to) && self.may_enter(d, to);
        if distance(from, at) <= 1 || held || !free {
            return;
        }
        self.actors[d].pos = to;
        let line = format!("{} pulls {} closer.", self.actors[a].owned(atk.source_name), self.object(d));
        self.message(line);
        self.refresh_grips();
        if d == 0 {
            self.update_fov();
        }
    }

    /// Hook in `cut_inner`: the mulch of a kill of the player's, with what
    /// their greedy parts add to it.
    pub(super) fn greedy_mulch(&self, killer: &str, amount: u32) -> u32 {
        if self.is_creature_name(killer) {
            return amount;
        }
        let more = total(&self.player().body, |e| if let ExtraEffect::MulchFromKills(x) = e { x } else { 0 });
        amount + (amount as f32 * more as f32 / 100.0).round() as u32
    }
}

/// What swapping one of the parts of `body`, the player's, for a loose one
/// takes.
pub fn swap_cost(body: &Body) -> i32 {
    let quick = body.parts.iter().any(|p| p.working_effects().any(|e| e == ExtraEffect::QuickSwaps));
    if quick {
        TURN
    } else {
        SWAP_COST
    }
}
