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
}

/// The factor drawn at in a window of this many real pixels when the
/// player asks for `percent`: less if the screens would not fit, never
/// below 1.
pub fn fitting(percent: u32, window: (f32, f32), room: Room) -> f32 {
    let least = room.least();
    let fits = (window.0 / least.0).min(window.1 / least.1);
    (percent as f32 / 100.0).min(fits).max(1.0)
}

/// The factor in use this frame.
pub fn current() -> f32 {
    SCALE.with(Cell::get)
}

/// The window's size in its own pixels.
pub fn window_size() -> (f32, f32) {
    (macroquad::prelude::screen_width(), macroquad::prelude::screen_height())
}

/// Lay out and draw at the player's text size from here on. Call it before
/// reading the mouse or drawing.
pub fn begin(percent: u32, room: Room) {
    let scale = fitting(percent, window_size(), room);
    SCALE.with(|s| s.set(scale));
    if scale == 1.0 {
        set_default_camera();
    } else {
        let (w, h) = (screen_width(), screen_height());
        set_camera(&Camera2D { target: vec2(w / 2.0, h / 2.0), zoom: vec2(2.0 / w, 2.0 / h), ..Default::default() });
    }
}

pub fn screen_width() -> f32 {
    macroquad::prelude::screen_width() / current()
}

pub fn screen_height() -> f32 {
    macroquad::prelude::screen_height() / current()
}

pub fn mouse_position() -> (f32, f32) {
    let (x, y) = macroquad::prelude::mouse_position();
    (x / current(), y / current())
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
    // Always the same symbols, so that nothing laid out by it moves about.
    let text = at_moment(text.as_ref(), 0);
    macroquad::prelude::measure_text(text, font, size, font_scale * back)
}

pub fn draw_text(text: impl AsRef<str>, x: f32, y: f32, size: f32, color: Color) -> TextDimensions {
    let (font_size, font_scale) = glyphs(size as u16, current());
    let text = at_moment(text.as_ref(), moment(x, y));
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
    fn glyphs_come_back_to_their_logical_size() {
        assert_eq!(glyphs(20, 1.0), (20, 1.0));
        let (real, back) = glyphs(18, 1.25);
        assert_eq!(real, 23);
        assert!((real as f32 * back - 18.0).abs() < 1e-4);
    }
}
