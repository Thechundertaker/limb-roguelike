//! The keyboard and the mouse, whether real or played by fingers (`touch`).
//! These stand in for macroquad's functions of the same name: every file
//! that reads input imports them by name, or the phone's buttons won't
//! reach it.

use macroquad::prelude::{KeyCode, MouseButton};

use crate::touch;

pub fn is_key_pressed(key: KeyCode) -> bool {
    macroquad::prelude::is_key_pressed(key) || touch::frame(|f| f.pressed.contains(&key))
}

pub fn is_key_down(key: KeyCode) -> bool {
    macroquad::prelude::is_key_down(key) || touch::frame(|f| f.down.contains(&key))
}

/// The next character typed this frame.
pub fn get_char_pressed() -> Option<char> {
    macroquad::prelude::get_char_pressed().or_else(touch::next_char)
}

/// A finger only has a left button: what a right or middle click does has a
/// button on the screen.
pub fn is_mouse_button_pressed(button: MouseButton) -> bool {
    if touch::on() {
        return button == MouseButton::Left && touch::frame(|f| f.click);
    }
    macroquad::prelude::is_mouse_button_pressed(button)
}

pub fn is_mouse_button_down(button: MouseButton) -> bool {
    if touch::on() {
        return button == MouseButton::Left && touch::frame(|f| f.holding);
    }
    macroquad::prelude::is_mouse_button_down(button)
}

pub fn mouse_wheel() -> (f32, f32) {
    if touch::on() {
        return touch::frame(|f| f.wheel);
    }
    macroquad::prelude::mouse_wheel()
}
