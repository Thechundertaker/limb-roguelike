//! The list of keys (`?` on the map or the body screen). `CONTROLS.md`
//! tells the whole story; this is the short form.

use macroquad::prelude::*;

use super::scale::{measure_text, screen_height, screen_width};

use super::body_screen::{draw_help, text_at, wrap_help, MARGIN, TEXT_SIZE};
use super::encyclopedia::TITLE_Y;
use super::*;
use crate::input::is_key_pressed;

const LINE_H: f32 = 21.0;
/// Space between the columns.
const GAP: f32 = 24.0;
const HELP: &str = "Esc or ?: close";

/// A heading, then its keys and what they do.
type Group = (&'static str, &'static [(&'static str, &'static str)]);

const MAP: &[Group] = &[
    (
        "Moving",
        &[
            ("arrows, numpad, QWE AD ZXC", "move, or attack"),
            ("S . numpad 5", "wait a turn"),
            ("> or Enter", "take the stairs"),
            ("J", "leap"),
            ("Click", "walk there, or attack"),
        ],
    ),
    (
        "Fighting",
        &[
            ("F, right-click", "choose the attack and aim"),
            ("T", "throw or fire"),
            ("1-9", "use an ability"),
            ("B", "set up abilities"),
            ("R", "reload a crossbow"),
            ("M", "make ammo from mulch"),
        ],
    ),
    (
        "Things",
        &[
            ("G", "pick up"),
            ("Shift+E", "use a potion or organ"),
            ("Tab", "your body: graft, heal, equip"),
            ("Enter", "use an altar or operating table"),
            ("Enter, boss dead", "take picks from a fed boss"),
        ],
    ),
    (
        "Looking",
        &[
            ("Mouse over a tile", "what is there"),
            ("V, middle-click", "look at a creature or prize"),
            ("I", "this run so far"),
            ("L", "older messages"),
        ],
    ),
    (
        "Game",
        &[
            ("Wheel, + -", "zoom the map"),
            ("Drag a panel's edge", "resize it"),
            ("Esc", "menu: save, sound, the UI"),
            ("Shift+R", "new run"),
        ],
    ),
];

const BODY: &[Group] = &[
    (
        "Selecting",
        &[
            ("Up/Down, click", "select a part or slot"),
            ("Left/Right, Space", "fold or unfold a part"),
            ("Wheel", "scroll the loose things"),
            ("Shift+Tab", "list, limb slots, gear slots"),
        ],
    ),
    (
        "Loose things",
        &[
            ("its letter, click twice", "graft, swap or equip it"),
            ("Shift+letter, right-click", "mulch a spare part"),
            ("G", "pick up"),
            ("D", "drop"),
            ("E", "use a potion or organ"),
        ],
    ),
    (
        "The selected part (1 turn each, detaching 5, T free)",
        &[
            ("H, Shift+H", "heal it, heal everything"),
            ("N", "grow a slot, or a part in one"),
            ("P", "upgrade it"),
            ("T", "flip a limb upper or lower"),
            ("U", "take off its gear"),
            ("1-9", "choose among its gear"),
            ("Shift+U", "detach it whole and keep it"),
            ("Del", "cut it off, which destroys it"),
        ],
    ),
    ("Leaving", &[("Tab, Esc", "back to the map")]),
];

/// Every key listed, with what it does.
#[cfg(test)]
pub fn all_keys() -> impl Iterator<Item = &'static (&'static str, &'static str)> {
    MAP.iter().chain(BODY).flat_map(|(_, keys)| *keys)
}

/// Which screen's keys.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum KeysFor {
    Map,
    Body,
}

pub struct KeysScreen {
    keys: KeysFor,
}

/// The groups split over columns of at most `rows` lines, in order; a
/// group is never split. A gap line follows each group.
fn columns(groups: &'static [Group], rows: usize) -> Vec<Vec<Group>> {
    let mut out: Vec<Vec<Group>> = vec![Vec::new()];
    let mut used = 0;
    for group in groups {
        let lines = group.1.len() + 1;
        if used > 0 && used + lines > rows {
            out.push(Vec::new());
            used = 0;
        }
        used += lines + 1;
        if let Some(column) = out.last_mut() {
            column.push(*group);
        }
    }
    out
}

impl KeysScreen {
    pub fn new(keys: KeysFor) -> KeysScreen {
        KeysScreen { keys }
    }

    /// Returns false when the screen should close. `help_key`: `?` was
    /// typed this frame.
    pub fn update(&mut self, help_key: bool) -> bool {
        !(help_key || is_key_pressed(KeyCode::Escape))
    }

    pub fn draw(&self) {
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, BLACK);
        panel(0.0, 0.0, w, h);
        let (title, groups) = match self.keys {
            KeysFor::Map => ("Keys on the map", MAP),
            KeysFor::Body => ("Keys on the body screen", BODY),
        };
        text_at(title, MARGIN, TITLE_Y, HIGHLIGHT);
        let top = TITLE_Y + 34.0;
        let rows = ((h - top - wrap_help(HELP).len() as f32 * 24.0 - 10.0) / LINE_H).floor().max(4.0) as usize;
        // The shortest two columns that hold it all.
        let columns =
            (4..rows).map(|r| columns(groups, r)).find(|c| c.len() <= 2).unwrap_or_else(|| columns(groups, rows));
        let n = columns.len().max(2) as f32;
        let col_w = ((w - 2.0 * MARGIN - GAP * (n - 1.0)) / n).min(560.0);
        let width = |s: &str| measure_text(s, None, TEXT_SIZE as u16, 1.0).width;
        let widest = groups.iter().flat_map(|g| g.1).map(|(k, _)| width(k)).fold(0.0, f32::max);
        let key_w = (widest + 16.0).min(col_w * 0.55);
        for (i, column) in columns.iter().enumerate() {
            let x = MARGIN + i as f32 * (col_w + GAP);
            let mut y = top;
            for (heading, keys) in column {
                text_at(heading, x, y, ITEM_COLOR);
                y += LINE_H;
                for (key, what) in *keys {
                    text_at(&clip_text(key, key_w - 8.0, TEXT_SIZE), x, y, HIGHLIGHT);
                    text_at(&clip_text(what, col_w - key_w, TEXT_SIZE), x + key_w, y, TEXT_COLOR);
                    y += LINE_H;
                }
                y += LINE_H;
            }
        }
        draw_help(HELP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn columns_keep_groups_whole_and_in_order() {
        for groups in [MAP, BODY] {
            for rows in [12, 16, 22, 60] {
                let cols = columns(groups, rows);
                let names: Vec<&str> = cols.iter().flatten().map(|g| g.0).collect();
                assert_eq!(names, groups.iter().map(|g| g.0).collect::<Vec<_>>());
                for c in &cols {
                    let lines: usize = c.iter().map(|g| g.1.len() + 2).sum::<usize>() - 1;
                    assert!(lines <= rows, "{lines} lines in {rows}");
                }
            }
            assert_eq!(columns(groups, 60).len(), 1);
            // The smallest window: 640x480.
            assert!(columns(groups, 18).len() <= 2);
        }
    }
}
