//! Wall step (`WallStep`, the phase leg): through a wall one tile thick to
//! the open tile behind it, then a wait. The player's is an ability with a
//! direction prompt, like a leap.

use super::alien_sounds::Strange;
use super::status_fx::turns_text;
use super::*;

/// How many tiles shorter the way must get for a creature to step through a
/// wall. GUESS.
const WORTH_STEPS: usize = 4;

impl Game {
    /// Turns until the actor can step through a wall again (0: now), or None
    /// if it can't at all.
    pub fn wall_step_wait(&self, who: &Actor) -> Option<u64> {
        let on = |p: &&Part| self.ability_on(who.id, p.def, AbilityKind::WallStep);
        let every = |e| if let ExtraEffect::WallStep(t) = e { Some(t) } else { None };
        let every = who.body.parts.iter().filter(on).flat_map(|p| p.working_effects()).filter_map(every).min()?;
        Some(who.rules.last_wall_step.map_or(0, |t| (t + every as u64).saturating_sub(self.turns_of(who))))
    }

    /// Where a step through the wall in this direction ends, if there is a
    /// wall there and room behind it.
    pub(super) fn behind_wall(&self, idx: usize, (dx, dy): (i32, i32)) -> Option<(i32, i32)> {
        let me = self.actors[idx].pos;
        let to = (me.0 + 2 * dx, me.1 + 2 * dy);
        let wall = self.map.is_solid((me.0 + dx, me.1 + dy));
        let room = self.can_stand(idx, to) && !self.occupied(to) && self.may_enter(idx, to);
        (wall && room && !self.gate_bars(me, to)).then_some(to)
    }

    fn step_through(&mut self, idx: usize, to: (i32, i32)) {
        let turns = self.turns_of(&self.actors[idx]);
        self.actors[idx].pos = to;
        self.actors[idx].rules.last_wall_step = Some(turns);
        let steps = if self.actors[idx].is_player() { "step" } else { "steps" };
        self.message(format!("{} {steps} through the wall.", self.subject(idx)));
        self.cue_at(idx, Sound::Alien(Strange::WallStep));
    }

    /// Why the player can't step through a wall now, whatever the direction.
    pub fn wall_step_refusal(&self) -> Option<String> {
        if let Some(why) = self.player_stuck_reason() {
            return Some(why);
        }
        if !self.player().rules.grab.held.is_empty() {
            return Some("You are held.".to_string());
        }
        match self.wall_step_wait(self.player()) {
            None => Some("You can't step through walls now.".to_string()),
            Some(0) => None,
            Some(n) => Some(format!("Ready in {}.", turns_text(n))),
        }
    }

    /// `Action::WallStep`.
    pub(super) fn player_wall_step(&mut self, dx: i32, dy: i32) -> Result<(), String> {
        if let Some(why) = self.wall_step_refusal() {
            return Err(why);
        }
        let to = self.behind_wall(0, (dx.signum(), dy.signum()));
        self.step_through(0, to.ok_or("There is no thin wall with room behind it that way.")?);
        self.gather_mulch();
        self.special_step();
        Ok(())
    }

    /// A creature on its way to `to` takes a wall step if that saves it a
    /// walk. True if it did.
    pub(super) fn enemy_wall_step(&mut self, idx: usize, to: (i32, i32)) -> bool {
        if self.wall_step_wait(&self.actors[idx]) != Some(0) {
            return false;
        }
        let ways = self.ways(idx);
        let walk = |from| match distance(from, to) {
            0 | 1 => Some(1),
            _ => self.path_by(ways, from, to).map(|p| p.len()),
        };
        let landings = DIRECTIONS.iter().filter_map(|d| self.behind_wall(idx, *d));
        let landings = landings.filter(|p| !self.shuns(idx, *p) && !self.cut_off_at(idx, *p));
        let best = landings.filter_map(|p| walk(p).map(|n| (n, p))).min();
        let Some((left, at)) = best else { return false };
        if walk(self.actors[idx].pos).is_some_and(|now| now < left + WORTH_STEPS) {
            return false;
        }
        self.step_through(idx, at);
        true
    }
}

/// For tests outside `game`.
#[cfg(test)]
impl Game {
    pub fn test_wall_step(&mut self, idx: usize, to: (i32, i32)) -> bool {
        self.enemy_wall_step(idx, to)
    }
}
