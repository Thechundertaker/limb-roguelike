//! Playing with fingers: buttons on the screen that press keys, and touches
//! that stand in for the mouse. `input` and `ui::scale` read it, so no
//! screen has to know. On a phone it is always on; `--touch` turns it on
//! elsewhere, with the mouse as the finger, for trying it out.

pub mod buttons;
mod gestures;
mod strips;
mod wording;

use std::cell::{Cell, RefCell};

use macroquad::input::utils::{register_input_subscriber, repeat_all_miniquad_input};
use macroquad::miniquad::{EventHandler, TouchPhase};
use macroquad::prelude::{get_time, MouseButton};

use gestures::{Event, Frame, Gestures, Phase, Scene};
use strips::{Placed, Rect};

pub use buttons::Sheet;
pub use wording::worded;

/// Collects what fingers did since it was last asked.
#[derive(Default)]
struct Watch {
    events: Vec<Event>,
    mouse_held: bool,
}

/// The mouse, when it plays the finger.
const MOUSE: u64 = u64::MAX;

impl Watch {
    fn note(&mut self, phase: Phase, finger: u64, at: (f32, f32)) {
        self.events.push(Event { phase, finger, at });
    }
}

impl EventHandler for Watch {
    fn update(&mut self) {}
    fn draw(&mut self) {}

    fn touch_event(&mut self, phase: TouchPhase, id: u64, x: f32, y: f32) {
        let phase = match phase {
            TouchPhase::Started => Phase::Down,
            TouchPhase::Moved => Phase::Move,
            TouchPhase::Ended => Phase::Up,
            TouchPhase::Cancelled => Phase::Lost,
        };
        self.note(phase, id, (x, y));
    }

    fn mouse_button_down_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button == MouseButton::Left {
            self.mouse_held = true;
            self.note(Phase::Down, MOUSE, (x, y));
        }
    }

    fn mouse_motion_event(&mut self, x: f32, y: f32) {
        if self.mouse_held {
            self.note(Phase::Move, MOUSE, (x, y));
        }
    }

    fn mouse_button_up_event(&mut self, button: MouseButton, x: f32, y: f32) {
        if button == MouseButton::Left {
            self.mouse_held = false;
            self.note(Phase::Up, MOUSE, (x, y));
        }
    }
}

#[derive(Default)]
struct Fingers {
    subscriber: Option<usize>,
    watch: Watch,
    gestures: Gestures,
    frame: Frame,
    sheet: Sheet,
    /// The buttons as they were last drawn: the ones a finger aims at.
    placed: Vec<Placed>,
    handles: Vec<Rect>,
    /// The player asked for letters to type with.
    letters: bool,
}

thread_local! {
    static ON: Cell<bool> = const { Cell::new(false) };
    static FINGERS: RefCell<Fingers> = RefCell::default();
}

/// Whether the game is played with fingers.
pub fn on() -> bool {
    ON.with(Cell::get)
}

/// Turn it on where it belongs. Call it once, before the first frame.
pub fn start() {
    let on = cfg!(target_os = "android") || std::env::args().any(|a| a == "--touch");
    ON.with(|o| o.set(on));
    if on {
        // Touches are read here; as mouse events too they would count twice.
        macroquad::input::simulate_mouse_with_touch(false);
        let subscriber = register_input_subscriber();
        FINGERS.with_borrow_mut(|f| f.subscriber = Some(subscriber));
    }
}

/// Read what the fingers did. Call it at the start of every frame, before
/// anything reads input.
pub fn read() {
    let now = if on() { get_time() } else { return };
    FINGERS.with_borrow_mut(|f| {
        if let Some(subscriber) = f.subscriber {
            repeat_all_miniquad_input(&mut f.watch, subscriber);
        }
        let events = std::mem::take(&mut f.watch.events);
        let handles = std::mem::take(&mut f.handles);
        let height = macroquad::prelude::screen_height();
        let scene = Scene { style: f.sheet.style, height, buttons: &f.placed, handles: &handles };
        f.frame = f.gestures.update(&events, now, &scene);
        f.letters ^= f.frame.letters;
    });
}

/// Something of what the fingers did this frame.
pub fn frame<T>(read: impl FnOnce(&Frame) -> T) -> T {
    FINGERS.with_borrow(|f| read(&f.frame))
}

/// The next letter typed with the buttons this frame.
pub fn next_char() -> Option<char> {
    FINGERS.with_borrow_mut(|f| (!f.frame.typed.is_empty()).then(|| f.frame.typed.remove(0)))
}

/// Whether the player asked for letters to type with.
pub fn wants_letters() -> bool {
    FINGERS.with_borrow(|f| f.letters)
}

/// Put away the letters, for a screen that has none.
pub fn drop_letters() {
    FINGERS.with_borrow_mut(|f| f.letters = false);
}

/// The buttons from here on. Call it before the screen is laid out: they
/// take room from it.
pub fn set_sheet(sheet: impl FnOnce() -> Sheet) {
    if on() {
        let sheet = sheet();
        FINGERS.with_borrow_mut(|f| f.sheet = sheet);
    }
}

/// How much of the window's width the buttons take, left and right.
pub fn strip_widths() -> (f32, f32) {
    if !on() {
        return (0.0, 0.0);
    }
    FINGERS.with_borrow(|f| strips::widths(crate::ui::scale::window_size(), &f.sheet))
}

/// Let a finger drag what is in this rectangle (of the window's own pixels)
/// like a mouse would, this frame.
pub fn add_handle(rect: Rect) {
    if on() {
        FINGERS.with_borrow_mut(|f| f.handles.push(rect));
    }
}

/// Draw the buttons. Call it last: it goes over what the screen drew past
/// its edges, and leaves the camera at the window's own pixels.
pub fn draw() {
    if !on() {
        return;
    }
    FINGERS.with_borrow_mut(|f| {
        let window = crate::ui::scale::window_size();
        f.placed = strips::place(window, &f.sheet);
        strips::draw(window, &f.sheet, &f.placed, &f.gestures.held());
    });
}
