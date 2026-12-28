//! The last cutscene (Chig, 2026-12-28): whoever fuses with the core sees six
//! screens, a moving picture in the game's own letters and a text under it,
//! and moves on with a key press. There is one for each intelligence tier.
//! The run is over and on the high scores before it starts, so leaving it
//! costs nothing. The pictures are in `cutscene/pictures.rs`.

mod canvas;
mod pictures;
mod scenes;
mod sketch;

use macroquad::prelude::*;

use self::canvas::{Canvas, COLS, ROWS};
use self::sketch::Sketch;
use super::scale::{draw_text, measure_text, screen_height, screen_width};
use super::sidebar::wrap_words;
use super::*;
use crate::game::Game;
use crate::input::{is_key_pressed, is_mouse_button_pressed};

pub const SCREENS: usize = 6;
/// A screen stays this long whatever is pressed, so that the key that ended
/// the last one doesn't end it too.
const STAYS: f64 = 0.6;
const TEXT_SIZE: f32 = 24.0;
const LINE_H: f32 = 32.0;
const TEXT_W: f32 = 860.0;
/// Room under the picture for the text and the help line.
const TEXT_ROOM: f32 = LINE_H * 5.0;

pub struct Cutscene {
    /// The intelligence tier it is for.
    tier: u32,
    screen: usize,
    /// When this screen came up.
    since: f64,
    sketch: Sketch,
}

impl Cutscene {
    /// The scenes for how `game` was won, if there are any.
    pub fn of(game: &Game) -> Option<Cutscene> {
        let tier = game.fused()?;
        Some(Cutscene { tier, screen: 0, since: get_time(), sketch: Sketch::of(game) })
    }

    /// False once the last screen is left.
    pub fn update(&mut self) -> bool {
        if get_time() - self.since < STAYS {
            return true;
        }
        if is_key_pressed(KeyCode::Escape) {
            return false;
        }
        let keys = [KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space, KeyCode::Right, KeyCode::Down];
        if any_pressed(&keys) || is_mouse_button_pressed(MouseButton::Left) {
            self.screen += 1;
            self.since = get_time();
        }
        self.screen < SCREENS
    }

    pub fn draw(&self) {
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, BLACK);
        let picture = pictures::draw(self.tier, self.screen, (get_time() - self.since) as f32, &self.sketch);
        let below = draw_canvas(&picture, w, h - TEXT_ROOM);
        let width = |s: &str| measure_text(s, None, TEXT_SIZE as u16, 1.0).width;
        let text = scenes::text(self.tier, self.screen);
        for (i, line) in wrap_words(text, (w - 48.0).min(TEXT_W), width).iter().enumerate() {
            let x = ((w - width(line)) / 2.0).floor();
            draw_text(line, x, below + (i as f32 + 1.0) * LINE_H, TEXT_SIZE, TEXT_COLOR);
        }
        let help = format!("{} of {SCREENS}   Enter / click: go on   Esc: skip", self.screen + 1);
        let help_w = measure_text(&help, None, 17, 1.0).width;
        draw_text(&help, ((w - help_w) / 2.0).floor(), h - 14.0, 17.0, DIM_TEXT);
    }
}

/// Draw a picture as large as fits, in the middle of the room it has. Returns
/// where it ends.
fn draw_canvas(picture: &Canvas, w: f32, h: f32) -> f32 {
    let cell = ((w - 16.0) / COLS as f32).min((h - 16.0) / ROWS as f32 / 1.35).floor().max(4.0);
    let line = (cell * 1.35).floor();
    let (left, top) = (((w - cell * COLS as f32) / 2.0).floor(), ((h - line * ROWS as f32) / 2.0).floor().max(4.0));
    let size = (line * 0.95).floor();
    for (x, y, ch, color) in picture.cells() {
        let glyph = ch.to_string();
        let across = measure_text(&glyph, None, size as u16, 1.0).width;
        let at = left + x as f32 * cell + (cell - across) / 2.0;
        draw_text(&glyph, at, top + y as f32 * line + line * 0.78, size, color);
    }
    top + line * ROWS as f32
}
