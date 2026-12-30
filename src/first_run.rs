//! A player's first run (Chig, 2026-12-30): it starts in the tutorial, and
//! the character they play there goes on to floor 1. `Settings::tutorial_offered`
//! remembers that it was played or skipped, so later runs start on floor 1.
//! Only the first finished tutorial leads on (`Settings::tutorial_completed`).

use crate::game::Game;
use crate::save::Store;
use crate::settings::Settings;
use crate::subject_code;

/// Flags for trying something out: they ask for a run of their own.
const TRIAL_FLAGS: [&str; 4] = ["--arena=", "--theme=", "--seed=", "--gear"];

/// Whether the next run is the player's first and starts in the tutorial.
/// `args` are the command line's.
pub fn is_due(settings: &Settings, mut args: impl Iterator<Item = String>) -> bool {
    !settings.tutorial_offered && !args.any(|a| TRIAL_FLAGS.iter().any(|flag| a.starts_with(flag)))
}

/// The tutorial from its button in the menu. It leads on to a run too if it
/// was never finished before, unless a saved run would be lost to that one.
pub fn tutorial(settings: &Settings, store: &Store) -> Game {
    if settings.tutorial_completed || store.saved().is_some() {
        Game::new_tutorial()
    } else {
        Game::new_tutorial_run()
    }
}

/// The player left the tutorial early: the next run starts on floor 1.
pub fn skipped(settings: &mut Settings) {
    settings.tutorial_offered = true;
    keep(settings);
}

/// The player went down the tutorial's stairs.
pub fn completed(settings: &mut Settings) {
    settings.tutorial_offered = true;
    settings.tutorial_completed = true;
    keep(settings);
}

fn keep(_settings: &Settings) {
    #[cfg(not(test))]
    _settings.save();
}

/// Whether `game` is a finished tutorial that a run goes on from.
pub fn leads_on(game: &Game) -> bool {
    game.tutorial.as_ref().is_some_and(|t| t.complete && t.leads_on)
}

/// The run that goes on from a finished tutorial, on floor 1.
pub fn go_on(tutorial: Game, settings: &mut Settings) -> Game {
    completed(settings);
    let now = (macroquad::miniquad::date::now() * 1000.0) as u64;
    tutorial.into_run(subject_code::scrambled(now))
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::temp_store;

    fn args(list: &[&str]) -> impl Iterator<Item = String> {
        list.iter().map(|a| a.to_string()).collect::<Vec<_>>().into_iter()
    }

    #[test]
    fn only_the_first_run_starts_in_the_tutorial() {
        let mut settings = Settings::default();
        assert!(is_due(&settings, args(&["game"])));
        assert!(is_due(&settings, args(&["game", "--touch"])));
        for flag in ["--arena=rat", "--theme=caves", "--seed=7", "--gear"] {
            assert!(!is_due(&settings, args(&["game", flag])), "{flag}");
        }
        skipped(&mut settings);
        let settings = Settings::parse(&settings.serialize());
        assert!(!is_due(&settings, args(&["game"])));
    }

    #[test]
    fn only_the_first_finished_tutorial_leads_on() {
        let (store, _dir) = temp_store("tutorial-leads-on");
        let mut settings = Settings::default();
        let on = |settings: &Settings| {
            let mut game = tutorial(settings, &store);
            assert!(!leads_on(&game), "it isn't finished");
            game.tutorial.as_mut().expect("the tutorial").complete = true;
            leads_on(&game)
        };
        assert!(on(&settings));
        skipped(&mut settings);
        assert!(on(&settings), "skipped is not finished");
        store.save(&Game::new(5)).expect("a folder to save in");
        assert!(!on(&settings), "the saved run stays");
        store.delete();
        completed(&mut settings);
        let settings = Settings::parse(&settings.serialize());
        assert!(!on(&settings));
    }
}
