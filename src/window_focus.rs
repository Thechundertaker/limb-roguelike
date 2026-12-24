//! Whether the player is in the game's window or in another one. macroquad
//! doesn't say, but passes on what the system tells the window: it was left
//! or minimised, or it is back.

use std::cell::RefCell;

use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::miniquad::EventHandler;

struct Watch {
    subscriber: usize,
    here: Here,
}

/// The window has the focus when the game starts.
struct Here(bool);

impl EventHandler for Here {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn window_minimized_event(&mut self) {
        self.0 = false;
    }

    fn window_restored_event(&mut self) {
        self.0 = true;
    }
}

thread_local! {
    static WATCH: RefCell<Option<Watch>> = const { RefCell::new(None) };
}

/// Whether the player is in the game's window. Call it every frame:
/// macroquad keeps every event until it is read here.
pub fn has_focus() -> bool {
    WATCH.with_borrow_mut(|w| {
        let watch = w.get_or_insert_with(|| Watch { subscriber: register_input_subscriber(), here: Here(true) });
        repeat_all_miniquad_input(&mut watch.here, watch.subscriber);
        watch.here.0
    })
}
