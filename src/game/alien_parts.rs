//! What happens to alien parts in play. How one works on a body is
//! `body::alien`, how it reads `alien_language`.
//!
//! No hit severs or destroys one. It comes off with the ordinary part it
//! hangs from, or on a graft room's table: the player's stays whole, a
//! creature's dissolves (Chig: only fed bosses give any, as a pick).

use super::*;

/// Chance in percent that a sharp hit severs this part of a body
/// (`sever_chance`).
pub fn sever_chance_on(body: &Body, part: &Part) -> f32 {
    let held = body.parent(part.id).is_some_and(|h| h.working_effects().any(|e| e == ExtraEffect::HoldsFast));
    if part.is_alien() || held {
        0.0
    } else {
        sever_chance(part.hp, part.max_hp())
    }
}

impl Game {
    /// Chance in percent that the sharp attack `atk` of the actor at `att`
    /// severs the part `target` of a body.
    pub fn sever_chance(&self, att: usize, atk: &Attack, body: &Body, target: PartId) -> f32 {
        let chance = body.part(target).map_or(0.0, |p| sever_chance_on(body, p));
        (chance * strange_strikes::sever_multiplier(&self.actors[att].body, atk.source)).min(100.0)
    }

    /// Hook in `cut_inner`: the alien parts among what fell off a creature
    /// dissolve, and what they wore drops. The player's stay.
    pub(super) fn dissolve_alien_parts(&mut self, idx: usize, loose: Vec<Part>) -> Vec<Part> {
        if self.actors[idx].is_player() {
            return loose;
        }
        let pos = self.actors[idx].pos;
        let (alien, loose): (Vec<Part>, Vec<Part>) = loose.into_iter().partition(Part::is_alien);
        // An alien leaves nothing but its gear (Chig): one line for the lot.
        let whole = self.actors[idx].rules.alien.is_alien();
        if whole {
            self.message(format!("What is left of {} dissolves.", self.object(idx)));
        }
        for mut p in alien {
            if !whole {
                self.message(format!("The {} dissolves.", p.name()));
            }
            self.floor_gear.extend(p.take_worn().into_iter().map(|g| (pos, g)));
        }
        loose
    }

    /// A graft room's table takes an alien part off the player; its slot
    /// stays, and whatever hung from it comes loose too.
    pub(super) fn take_off_alien(&mut self, part: PartId) -> Result<(), String> {
        let name = self.player().body.part(part).ok_or("That part is gone.")?.name();
        let loose = self.actors[0].body.take_off_alien(part).map_err(|why| format!("You can't: {why}."))?;
        self.message(format!("The table cuts the {name} out of you, whole. (5 turns)"));
        self.cue_own(Sound::Change(Change::Swap));
        for p in loose {
            self.stash(p);
        }
        Ok(())
    }

    /// Why the table can't take this part off the player, if so.
    pub fn take_off_refusal(&self, part: PartId) -> Option<String> {
        let curse = || self.curse_refusal(&Action::Operate(Operation::TakeOff { part }));
        self.player().body.take_off_refusal(part).map(str::to_string).or_else(curse)
    }
}
