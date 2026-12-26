//! The Hive's rules (subtype floors handoff): hurt one and the next rooms
//! come running (Chig), and its guardian is a queen or a king with a swarm.
//! What is decided is Chig's; numbers marked GUESS are not.

use super::ai_act::Plan;
use super::floors::{budgets, GuardianPlan};
use super::*;
use crate::mutate;
use crate::theme::HIVE_KIN;

/// Turns a called creature goes on looking for the player without seeing
/// them before it is its old self again. GUESS.
pub const ALARM_TURNS: u32 = 20;
/// A hive's groups are bought from this share of a room's usual budget,
/// because several rooms fight at once (Chig: they shrink if the floor
/// costs clearly more than others). GUESS, simmed
/// (docs/balance/themed-floors.md).
pub const HIVE_ROOM_SHARE: f32 = 0.5;
/// A guardian's workers are worth this share of the floor's low budget each, or
/// what the plainest is worth if that is more. GUESS.
pub const WORKER_SHARE: f32 = 0.5;

/// Who can rule a hive, and who then swarms round them.
const COURTS: [(Species, &[Species]); 3] = [
    (
        Species::GiantAntQueen,
        &[Species::GiantAnt, Species::GiantFireAnt, Species::GiantBulletAnt, Species::GiantArmyAnt],
    ),
    (Species::GiantBeeQueen, &[Species::GiantBee]),
    (Species::GiantTermiteKing, &[Species::GiantTermite]),
];

/// The guardian of a hive with these types: one queen or king, and workers of
/// her kind for the rest of the `swarm` budget (Chig). They keep off the
/// letters of the floor's other types if they can.
pub fn court(kinds: &[Kind], swarm: f32, depth: u32, rng: &mut Rng) -> GuardianPlan {
    let clash = |s: Species| {
        let letter = Kind::plain(s, Role::Guardian).letter();
        kinds.iter().any(|k| k.species != s && k.letter() == letter) as usize
    };
    let (low, _, loner) = budgets(depth);
    let budget = low * WORKER_SHARE;
    // Every pair of a ruler and workers their share buys, the first of each
    // list at any price.
    let pairs: Vec<(Species, Species)> = COURTS
        .iter()
        .flat_map(|(ruler, workers)| {
            let fits = |s: &&Species| **s == workers[0] || mutate::species_points(**s) <= budget;
            workers.iter().filter(fits).map(|w| (*ruler, *w))
        })
        .collect();
    let fewest = pairs.iter().map(|(r, w)| clash(*r) + clash(*w)).min().unwrap_or(0);
    // Evenly among rulers first: ants have more kinds of worker.
    let good: Vec<(Species, Species)> = pairs.into_iter().filter(|(r, w)| clash(*r) + clash(*w) == fewest).collect();
    let mut rulers: Vec<Species> = good.iter().map(|p| p.0).collect();
    rulers.dedup();
    let ruler = rulers[rng.index(rulers.len())];
    let workers: Vec<Species> = good.into_iter().filter(|p| p.0 == ruler).map(|p| p.1).collect();
    let worker = workers[rng.index(workers.len())];
    // Mutated, but never into another creature's body or a tier 3 mind.
    let mut grow = |s, budget| {
        let ok = |k: &Kind| k.history.donor.is_none() && !mutate::is_smart(k);
        let rolls = (0..mutate::REROLLS).map(|_| mutate::generate(s, Role::Guardian, budget, rng)).find(ok);
        rolls.unwrap_or_else(|| Kind::plain(s, Role::Guardian))
    };
    let ruler = grow(ruler, loner);
    let worker = grow(worker, budget);
    let copies = ((swarm - ruler.points) / worker.points.max(0.5)).floor().max(1.0) as usize;
    GuardianPlan::Court(ruler, worker, copies)
}

impl Game {
    /// A creature of the hive is about to be struck: the room it belongs to,
    /// for `hive_alarm`. None if hurting it calls nobody: it isn't in a
    /// hive, has no room, or is itself on its way after an alarm.
    pub(super) fn hive_home(&self, att: usize, def: usize) -> Option<usize> {
        let ours = |a: &Actor| a.is_player() || a.allied();
        let victim = &self.actors[def];
        let calls = self.theme == Theme::Hive && ours(&self.actors[att]) && !ours(victim) && victim.rules.alarmed == 0;
        calls.then_some(victim.mind.room).flatten()
    }

    /// One that belongs to `room` was hurt by the player's side: everyone
    /// who belongs there or in a room next door comes for the player. Not
    /// the guardian and her swarm, nor a refill creature, which never leave
    /// their rooms (GUESS). Whoever comes sets off no alarm of its own.
    pub(super) fn hive_alarm(&mut self, room: usize) {
        let near: Vec<usize> = self
            .rules
            .hive_doors
            .iter()
            .filter_map(|(a, b)| if *a == room { Some(*b) } else { (*b == room).then_some(*a) })
            .collect();
        let mut next_door = false;
        for a in self.actors.iter_mut().skip(1) {
            let Some(of) = a.mind.room.filter(|r| *r == room || near.contains(r)) else { continue };
            if a.allied() || a.mind.bound || a.role == Some(Role::Guardian) {
                continue;
            }
            // Its own room calls no less for having been called.
            next_door |= of != room && a.rules.alarmed == 0;
            a.rules.alarmed = ALARM_TURNS;
        }
        if next_door {
            let was = std::mem::replace(&mut self.mute, false);
            self.message("The hum rises: the next rooms come running!".to_string());
            self.cue_own(Sound::Place(Place::Alarm));
            self.mute = was;
        }
    }

    /// Hook in `plan`: a called creature goes for the player, and so does one
    /// whose room in Paradise has turned.
    pub(super) fn alarm_plan(&mut self, idx: usize) -> Option<Plan> {
        if self.actors[idx].rules.alarmed == 0 {
            return None;
        }
        let sees = self.sees(idx, self.actors[0].pos);
        let left = &mut self.actors[idx].rules.alarmed;
        *left = if sees { ALARM_TURNS } else { *left - 1 };
        let hidden = self.actors[0].swallowed() || (sees && self.overlooks(idx, 0));
        (!hidden).then_some(Plan::Fight(0))
    }

    /// Whether a creature lives in a hive, where hurting it calls others.
    pub fn hive_dweller(&self, a: &Actor) -> bool {
        self.theme == Theme::Hive
            && !a.is_player()
            && !a.allied()
            && a.mind.room.is_some()
            && a.species.is_some_and(|s| HIVE_KIN.contains(&s))
    }
}
