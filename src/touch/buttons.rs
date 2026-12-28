//! Which buttons each screen has. A button plays a key, and shows that key
//! too, so everything the game says about keys ("press H") is still true.

use macroquad::prelude::KeyCode;

use super::gestures::Style;
use crate::game::{AbilityMode, Game, RunState};
use crate::Mode;

/// What a button does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Press {
    /// A key, with Shift or not.
    Key(KeyCode, bool),
    Char(char),
    /// Show or hide the letters.
    Letters,
    /// No button, only its place: the others then stay where the thumb knows
    /// them.
    Nothing,
}

#[derive(Clone, Debug, PartialEq, Eq)]
pub struct Button {
    pub press: Press,
    /// The key, as the game's texts name it.
    pub cap: String,
    /// What it does here, in a word or two.
    pub name: String,
}

impl Button {
    pub fn new(key: KeyCode, cap: impl Into<String>, name: impl Into<String>) -> Button {
        Button { press: Press::Key(key, false), cap: cap.into(), name: name.into() }
    }

    pub fn shifted(key: KeyCode, cap: impl Into<String>, name: impl Into<String>) -> Button {
        Button { press: Press::Key(key, true), cap: cap.into(), name: name.into() }
    }

    /// The place of a button that does nothing now.
    pub fn blank() -> Button {
        Button { press: Press::Nothing, cap: String::new(), name: String::new() }
    }

    /// The way a direction button points.
    pub fn arrow(&self) -> Option<(i32, i32)> {
        let Press::Key(key, _) = self.press else { return None };
        if !self.cap.is_empty() {
            return None;
        }
        crate::ui::DIRECTION_KEYS.iter().find(|(k, _)| *k == key).map(|(_, d)| *d)
    }
}

/// The buttons of a screen, and what fingers beside them do.
#[derive(Clone, Debug, Default)]
pub struct Sheet {
    /// On the right, two in a row from the top.
    pub right: Vec<Button>,
    /// Over the direction buttons, three in a row.
    pub left: Vec<Button>,
    /// The direction buttons, if the screen has them: nine, from the top left.
    pub pad: Option<Vec<Button>>,
    /// Letters to type with, in place of the direction buttons.
    pub letters: Vec<Button>,
    pub style: Style,
}

pub fn esc(name: &str) -> Button {
    Button::new(KeyCode::Escape, "Esc", name)
}

pub fn enter(name: &str) -> Button {
    Button::new(KeyCode::Enter, "Enter", name)
}

pub fn tab(name: &str) -> Button {
    Button::new(KeyCode::Tab, "Tab", name)
}

fn way(key: KeyCode) -> Button {
    Button::new(key, "", "")
}

pub fn up_down() -> [Button; 2] {
    [way(KeyCode::Up), way(KeyCode::Down)]
}

pub fn left_right() -> [Button; 2] {
    [way(KeyCode::Left), way(KeyCode::Right)]
}

pub fn pages() -> [Button; 2] {
    [Button::new(KeyCode::PageUp, "PgUp", "page"), Button::new(KeyCode::PageDown, "PgDn", "page")]
}

/// Digit keys 1 to 9, from `keys` as (digit, name).
pub fn digits(keys: impl IntoIterator<Item = (u8, String)>) -> Vec<Button> {
    let key = |d: u8| crate::ui::DIGIT_KEYS.get(usize::from(d).checked_sub(1)?).copied();
    keys.into_iter().filter_map(|(d, name)| Some(Button::new(key(d)?, d.to_string(), name))).collect()
}

/// The direction buttons; in the middle, wait on the map and Enter elsewhere.
pub fn pad(map: bool) -> Vec<Button> {
    use KeyCode::*;
    let middle = if map { Button::new(S, "S", "wait") } else { enter("choose") };
    [Kp7, Up, Kp9, Left].map(way).into_iter().chain([middle]).chain([Right, Kp1, Down, Kp3].map(way)).collect()
}

/// A button for each letter and digit that `wanted` lets through.
pub fn letters(wanted: impl Fn(char) -> bool) -> Vec<Button> {
    let key = |c: char| Button { press: Press::Char(c), cap: c.to_ascii_uppercase().to_string(), name: String::new() };
    ('a'..='z').chain('0'..='9').filter(|c| wanted(*c)).map(key).collect()
}

/// The button that shows the letters, and hides them again.
pub fn letters_toggle(name: &str) -> Button {
    Button { press: Press::Letters, cap: "ABC".to_string(), name: name.to_string() }
}

pub fn space() -> Button {
    Button { press: Press::Char(' '), cap: "Space".to_string(), name: String::new() }
}

pub fn backspace() -> Button {
    Button::new(KeyCode::Backspace, "Bksp", "delete")
}

/// A full screen: a drag scrolls it.
pub fn full(right: Vec<Button>) -> Sheet {
    Sheet { right, style: Style::Scroll, ..Sheet::default() }
}

/// Something over the map, which keeps its direction buttons so that it
/// doesn't jump aside.
fn over_map(right: Vec<Button>) -> Sheet {
    Sheet { right, pad: Some(pad(false)), ..Sheet::default() }
}

/// The buttons while `mode` is open.
pub fn of_mode(mode: &Mode, game: &Game) -> Sheet {
    match mode {
        Mode::Map if game.state != RunState::Playing => last_screen(),
        Mode::Map => map(game),
        Mode::ChooseTarget | Mode::Leap | Mode::WallStep => over_map(vec![esc("cancel")]),
        Mode::Attack(_) => over_map(vec![esc("cancel"), enter("anywhere")]),
        Mode::Ranged(screen) if screen.is_aiming() => over_map(vec![
            esc("cancel"),
            enter("fire"),
            tab("next"),
            Button::shifted(KeyCode::Tab, "Sh+Tab", "previous"),
        ]),
        Mode::Ranged(_) => over_map(vec![esc("cancel"), enter("choose")]),
        Mode::Stairs(_) => over_map(vec![esc("back"), enter("choose")]),
        Mode::Body(screen) => full(screen.touch_buttons(game)),
        Mode::Inspect(_) => full(part_tree(vec![esc("back")])),
        Mode::Picks(_) => full(part_tree(vec![esc("close"), enter("take")])),
        Mode::Run(screen) => full(screen.touch_buttons()),
        Mode::Abilities(_) => {
            let mut right = vec![esc("close"), Button::new(KeyCode::Space, "Space", "mode")];
            right.extend(up_down());
            right.extend(left_right());
            right.extend(digits((1..=9).map(|d| (d, "set key".to_string()))));
            full(right)
        }
        Mode::Log(_) => {
            let mut right = vec![esc("close"), Button::new(KeyCode::End, "End", "newest")];
            right.extend(up_down());
            right.extend(pages());
            right.push(Button::new(KeyCode::Home, "Home", "oldest"));
            full(right)
        }
        Mode::Keys(..) => full(vec![esc("close")]),
        Mode::Shrine(_) | Mode::Table(_) => full(chooser("back")),
        Mode::Prizes(_) => full(vec![esc("close"), Button::new(KeyCode::G, "G", "take")]),
        Mode::Ending(_) => full(chooser("menu")),
        Mode::Fused(_) => full(vec![esc("skip"), enter("go on")]),
    }
}

/// Up over down, beside Enter.
pub fn choices() -> Vec<Button> {
    let [up, down] = up_down();
    vec![up, enter("choose"), down]
}

/// The same with Esc before them.
pub fn chooser(leave: &str) -> Vec<Button> {
    let [up, down] = up_down();
    vec![esc(leave), up, enter("choose"), down]
}

/// The buttons of a creature's parts, after `first`.
pub fn part_tree(mut first: Vec<Button>) -> Vec<Button> {
    first.push(Button::new(KeyCode::Space, "Space", "fold"));
    first.extend(up_down());
    first.extend(pages());
    first
}

fn last_screen() -> Sheet {
    let mut right = vec![
        esc("menu"),
        Button::blank(),
        Button::new(KeyCode::I, "I", "this run"),
        Button::new(KeyCode::L, "L", "messages"),
    ];
    // Below every button of the map: the taps of a fight's last turn mustn't
    // meet it.
    right.resize(12, Button::blank());
    right.push(Button::new(KeyCode::R, "R", "new run"));
    full(right)
}

fn map(game: &Game) -> Sheet {
    use KeyCode::*;
    let mut right = vec![
        esc("menu"),
        Button::shifted(Slash, "?", "keys"),
        Button::new(I, "I", "this run"),
        Button::new(L, "L", "messages"),
        Button::new(B, "B", "abilities"),
        Button::new(V, "V", "look"),
        tab("body"),
        Button::new(G, "G", "pick up"),
        Button::shifted(E, "Sh+E", "use"),
        Button::new(T, "T", "throw"),
        Button::new(F, "F", "attack"),
    ];
    right.push(enter_does(game).map_or_else(Button::blank, enter));
    if game.leap_wait(game.player()).is_some() {
        right.push(Button::new(J, "J", "leap"));
    }
    if game.reload_names().is_some() {
        right.push(Button::new(R, "R", "reload"));
    }
    if game.make_ammo_offer().is_some() {
        right.push(Button::new(M, "M", "ammo"));
    }
    if game.tutorial.is_some() {
        right.push(Button::shifted(R, "Sh+R", "restart"));
    }
    let keyed = game.ability_rows().into_iter().filter_map(|row| match row.mode {
        AbilityMode::Key(d) => Some((d, row.kind.name().to_string())),
        _ => None,
    });
    Sheet { right, left: digits(keyed), pad: Some(pad(true)), style: Style::Look, ..Sheet::default() }
}

/// What Enter does where the player stands, if anything.
fn enter_does(game: &Game) -> Option<&'static str> {
    if game.on_stairs() {
        Some("stairs")
    } else if game.gift_here().is_some() {
        Some("altar")
    } else if game.table_here() {
        Some("table")
    } else {
        (game.picks_left() > 0).then_some("picks")
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::test_util::human_game;
    use crate::ui::abilities::AbilitiesScreen;
    use crate::ui::body_screen::BodyScreen;
    use crate::ui::run_info::RunInfo;

    fn has(sheet: &Sheet, key: KeyCode) -> bool {
        sheet.right.iter().any(|b| matches!(b.press, Press::Key(k, _) if k == key))
    }

    #[test]
    fn every_screen_can_be_left() {
        let game = human_game(3);
        let modes = [
            Mode::Map,
            Mode::ChooseTarget,
            Mode::Leap,
            Mode::WallStep,
            Mode::Body(BodyScreen::new()),
            Mode::Run(RunInfo::new()),
            Mode::Abilities(AbilitiesScreen::new()),
        ];
        for mode in &modes {
            assert!(has(&of_mode(mode, &game), KeyCode::Escape));
        }
    }

    #[test]
    fn enter_is_offered_only_where_it_does_something() {
        let mut game = human_game(3);
        assert!(!has(&of_mode(&Mode::Map, &game), KeyCode::Enter));
        let (x, y) = game.player().pos;
        game.map.set(x, y, crate::map::Tile::Stairs);
        assert!(has(&of_mode(&Mode::Map, &game), KeyCode::Enter));
        game.state = RunState::Dead;
        let dead = of_mode(&Mode::Map, &game);
        assert!(has(&dead, KeyCode::R) && !has(&dead, KeyCode::Enter) && dead.pad.is_none());
    }

    #[test]
    fn the_pad_has_each_direction_where_it_points() {
        for (i, button) in pad(true).iter().enumerate() {
            let way = (i as i32 % 3 - 1, i as i32 / 3 - 1);
            assert_eq!(button.arrow(), (way != (0, 0)).then_some(way));
        }
    }
}
