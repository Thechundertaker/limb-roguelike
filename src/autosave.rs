//! Keeping the run on disk while it is played, where the system may end the
//! game at any moment without asking: on a phone. Elsewhere a run is saved
//! at the stairs and on quitting.

use crate::game::Game;
use crate::save::Store;
use crate::touch;

/// GUESS: seconds without the player doing anything before the run is saved, so that walking
/// isn't held up by it.
const PAUSE: f64 = 1.0;

/// How far a run is: its turn, and what was done to it (`Game::changes`),
/// since moving a limb or picking a part of a boss takes no turn.
type Point = (u64, u64);

#[derive(Default)]
pub struct Autosave {
    /// Where the run was when it was saved last.
    saved: Option<Point>,
    /// The latest point seen, and when it was first seen.
    latest: Option<(Point, f64)>,
}

impl Autosave {
    /// Whether to save now, with the run at `at`: once the player pauses, and
    /// at once when they leave (not `here`).
    fn due(&mut self, at: Point, now: f64, here: bool) -> bool {
        let since = match self.latest {
            Some((latest, since)) if latest == at => since,
            _ => now,
        };
        self.latest = Some((at, since));
        let due = self.saved != Some(at) && (!here || now - since >= PAUSE);
        if due {
            self.saved = Some(at);
        }
        due
    }

    /// Save the run if it is time to. Call it every frame of a living run.
    pub fn keep(&mut self, store: &Store, game: &Game, now: f64, here: bool) {
        if touch::on() && self.due((game.player_turns, game.changes), now, here) {
            // The stairs and quitting say so when saving fails; here it would
            // be said after every pause.
            let _ = store.save(game);
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{Category, ExtraEffect};
    use crate::game::{AbilityKind, AbilityMode, Action};
    use crate::test_util::{extra_with, human_game, with_part};

    fn at(game: &Game) -> Point {
        (game.player_turns, game.changes)
    }

    #[test]
    fn a_turn_is_saved_once_the_player_pauses() {
        let mut a = Autosave::default();
        assert!(!a.due((5, 0), 0.0, true));
        assert!(!a.due((6, 0), 0.9, true), "another turn starts the wait again");
        assert!(!a.due((6, 0), 1.5, true));
        assert!(a.due((6, 0), 2.0, true));
        assert!(!a.due((6, 0), 9.0, true), "once is enough");
    }

    #[test]
    fn leaving_saves_at_once() {
        let mut a = Autosave::default();
        assert!(a.due((5, 0), 0.0, false), "a loaded run too: its file is gone");
        assert!(!a.due((5, 0), 0.1, false));
    }

    #[test]
    fn a_limb_moved_for_free_is_saved_too() {
        let mut g = human_game(1);
        let mut a = Autosave::default();
        assert!(a.due(at(&g), 0.0, false));
        let limb = g.player().body.parts.iter().find(|p| p.category() == Category::Limb).unwrap();
        let (part, pos) = (limb.id, limb.pos.flipped());
        let turn = g.player_turns;
        assert!(g.player_act(Action::SetLimbPos { part, pos }));
        assert_eq!(g.player_turns, turn, "it is free");
        assert!(a.due(at(&g), 0.1, false));
        // Nothing done, nothing to save.
        assert!(!g.player_act(Action::SetLimbPos { part: 9999, pos }));
        assert!(!a.due(at(&g), 0.2, false));
    }

    #[test]
    fn an_ability_put_on_another_key_is_saved_too() {
        let leap = extra_with(ExtraEffect::Leap(3, 8));
        let mut g = with_part(1, (3, 4), leap, AbilityKind::Leap, AbilityMode::Key(1));
        let mut a = Autosave::default();
        assert!(a.due(at(&g), 0.0, false));
        assert!(g.set_ability_mode(leap.name, AbilityKind::Leap, AbilityMode::Key(2)));
        assert!(a.due(at(&g), 0.1, false));
    }
}
