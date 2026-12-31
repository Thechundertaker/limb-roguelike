//! The body screen's buttons for fingers: the keys the controls line names,
//! and those of the loose thing that is shown.

use super::*;
use crate::touch::buttons::{self, Button};

/// What a key of the controls line is called on its button, and the button's
/// place among those of the selected part (`PLACES`). The line itself has the
/// whole story, with the price.
fn button(key: &Key) -> Option<(usize, Button)> {
    let (place, code, name) = match key.key.as_str() {
        "Shift+U" => return Some((DETACH, Button::shifted(KeyCode::U, "Sh+U", Removal::Detach.name()))),
        "H" => (1, KeyCode::H, "heal"),
        "D" => (4, KeyCode::D, "drop"),
        "U" => (6, KeyCode::U, "take off"),
        "Del" => (7, KeyCode::Delete, Removal::CutOff.name()),
        "N" if key.what.contains("part") => (8, KeyCode::N, "grow part"),
        "N" => (8, KeyCode::N, "new slot"),
        "P" => (9, KeyCode::P, "upgrade"),
        "T" => (10, KeyCode::T, "flip"),
        "E" => (11, KeyCode::E, "use"),
        // A loose thing's letter has a button once it is shown, and gear is
        // chosen by its digit.
        _ => return None,
    };
    Some((place, Button::new(code, key.key.as_str(), name)))
}

/// How many places the buttons have that come and go with what is selected.
/// Each keeps its own: two taps in a row must never press two different ones.
const PLACES: usize = 13;
const HEAL_ALL: usize = 0;
const LETTER: usize = 2;
const LETTER_SHIFTED: usize = 3;
const PICK_UP: usize = 5;
const DETACH: usize = 12;

/// The buttons for the letter of the loose thing `shown`.
fn letter_buttons((index, thing): (usize, Loose)) -> Vec<(usize, Button)> {
    let Some(letter) = index_to_letter(index) else { return Vec::new() };
    let key = LETTER_KEYS[letter as usize - 'a' as usize];
    let cap = letter.to_ascii_uppercase();
    match thing {
        Loose::Part { .. } => vec![
            (LETTER, Button::new(key, cap, "graft")),
            (LETTER_SHIFTED, Button::shifted(key, format!("Sh+{cap}"), "mulch")),
        ],
        Loose::Gear { .. } => vec![(LETTER, Button::new(key, cap, "equip"))],
        Loose::Consumable { .. } | Loose::Keepsake(_) => Vec::new(),
    }
}

impl BodyScreen {
    pub fn touch_buttons(&self, game: &Game) -> Vec<Button> {
        if self.pending.is_some() {
            return vec![buttons::esc("cancel"), buttons::enter("swap")];
        }
        if let Some((removal, _)) = self.confirm_removal {
            return vec![Button::new(KeyCode::N, "N", "no"), Button::new(KeyCode::Y, "Y", removal.name())];
        }
        if self.slot_menu.is_some() || self.picking() {
            return buttons::chooser("cancel");
        }
        let mut out = vec![
            buttons::esc("close"),
            Button::shifted(KeyCode::Slash, "?", "keys"),
            Button::shifted(KeyCode::Tab, "Sh+Tab", "view"),
        ];
        let list = self.view == View::List;
        out.push(if list { Button::new(KeyCode::Space, "Space", "fold") } else { Button::blank() });
        out.extend(buttons::up_down());
        if !list {
            out.extend(buttons::left_right());
        }
        let (places, gear) = self.selection_buttons(game);
        out.extend(places);
        out.extend(buttons::digits((1..=gear.min(9) as u8).map(|d| (d, "its gear".to_string()))));
        out
    }

    /// The buttons for what is selected, each in its place, and how many
    /// pieces of gear there are to choose from.
    fn selection_buttons(&self, game: &Game) -> (Vec<Button>, usize) {
        let mut places = vec![Button::blank(); PLACES];
        places[HEAL_ALL] = Button::shifted(KeyCode::H, "Sh+H", "heal all");
        let loose = loose_things(game);
        if !loose.iter().all(Loose::carried) {
            places[PICK_UP] = Button::new(KeyCode::G, "G", "pick up");
        }
        let focused = self.focus.find(&loose);
        let mut shown: Vec<(usize, Button)> = focused.into_iter().flat_map(letter_buttons).collect();
        let mut gear = 0;
        let tree = self.tree(game);
        if let Some(row) = tree.get(self.selected).map(|t| &t.row) {
            let id = row.part_id();
            let pick = id.map_or(0, |id| self.gear_pick(id));
            let keys = selection_keys(game, row, &loose, focused.map(|(_, l)| l), pick);
            shown.extend(keys.iter().filter_map(button));
            gear = id.map_or(0, |id| on_part(&game.player().body, id).len());
        }
        for (place, button) in shown {
            places[place] = button;
        }
        (places, if gear > 1 { gear } else { 0 })
    }
}

#[cfg(test)]
mod tests {
    use std::collections::HashMap;

    use super::*;
    use crate::test_util::human_game;

    #[test]
    fn a_button_keeps_its_place_whatever_is_selected() {
        let game = human_game(3);
        let mut screen = BodyScreen::default();
        let mut seen: HashMap<String, usize> = HashMap::new();
        for selected in 0..screen.tree(&game).len() {
            screen.selected = selected;
            for (i, button) in screen.touch_buttons(&game).iter().enumerate() {
                if button.press != buttons::Press::Nothing && !button.cap.is_empty() {
                    assert_eq!(*seen.entry(button.cap.clone()).or_insert(i), i, "{}", button.cap);
                }
            }
        }
        assert!(["N", "Del", "Sh+H", "Sh+U"].iter().all(|cap| seen.contains_key(*cap)), "{seen:?}");
    }
}
