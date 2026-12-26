//! The picks from a fed boss's body (`game::boss_picks`): the boss as it was
//! at its best, on the enemy close-up's screen. Enter takes the selected part.
//! It opens by itself when the boss dies, and with Enter on the map while
//! picks are left. The stairs open it too, since what isn't picked stays
//! behind: from there Esc goes on down.

use macroquad::prelude::*;

use super::inspect::{Fact, InspectScreen};
use super::*;
use crate::game::boss_picks::Picks;
use crate::game::{Action, Game};
use crate::input::is_key_pressed;

pub struct PicksScreen {
    screen: InspectScreen,
    /// The player was on the way down the stairs.
    pub leaving: bool,
}

impl PicksScreen {
    /// The screen, while the player has picks to make.
    pub fn open(game: &Game, leaving: bool) -> Option<PicksScreen> {
        let picks = game.picks()?;
        Some(PicksScreen { screen: InspectScreen::new(picks.best.id), leaving })
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        self.screen.spot()
    }

    pub fn update(&mut self, game: &Game) -> ScreenResult {
        let Some(picks) = game.picks() else { return ScreenResult::Close };
        if is_key_pressed(KeyCode::Escape) {
            return ScreenResult::Close;
        }
        if any_pressed(&[KeyCode::Enter, KeyCode::KpEnter]) {
            return self.choose(picks);
        }
        self.screen.update_tree(&picks.best.body);
        ScreenResult::Stay
    }

    /// Take the selected part, unless it is an empty slot or gone.
    fn choose(&self, picks: &Picks) -> ScreenResult {
        match self.screen.selected_part(&picks.best.body).filter(|part| !picks.taken.contains(part)) {
            Some(part) => ScreenResult::Act(Action::TakePick { part }),
            None => ScreenResult::Stay,
        }
    }

    /// What the heading says.
    fn facts(&self, game: &Game, picks: &Picks) -> Vec<Fact> {
        let body = &picks.best.body;
        let s = if picks.left == 1 { "" } else { "s" };
        let mut out: Vec<Fact> = vec![
            ("", format!("Take {} more part{s}, as good as new.", picks.left), GOOD_COLOR),
            ("", "What you leave rots or drops as from any creature, once you are done.".to_string(), DIM_TEXT),
        ];
        if self.leaving {
            out.push(("", format!("You are leaving {} pick{s} behind.", picks.left), ENEMY_COLOR));
        }
        let taken: Vec<&str> = picks.taken.iter().filter_map(|id| body.part(*id)).map(|p| p.name()).collect();
        if !taken.is_empty() {
            out.push(("Taken ", taken.join(", "), TEXT_COLOR));
        }
        if self.screen.selected_part(body).is_some_and(|part| picks.taken.contains(&part)) {
            out.push(("", "You have taken this one.".to_string(), HIGHLIGHT));
        }
        out.push(("Carried ", format!("{}/{}", game.carried(), game.capacity()), TEXT_COLOR));
        out
    }

    pub fn draw(&self, game: &Game) {
        let Some(picks) = game.picks() else { return };
        let esc = if self.leaving { "Esc: go down without them" } else { "Esc: later (Enter on the map opens this)" };
        let help = format!("Up/Down W/X: select  Space Left/Right: fold  Enter: take the part  {esc}");
        self.screen.draw_actor(game, &picks.best, self.facts(game, picks), &help);
    }
}
