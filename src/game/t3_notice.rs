//! Creature batch 4 (Chig): the first time in a run that a floor holds a
//! living creature with tier 3 intelligence, the player is told once, in
//! a highlighted log line. The line names nothing, so a disguised
//! rakshasa or pooka stays hidden.
//!
//! It only reads the floor: no roll, no change to any creature.

use super::*;

/// The one-off log line. `ui::world::log_color` shows it in the warning
/// colour.
pub const T3_NOTICE: &str =
    "You sense a cunning mind on this floor. Something here thinks, plans and picks its fights.";

impl Game {
    /// A living creature other than the player and its allies has tier 3
    /// intelligence on the current floor.
    pub fn floor_has_t3_mind(&self) -> bool {
        self.actors.iter().any(|a| {
            !a.is_player() && !a.allied() && !a.at_ease() && a.body.is_alive() && a.body.intelligence_tier() >= 3
        })
    }

    /// Tell the player about the first tier 3 mind of the run, once. Called
    /// after a floor is entered, after a creature joins the floor, and at
    /// the end of every player turn, for one that grew a cleverer head.
    pub(crate) fn check_t3_notice(&mut self) {
        if self.rules.t3_noticed || self.arena || self.state != RunState::Playing || !self.floor_has_t3_mind() {
            return;
        }
        self.rules.t3_noticed = true;
        let was = std::mem::replace(&mut self.mute, false);
        self.message(T3_NOTICE.to_string());
        self.cue_warning(cues::Warning::Mind);
        self.mute = was;
    }
}
