//! Creature batch 3 (arthropods): the corroding bite (`ExtraEffect::Corrode`).
//!
//! Each bite that lands (a melee head attack, not a held weapon) strips
//! the attacker's total `Corrode` from the protection of the part it hit,
//! down to 0, for good: the part's `corroded` count goes up and
//! `Body::protection` takes it off. It works on a hit that armour stopped
//! too (the bite still touched the part), and before the hit's damage,
//! which was already worked out with the old armour.
//!
//! Hook (one line in the shared code): `Game::resolve_strike`, right after
//! the hit's log line.

use super::status_fx::capitalised;
use super::*;
use crate::creatures::rules_b2::is_head_attack;

/// Total `Corrode` on a body (its live extras: a shut-down fire bane's
/// part does not count).
pub fn total_corrode(body: &Body) -> i32 {
    body.parts
        .iter()
        .flat_map(|p| p.working_effects())
        .map(|e| if let ExtraEffect::Corrode(n) = e { n } else { 0 })
        .sum()
}

impl Game {
    /// A landed hit of `atk` on `target`: if it is a corroding bite, the
    /// part loses protection. Returns how much it lost.
    pub(super) fn corrode_gear(&mut self, att: usize, def: usize, atk: &Attack, target: PartId) -> i32 {
        if atk.range.is_some() || atk.weapon.is_some() {
            return 0;
        }
        let ab = &self.actors[att].body;
        if !is_head_attack(ab, atk.source) {
            return 0;
        }
        let n = total_corrode(ab);
        let before = self.actors[def].body.protection(target);
        let strip = n.min(before);
        if strip <= 0 {
            return 0;
        }
        let Some(p) = self.actors[def].body.part_mut(target) else { return 0 };
        p.corroded += strip;
        let name = p.name();
        let left = before - strip;
        let owner = if self.actors[def].is_player() { "your".to_string() } else { self.owner(def) };
        self.message(format!("{} {name} corrodes (protection {before} to {left}).", capitalised(&owner)));
        strip
    }
}
