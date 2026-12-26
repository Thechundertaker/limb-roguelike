//! The text size setting: every screen is laid out in "logical" pixels and
//! drawn that many times bigger, so one factor enlarges every panel, list
//! and menu together.
//!
//! The functions here stand in for macroquad's of the same name, which
//! work in the window's own pixels: `ui` files and `main.rs` import these
//! by name. Shapes need no wrapper, since `begin` sets a camera that
//! enlarges them; text is drawn from glyphs of the real size, so it stays
//! sharp. At 100% each one is exactly macroquad's.

use std::cell::Cell;

use crate::alien_script::at_moment;
use crate::touch;

use macroquad::prelude::{set_camera, set_default_camera, vec2, Camera2D, Color, Font, TextDimensions, TextParams};

/// The smallest logical window a bigger text size may leave a screen, so
/// that everything on it still fits. GUESS.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Room {
    /// The map with its panels, and most screens.
    Map,
    /// The body screen and those laid out like it: two wide columns.
    Body,
}

impl Room {
    fn least(self) -> (f32, f32) {
        match self {
            Room::Map => (860.0, 500.0),
            Room::Body => (1180.0, 600.0),
        }
    }
}

thread_local! {
    static SCALE: Cell<f32> = const { Cell::new(1.0) };
    /// What the buttons for fingers take of the window's width, left and right.
    static STRIPS: Cell<(f32, f32)> = const { Cell::new((0.0, 0.0)) };
}

/// The factor drawn at in a window of this many real pixels when the
/// player asks for `percent`: less if the screens would not fit, never
/// below 1.
pub fn fitting(percent: u32, window: (f32, f32), room: Room) -> f32 {
    let least = room.least();
    let fits = (window.0 / least.0).min(window.1 / least.1);
    (percent as f32 / 100.0).min(fits).max(1.0)
}

/// The factor on a phone, whose window can't be made bigger: as big as fits,
/// or as small as it takes, whatever text size is asked for.
fn filling(window: (f32, f32), room: Room) -> f32 {
    // A phone is low, and at the least height the body screen shows only two
    // loose parts at a time. GUESS.
    let more = if room == Room::Body { 80.0 } else { 0.0 };
    let least = room.least();
    (window.0 / least.0).min(window.1 / (least.1 + more)).max(0.1)
}

/// The factor in use this frame.
pub fn current() -> f32 {
    SCALE.with(Cell::get)
}

/// What a map zoom of 1 is, in real pixels a logical one: the zoom is of real
/// pixels, but a phone's are too small to mean anything.
pub fn zoom_unit() -> f32 {
    if touch::on() {
        1.0
    } else {
        current()
    }
}

/// The window's size in its own pixels.
pub fn window_size() -> (f32, f32) {
    (macroquad::prelude::screen_width(), macroquad::prelude::screen_height())
}

/// Lay out and draw at the player's text size from here on, between the
/// buttons for fingers if there are any. Call it before reading the mouse or
/// drawing.
pub fn begin(percent: u32, room: Room) {
    let window = window_size();
    let strips = touch::strip_widths();
    let between = (window.0 - strips.0 - strips.1, window.1);
    let scale = if touch::on() { filling(between, room) } else { fitting(percent, window, room) };
    SCALE.with(|s| s.set(scale));
    STRIPS.with(|s| s.set(strips));
    if scale == 1.0 && strips.0 == 0.0 {
        set_default_camera();
    } else {
        // The whole window, with the screen's own corner past the left strip.
        let (w, h) = (window.0 / scale, window.1 / scale);
        let target = vec2(w / 2.0 - strips.0 / scale, h / 2.0);
        set_camera(&Camera2D { target, zoom: vec2(2.0 / w, 2.0 / h), ..Default::default() });
    }
}

pub fn screen_width() -> f32 {
    let (left, right) = STRIPS.with(Cell::get);
    (macroquad::prelude::screen_width() - left - right) / current()
}

pub fn screen_height() -> f32 {
    macroquad::prelude::screen_height() / current()
}

/// Where the mouse is, or the finger. Away from the screen when there is
/// neither.
pub fn mouse_position() -> (f32, f32) {
    if touch::on() && touch::frame(|f| f.pointer.is_none()) {
        return (-1000.0, -1000.0);
    }
    let (x, y) = touch::frame(|f| f.pointer).unwrap_or_else(macroquad::prelude::mouse_position);
    let (left, _) = STRIPS.with(Cell::get);
    ((x - left) / current(), y / current())
}

/// A rectangle of the screen that a finger may drag like a mouse would.
pub fn add_handle((x, y, w, h): (f32, f32, f32, f32)) {
    let (left, _) = STRIPS.with(Cell::get);
    let scale = current();
    touch::add_handle((x * scale + left, y * scale, w * scale, h * scale));
}

/// The glyph size to rasterise for logical size `size`, and the factor
/// that brings it back to `size`.
fn glyphs(size: u16, scale: f32) -> (u16, f32) {
    let real = (size as f32 * scale).round().max(1.0);
    (real as u16, size as f32 / real)
}

/// How often a letter of the aliens' that won't hold still changes, in
/// times a second. GUESS.
const SHIFTS: f64 = 8.0;

/// Seeds the symbols of the shifting letters drawn at a place right now.
/// Apart from `Game::rng`: drawing must never change a run.
fn moment(x: f32, y: f32) -> u64 {
    let tick = (macroquad::prelude::get_time() * SHIFTS) as u64;
    let place = (u64::from(x.to_bits()) << 32) | u64::from(y.to_bits());
    tick.wrapping_mul(0x9E37_79B9_7F4A_7C15) ^ place.wrapping_mul(0xD6E8_FEB8_6659_FD93)
}

pub fn measure_text(text: impl AsRef<str>, font: Option<&Font>, size: u16, font_scale: f32) -> TextDimensions {
    let (size, back) = glyphs(size, current());
    let worded = touch::worded(text.as_ref());
    // Always the same symbols, so that nothing laid out by it moves about.
    let text = at_moment(&worded, 0);
    macroquad::prelude::measure_text(text, font, size, font_scale * back)
}

pub fn draw_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    let (font_size, font_scale) = glyphs(size as u16, current());
    let worded = touch::worded(text.as_ref());
    let text = at_moment(&worded, moment(x, y));
    macroquad::prelude::draw_text_ex(text, x, y, TextParams { font_size, font_scale, color, ..Default::default() })
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn text_grows_only_as_far_as_the_screens_fit() {
        assert_eq!(fitting(100, (1280.0, 686.0), Room::Map), 1.0);
        assert_eq!(fitting(125, (1280.0, 686.0), Room::Map), 1.25);
        // Asking for 200% in the default window gives what fits.
        let got = fitting(200, (1280.0, 686.0), Room::Map);
        assert!(got > 1.3 && got < 1.5, "{got}");
        assert_eq!(fitting(200, (1920.0, 1080.0), Room::Map), 2.0);
        // A tiny window is never shrunk.
        assert_eq!(fitting(200, (640.0, 480.0), Room::Map), 1.0);
        // The body screen needs more room, so it grows less.
        assert!(fitting(200, (1920.0, 1080.0), Room::Body) < 2.0);
    }

    #[test]
    fn a_phone_is_filled_whatever_its_pixels() {
        // Two phones of one shape, one with twice the pixels.
        let (small, big) = (filling((1000.0, 540.0), Room::Body), filling((2000.0, 1080.0), Room::Body));
        assert!(small < 1.0 && (big - 2.0 * small).abs() < 1e-4, "{small} {big}");
        assert!(1000.0 / small >= 1180.0 - 0.01 && 540.0 / small >= 600.0 - 0.01);
    }

    #[test]
    fn glyphs_come_back_to_their_logical_size() {
        assert_eq!(glyphs(20, 1.0), (20, 1.0));
        let (real, back) = glyphs(18, 1.25);
        assert_eq!(real, 23);
        assert!((real as f32 * back - 18.0).abs() < 1e-4);
    }
}
