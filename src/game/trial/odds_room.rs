//! The Odds Room: what a room holds is set as the player comes in, by how
//! healthy they are: the healthier, the stronger (Chig's floor, Claude's
//! numbers). The odds are held between bounds, so that being hurt on purpose
//! costs more than it saves. Once the odds engine stops, nothing more is set
//! against the player. Numbers are GUESS.

use super::super::*;

/// What a group is worth, as a share of the floor's usual, for someone at
/// `HURT` or less of their health and for someone unhurt.
pub const ODDS: (f32, f32) = (0.7, 1.5);
const HURT: f32 = 0.3;
/// How far from the player the room's creatures appear at least.
const ODDS_FAR: i32 = 4;

/// The odds for someone with this share of their health left.
pub fn odds_at(health: f32) -> f32 {
    let along = ((health - HURT) / (1.0 - HURT)).clamp(0.0, 1.0);
    ODDS.0 + (ODDS.1 - ODDS.0) * along
}

impl Game {
    /// The player's share of health over their whole body.
    fn player_health(&self) -> f32 {
        let (hp, max) = self.actors[0].body.parts.iter().fold((0, 0), |(a, b), p| (a + p.hp.max(0), b + p.max_hp()));
        hp as f32 / max.max(1) as f32
    }

    /// The rooms that are settled from the start: the arrival's, and those of
    /// the machine, which has its guard.
    pub(super) fn open_book(&mut self, settled: &[usize]) {
        let arrival = self.arrival_room;
        self.rules.trial.floor.settled =
            (0..self.rooms.len()).filter(|r| settled.contains(r) || Some(*r) == arrival).collect();
    }

    pub(crate) fn odds_tick(&mut self) {
        let Some(room) = self.room_at(self.actors[0].pos) else { return };
        if !self.machine_runs() || self.rules.trial.floor.settled.contains(&room) {
            return;
        }
        self.rules.trial.floor.settled.push(room);
        let odds = odds_at(self.player_health());
        let me = self.actors[0].pos;
        let pool: Vec<Kind> =
            self.kinds.iter().filter(|k| matches!(k.role, Role::Low | Role::Medium)).cloned().collect();
        let i = self.rng.index(pool.len());
        let kind = &pool[i];
        let copies = floors::group_size(self.theme, self.group_budget() * odds, kind.points);
        let mut free: Vec<(i32, i32)> = self.floor_tiles(room).filter(|t| !self.occupied(*t)).collect();
        // The far end, if the room is too small to keep its distance.
        free.sort_by_key(|t| (std::cmp::Reverse(distance(*t, me)), *t));
        let far = free.iter().filter(|t| distance(**t, me) >= ODDS_FAR).count();
        free.truncate(far.max(copies));
        for at in self.shuffled(free).into_iter().take(copies) {
            let id = self.spawn_kind(kind, at, Some(room));
            if let Some(a) = self.actors.iter_mut().find(|a| a.id == id) {
                a.mind.fixed = Some(Temperament::Aggressive);
            }
        }
        self.message(format!("Counters spin on the wall and stop: {}%. The room fills.", (odds * 100.0).round()));
        self.cue_own(Sound::Place(Place::ChainWorked));
        self.update_fov();
    }
}
