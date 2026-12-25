//! Mythic beasts: springs among the trees. Once it is badly hurt the boss
//! breaks off to bathe in the nearest one, which mends it and runs dry
//! (`game::springs`). The player can drain a spring first by stepping in,
//! hurt or not.
//!
//! Hooks: `rules_ai_act` (`boss_goes_its_way`), `spring_heals`.

use super::*;

/// The share of its HP, in percent, below which the boss looks for a spring.
/// GUESS.
pub const BATHE_BELOW: i32 = 75;

impl Game {
    /// Whether whoever steps into a spring drains it even with nothing to heal.
    pub(in crate::game) fn drains_springs(&self, idx: usize) -> bool {
        idx == 0 && matches!(self.gimmick(), Some(Gimmick::Springs))
    }

    /// The hurt boss's step towards a spring, if it takes one.
    pub(super) fn go_bathe(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        let (hp, max) = a.body.parts.iter().fold((0, 0), |(h, m), p| (h + p.hp.max(0), m + p.max_hp()));
        if hp * 100 >= max * BATHE_BELOW {
            return false;
        }
        let me = a.pos;
        let mut springs = self.map.tiles_of(Tile::Spring);
        springs.retain(|t| !self.occupied(*t) && self.rooms.get(ARENA).is_some_and(|r| r.contains(*t)));
        springs.sort_by_key(|t| (distance(me, *t), *t));
        springs.into_iter().any(|t| self.step_toward(idx, t))
    }
}
