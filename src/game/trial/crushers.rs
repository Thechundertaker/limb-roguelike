//! Mulch Works: strips of floor that something heavy comes down on, all on one
//! beat, while the main grinder runs. The tiles light up a turn ahead
//! (`trial_marks`). Creatures don't look out for them, and what dies there
//! gives double mulch. Numbers are GUESS.

use super::super::boss_gimmicks::marks::Blow;
use super::super::*;

/// Turns from one crush to the next.
pub const CRUSH_EVERY: u64 = 6;
/// Parts of a body one crush hits, each as hard as a boss's charge.
const PARTS_HIT: usize = 4;
/// What is crushed gives this many times its mulch.
const MULCH_MULT: u32 = 2;
/// Who gets the blame.
pub(in crate::game) const CRUSHER: &str = "crusher";

impl Game {
    /// Turns until the crushers come down.
    pub(super) fn crushers_wait(&self) -> u64 {
        CRUSH_EVERY - self.floor_turns % CRUSH_EVERY
    }

    /// Whether they come down at the end of the turn under way.
    pub(super) fn crushers_fall_next(&self) -> bool {
        self.machine_runs() && self.crushers_wait() == 1
    }

    pub(super) fn crushers_tick(&mut self) {
        if !self.machine_runs() || !self.floor_turns.is_multiple_of(CRUSH_EVERY) {
            return;
        }
        let strips = self.map.tiles_of(Tile::Crusher);
        if strips.iter().any(|t| self.in_view(*t)) {
            self.cue_own(Sound::Place(Place::GateShuts));
        }
        let under = |a: &&Actor| !a.swallowed() && strips.contains(&a.pos);
        let hit: Vec<u32> = self.actors.iter().filter(under).map(|a| a.id).collect();
        self.crush_loose_parts(&strips);
        for id in hit {
            self.crush(id);
        }
    }

    fn crush_loose_parts(&mut self, strips: &[(i32, i32)]) {
        let all = std::mem::take(&mut self.floor);
        let (flat, rest): (Vec<_>, Vec<_>) =
            all.into_iter().partition(|(at, p)| strips.contains(at) && !p.left_alone());
        self.floor = rest;
        for (at, mut p) in flat {
            self.floor_gear.extend(p.take_worn().into_iter().map(|g| (at, g)));
            self.add_mulch(at, p.mulch_value() * MULCH_MULT);
        }
    }

    fn crush(&mut self, id: u32) {
        let Some(at) = self.index_of(id).map(|i| self.actors[i].pos) else { return };
        let before = self.mulch_at(at);
        // Nothing drops whole from under one.
        let chance = std::mem::replace(&mut self.mulch_chance, 100);
        for _ in 0..PARTS_HIT {
            let Some(v) = self.index_of(id).filter(|_| self.state == RunState::Playing) else { break };
            let Some(target) = self.random_part_by_size(v) else { break };
            let ((low, high), _) = Blow::Charge.damage(self.depth);
            let roll = self.rng.range(low, high);
            // Nobody else's doing, so nobody else is blamed.
            self.hit_from_outside(v, target, roll, None, (id, CRUSHER), "The crusher hits");
        }
        self.mulch_chance = chance;
        let rises = self.rules.rl3.risers.iter().any(|r| r.actor.id == id);
        if id != PLAYER_ID && !rises && self.index_of(id).is_none() {
            let gained = self.mulch_at(at).saturating_sub(before);
            self.add_mulch(at, gained * (MULCH_MULT - 1));
        }
    }
}
