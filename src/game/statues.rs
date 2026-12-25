//! The Workshop's rule (subtype floors handoff): its constructs stand still
//! as statues until the player comes within `WAKE_REACH` tiles or one is
//! hit, which wakes those as near to it too (Chig). The loner and the guardian
//! are awake, and so is a vault's guard (GUESS: its prizes would be free).
//! Whoever fills in for a construct is awake (GUESS). Other creatures take a
//! statue for one: they neither wake it nor fight it.

use super::*;
use crate::item_roll::CreatureFamily;

/// How near wakes a statue (Chig). GUESS: in plain sight only, so not
/// through a wall.
pub const WAKE_REACH: i32 = 3;

impl Game {
    /// Hook in `spawn_kind`: whether a creature of this role starts as a
    /// statue here. Never in the arena, where the balance sim fights.
    pub(super) fn starts_as_statue(&self, species: Species, role: Role) -> bool {
        self.theme == Theme::Workshop
            && !self.arena
            && matches!(role, Role::Low | Role::Medium | Role::Backfill)
            && species.families().contains(&CreatureFamily::Construct)
    }

    /// Hook at the start of `enemy_act`: a statue's turn. True if it stood
    /// still, or spent the turn waking up (GUESS: so you see it coming).
    pub(super) fn statue_act(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        if !a.rules.statue {
            return false;
        }
        let at = a.pos;
        // Gas, fire and the like wake it as a hit does.
        if a.allied() || a.body.parts.iter().any(|p| p.hp < p.max_hp()) {
            self.wake_statues(at);
            return false;
        }
        let you = &self.actors[0];
        if !you.swallowed() && self.wakes(at, you.pos) && !self.overlooks(idx, 0) {
            self.actors[idx].rules.statue = false;
            self.say_woken(vec![idx]);
        }
        true
    }

    fn wakes(&self, statue: (i32, i32), by: (i32, i32)) -> bool {
        distance(statue, by) <= WAKE_REACH && self.map.line_of_sight(statue, by)
    }

    /// A statue on `at` was hit: it wakes, if it is still there, and so do
    /// those near it.
    pub(super) fn wake_statues(&mut self, at: (i32, i32)) {
        let woken: Vec<usize> = (1..self.actors.len())
            .filter(|i| self.actors[*i].rules.statue && self.wakes(self.actors[*i].pos, at))
            .collect();
        for i in &woken {
            self.actors[*i].rules.statue = false;
        }
        self.say_woken(woken);
    }

    /// Say who came to life, of those in sight.
    fn say_woken(&mut self, mut who: Vec<usize>) {
        who.retain(|i| self.in_view(self.actors[*i].pos));
        let line = match who[..] {
            [] => return,
            [i] => format!("The {} comes to life!", self.actors[i].name()),
            _ => format!("{} statues come to life!", who.len()),
        };
        let was = std::mem::replace(&mut self.mute, false);
        self.message(line);
        self.mute = was;
    }
}
