//! Keeping the run on disk while it is played, where the system may end the
//! game at any moment without asking: on a phone. Elsewhere a run is saved
//! at the stairs and on quitting.

use crate::game::Game;
use crate::save::Store;
use crate::touch;

/// GUESS: seconds without a turn before the run is saved, so that walking
/// isn't held up by it.
const PAUSE: f64 = 1.0;

#[derive(Default)]
pub struct Autosave {
    /// The turn that was saved last.
    saved: Option<u64>,
    /// The latest turn seen, and when it was first seen.
    latest: Option<(u64, f64)>,
}

impl Autosave {
    /// Whether to save now, on turn `turn`: once the player pauses, and at
    /// once when they leave (not `here`).
    fn due(&mut self, turn: u64, now: f64, here: bool) -> bool {
        let since = match self.latest {
            Some((latest, since)) if latest == turn => since,
            _ => now,
        };
        self.latest = Some((turn, since));
        let due = self.saved != Some(turn) && (!here || now - since >= PAUSE);
        if due {
            self.saved = Some(turn);
        }
        due
    }

    /// Save the run if it is time to. Call it every frame of a living run.
    pub fn keep(&mut self, store: &Store, game: &Game, now: f64, here: bool) {
        if touch::on() && self.due(game.player_turns, now, here) {
            // The stairs and quitting say so when saving fails; here it would
            // be said after every pause.
            let _ = store.save(game);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_turn_is_saved_once_the_player_pauses() {
        let mut a = Autosave::default();
        assert!(!a.due(5, 0.0, true));
        assert!(!a.due(6, 0.9, true), "another turn starts the wait again");
        assert!(!a.due(6, 1.5, true));
        assert!(a.due(6, 2.0, true));
        assert!(!a.due(6, 9.0, true), "once is enough");
    }

    #[test]
    fn leaving_saves_at_once() {
        let mut a = Autosave::default();
        assert!(a.due(5, 0.0, false), "a loaded run too: its file is gone");
        assert!(!a.due(5, 0.1, false));
    }
}
