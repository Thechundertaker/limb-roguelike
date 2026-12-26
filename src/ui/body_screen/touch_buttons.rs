//! The body screen's buttons for fingers: the keys the controls line names,
//! and those of the loose thing that is shown.

use super::*;
use crate::touch::buttons::{self, Button};

/// What a key of the controls line is called on its button. The line itself
/// has the whole story, with the price.
fn button(key: &Key) -> Option<Button> {
    let (code, name) = match key.key.as_str() {
        "E" => (KeyCode::E, "use"),
        "H" => (KeyCode::H, "heal"),
        "P" => (KeyCode::P, "upgrade"),
        "N" if key.what.contains("part") => (KeyCode::N, "grow part"),
        "N" => (KeyCode::N, "new slot"),
        "U" => (KeyCode::U, "take off"),
        "D" => (KeyCode::D, "drop"),
        "T" => (KeyCode::T, "flip"),
        "Del" => (KeyCode::Delete, "cut off"),
        // A loose thing's letter has a button once it is shown, and gear is
        // chosen by its digit.
        _ => return None,
    };
    Some(Button::new(code, key.key.as_str(), name))
}

/// The buttons for the letter of the loose thing `shown`.
fn letter_buttons((index, thing): (usize, Loose)) -> Vec<Button> {
    let Some(letter) = index_to_letter(index) else { return Vec::new() };
    let key = LETTER_KEYS[letter as usize - 'a' as usize];
    let cap = letter.to_ascii_uppercase();
    match thing {
        Loose::Part { .. } => {
            vec![Button::new(key, cap, "graft"), Button::shifted(key, format!("Sh+{cap}"), "mulch")]
        }
        Loose::Gear { .. } => vec![Button::new(key, cap, "equip")],
        Loose::Consumable { .. } => Vec::new(),
    }
}

impl BodyScreen {
    pub fn touch_buttons(&self, game: &Game) -> Vec<Button> {
        if self.pending.is_some() {
            return vec![buttons::esc("cancel"), buttons::enter("swap")];
        }
        if self.confirm_cut.is_some() {
            return vec![Button::new(KeyCode::N, "N", "no"), Button::new(KeyCode::Y, "Y", "cut off")];
        }
        if self.slot_menu.is_some() || self.picking() {
            return buttons::chooser("cancel");
        }
        let mut out = vec![
            buttons::esc("close"),
            Button::shifted(KeyCode::Slash, "?", "keys"),
            Button::shifted(KeyCode::Tab, "Sh+Tab", "view"),
        ];
        out.push(if self.view == View::List {
            Button::new(KeyCode::Space, "Space", "fold")
        } else {
            Button::shifted(KeyCode::H, "Sh+H", "heal all")
        });
        out.extend(buttons::up_down());
        if self.view == View::List {
            out.push(Button::shifted(KeyCode::H, "Sh+H", "heal all"));
        } else {
            out.extend(buttons::left_right());
        }
        let loose = loose_things(game);
        if !loose.iter().all(Loose::carried) {
            out.push(Button::new(KeyCode::G, "G", "pick up"));
        }
        let focused = self.focus.find(&loose);
        out.extend(focused.into_iter().flat_map(letter_buttons));
        let tree = self.tree(game);
        if let Some(row) = tree.get(self.selected).map(|t| &t.row) {
            let id = row.part_id();
            let pick = id.map_or(0, |id| self.gear_pick(id));
            let keys = selection_keys(game, row, &loose, focused.map(|(_, l)| l), pick);
            out.extend(keys.iter().filter_map(button));
            let gear = id.map_or(0, |id| on_part(&game.player().body, id).len());
            if gear > 1 {
                out.extend(buttons::digits((1..=gear.min(9) as u8).map(|d| (d, "its gear".to_string()))));
            }
        }
        out
    }
}
