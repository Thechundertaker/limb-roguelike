//! The game's name, and how the menu draws it large.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text};

/// What the game is called.
pub const NAME: &str = "Proteusamphitheātrum";

/// The font has no letter with a bar over it, so the bar of this one is
/// drawn by hand over the plain letter.
const LONG_A: char = 'ā';

/// `NAME` as the font can write it.
fn plain() -> String {
    NAME.replace(LONG_A, "a")
}

/// The biggest size up to `size` at which something `width` wide at `size`
/// is no wider than `room`.
fn fitted(size: f32, width: f32, room: f32) -> f32 {
    (size * (room / width).min(1.0)).floor().max(1.0)
}

/// Draw the name centred on `cx` with its baseline at `y`, at `size` or as
/// much smaller as it takes to be no wider than `room`.
pub fn draw(cx: f32, y: f32, size: f32, room: f32, color: Color) {
    let name = plain();
    let width = |text: &str, size: f32| measure_text(text, None, size as u16, 1.0).width;
    let size = fitted(size, width(&name, size), room);
    let left = (cx - width(&name, size) / 2.0).floor();
    draw_text(&name, left, y, size, color);
    if let Some((before, _)) = NAME.split_once(LONG_A) {
        let a = measure_text("a", None, size as u16, 1.0);
        let thick = (size / 14.0).round().max(1.0);
        let top = y - a.offset_y - 2.0 * thick;
        draw_rectangle(left + width(before, size), top.floor(), a.width, thick, color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn the_font_can_write_the_plain_name() {
        assert!(NAME.contains(LONG_A));
        assert_eq!(plain(), "Proteusamphitheatrum");
        assert_eq!(plain().to_lowercase(), env!("CARGO_PKG_NAME"), "the program is named after the game");
    }

    #[test]
    fn the_title_only_shrinks() {
        assert_eq!(fitted(72.0, 640.0, 1000.0), 72.0);
        assert_eq!(fitted(72.0, 640.0, 320.0), 36.0);
    }
}
