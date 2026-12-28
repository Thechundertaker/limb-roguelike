//! Guardian Works, the boss of the way through: a guardian that isn't finished
//! yet. From the moment the player first sees it the seal press fixes another
//! part to it every few turns, until the press is stopped. The stairs open
//! once the press stands still and the guardian is dead (Chig's floor,
//! Claude's numbers). Numbers are GUESS.

use super::super::floors::guardian_budgets;
use super::super::*;
use crate::mutate;

/// Turns from one part to the next, and the most it gains.
pub const PART_EVERY: u32 = 5;
pub const PARTS_MOST: u32 = 10;
/// What it starts at, as a share of what the floor's guardian would be worth.
const UNFINISHED: f32 = 1.0;
/// What the press has in store.
const PRESSED: [Category; 3] = [Category::Limb, Category::Limb, Category::Head];

/// The guardian on the line.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct Unfinished {
    pub id: u32,
    /// Turns since the player first saw it.
    pub turns: u32,
    pub parts: u32,
    seen: bool,
}

impl Game {
    /// Put the guardian on the line, in the room of the seal press.
    pub(super) fn start_guardian(&mut self, room: usize) {
        let main: Vec<Kind> = self.kinds.iter().filter(|k| k.role.is_main()).cloned().collect();
        let from = self.pick(&(0..main.len()).collect::<Vec<_>>());
        let budget = guardian_budgets(self.depth).0 * UNFINISHED;
        let kind = Kind { role: Role::Guard, ..mutate::mutate_further(&main[from], budget, &mut self.rng) };
        for id in self.spawn_group(&kind, room, 1) {
            self.give_name(id, 1);
            self.rules.trial.floor.unfinished = Some(Unfinished { id, turns: 0, parts: 0, seen: false });
        }
    }

    /// Whether this is the guardian on the line (for the bots).
    #[cfg(test)]
    pub fn is_unfinished_guardian(&self, id: u32) -> bool {
        self.rules.trial.floor.unfinished.is_some_and(|u| u.id == id)
    }

    /// Whether the guardian lives, or lies dead only for now.
    pub fn unfinished_guardian_lives(&self) -> bool {
        self.rules
            .trial
            .floor
            .unfinished
            .is_some_and(|u| self.index_of(u.id).is_some() || self.rules.rl3.risers.iter().any(|r| r.actor.id == u.id))
    }

    pub(crate) fn press_tick(&mut self) {
        let Some(u) = self.rules.trial.floor.unfinished else { return };
        if !self.unfinished_guardian_lives() {
            self.rules.trial.floor.unfinished = None;
            let more = if self.machine_runs() { "" } else { " The stairs are open." };
            self.message(format!("The unfinished guardian is dead.{more}"));
            return;
        }
        let Some(idx) = self.index_of(u.id).filter(|_| self.machine_runs()) else { return };
        let seen = u.seen || self.sees(0, self.actors[idx].pos);
        if !seen {
            return;
        }
        if !u.seen {
            let name = self.actors[idx].name();
            self.message(format!("The {name} stands on the line, not finished yet. The seal press swings toward it."));
        }
        let turns = u.turns + 1;
        let due = turns.is_multiple_of(PART_EVERY) && u.parts < PARTS_MOST;
        self.rules.trial.floor.unfinished = Some(Unfinished { turns, seen, parts: u.parts + u32::from(due), ..u });
        if due {
            self.press_part_on(idx);
        }
    }

    /// The press fixes one more part to the creature at `idx`.
    fn press_part_on(&mut self, idx: usize) {
        let kind = self.pick(&PRESSED);
        let Some(def) = self.pressed_part(kind) else { return };
        let mut part = Part::new(self.ids.next(), def, def.natural);
        part.acceptance = 1.0;
        part.hp = part.max_hp();
        let body = &self.actors[idx].body;
        let free = body.parts.iter().find(|p| p.free_slot(kind).is_some());
        let trunk = || body.parts.iter().find(|p| p.category() == Category::Structural).or(body.parts.first());
        let Some(holder) = free.or_else(trunk).map(|p| p.id) else { return };
        self.actors[idx].body.add(part, Some(holder));
        if !self.unseen(idx) {
            let name = self.actors[idx].name();
            self.message(format!("The seal press comes down: the {name} has {} now.", floors::with_article(def.name)));
        }
        self.cue_at(idx, Sound::Place(Place::Stitch));
    }

    /// The best part of this kind that a strong creature has.
    fn pressed_part(&mut self, kind: Category) -> Option<&'static body::PartDef> {
        (0..mutate::REROLLS).find_map(|_| {
            let from = self.strong_species().body(&mut IdGen::default());
            let fits = from.parts.iter().map(|p| p.def).filter(|d| d.category == kind);
            fits.max_by(|a, b| a.point_value().total_cmp(&b.point_value()))
        })
    }
}
