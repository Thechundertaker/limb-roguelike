//! Mundane animals: each time the boss loses a part it gets faster and
//! wilder, so cutting it up has a price.
//!
//! Hooks: `rules_after_cut`, `actor_speed`, `strike_damage`.

use super::*;

/// Speed and damage on every hit for each part lost. GUESS.
pub const FURY_SPEED: i32 = 8;
pub const FURY_DAMAGE: i32 = 1;
/// Parts past this many add nothing. GUESS.
pub const FURY_MOST: u32 = 8;

impl Game {
    /// The boss at `idx` lost a part (with whatever hung on it) and lives.
    pub(in crate::game) fn fury_grows(&mut self, idx: usize) {
        if !self.is_floor_boss(self.actors[idx].id) {
            return;
        }
        let Some(Gimmick::Fury { lost }) = self.boss.as_mut().map(|b| &mut b.gimmick) else { return };
        *lost += 1;
        if *lost <= FURY_MOST {
            let line = format!("The {} rages: it is faster and hits harder now!", self.actors[idx].name());
            self.message(line);
        }
    }

    /// How many lost parts count for this creature: 0 for all but such a boss.
    fn fury(&self, who: &Actor) -> i32 {
        match &self.boss {
            Some(b) if b.id == who.id => match b.gimmick {
                Gimmick::Fury { lost } => lost.min(FURY_MOST) as i32,
                _ => 0,
            },
            _ => 0,
        }
    }

    pub fn fury_speed(&self, who: &Actor) -> i32 {
        FURY_SPEED * self.fury(who)
    }

    pub fn fury_damage(&self, who: &Actor) -> i32 {
        FURY_DAMAGE * self.fury(who)
    }

    /// What it adds to a hit with `atk`: nothing to one that does no damage.
    pub(in crate::game) fn fury_on_hit(&self, att: usize, atk: &Attack) -> i32 {
        if atk.damage.1 > 0 {
            self.fury_damage(&self.actors[att])
        } else {
            0
        }
    }

    pub(super) fn fury_line(&self, who: &Actor) -> Option<String> {
        let (speed, damage) = (self.fury_speed(who), self.fury_damage(who));
        (speed > 0).then(|| format!("Raging: +{speed} speed, +{damage} damage"))
    }
}
