//! The Battlefield's rule (single-type floors handoff): one in four of what
//! the player kills there gets up once more, at half health (Chig). It
//! goes through rise again (`grips_and_rising`): the corpse lies for
//! `RISE_TURNS` turns, and only the last death scores, rots or drops
//! parts, so nothing pays twice. Guardians stay down, and nothing that has
//! risen before, by this or by a rule of its own, rises by it (Chig).
//! Unlike rise again, no element keeps it down.

use super::grips_and_rising::PlannedRise;
use super::*;

/// Percent of kills that get up again (Chig: one in four).
pub const SECOND_LIFE_CHANCE: i32 = 25;

impl Game {
    /// Whether some of what dies on this floor gets up again. Every creature
    /// here keeps its type's body (`Actor::proto`) to rise in.
    pub(super) fn has_second_lives(&self) -> bool {
        self.theme == Theme::Battlefield
    }

    /// The creature at `idx` was just killed by `killer`, and no rule of its
    /// own raises it: whether it gets up once more. `heart`: it had an ash
    /// heart, which raises it instead.
    pub(super) fn second_life(&mut self, idx: usize, killer: &str, heart: bool) -> Option<PlannedRise> {
        if heart {
            return None;
        }
        // An undead boss gets up whoever killed it.
        if let Some(rise) = self.boss_rises_once(idx) {
            return Some(rise);
        }
        if !self.has_second_lives() {
            return None;
        }
        let a = &self.actors[idx];
        let again = a.rules.rl3.risen > 0 || a.rules.d3.risen;
        if a.is_player()
            || a.role == Some(Role::Guardian)
            || again
            || self.ally_no_score(idx)
            || self.is_creature_name(killer)
        {
            return None;
        }
        self.rng.percent(SECOND_LIFE_CHANCE).then_some(PlannedRise::Rises { seals: 0 })
    }
}
