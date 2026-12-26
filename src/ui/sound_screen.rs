//! The "Sound" screen of the main menu: how loud the game is. A change is
//! heard at once.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::*;
use crate::audio::Volumes;
use crate::input::{is_key_pressed, is_mouse_button_down, is_mouse_button_pressed};

const ROWS: [(&str, &str); 3] = [
    ("Everything", "All of the game's sound."),
    ("Effects", "The game and its menus."),
    ("Background", "The floor around you."),
];
/// A key press changes a volume by this much.
const STEP: i32 = 5;
const W: f32 = 520.0;
const H: f32 = 244.0;
const ROW_H: f32 = 44.0;
const BAR_X: f32 = 170.0;
const BAR_W: f32 = 270.0;
const SIZE: f32 = 20.0;
const HELP: &str = "Up/Down: select   Left/Right, click or drag: change   Esc: done";

pub struct SoundScreen {
    pub volumes: Volumes,
    selected: usize,
    /// The bar being dragged.
    drag: Option<usize>,
}

/// The volume at `x` on a bar that starts at `left`, in steps of 5.
fn volume_at(x: f32, left: f32) -> u32 {
    let share = ((x - left) / BAR_W).clamp(0.0, 1.0);
    ((share * 100.0 / STEP as f32).round() as i32 * STEP) as u32
}

impl SoundScreen {
    pub fn new(volumes: Volumes) -> SoundScreen {
        SoundScreen { volumes, selected: 0, drag: None }
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot(self.selected)
    }

    fn volume(&mut self, row: usize) -> &mut u32 {
        match row {
            0 => &mut self.volumes.all,
            1 => &mut self.volumes.effects,
            _ => &mut self.volumes.background,
        }
    }

    fn change(&mut self, by: i32) {
        let v = self.volume(self.selected);
        *v = (*v as i32 + by).clamp(0, 100) as u32;
    }

    fn corner() -> (f32, f32) {
        (((screen_width() - W) / 2.0).floor().max(0.0), ((screen_height() - H) / 2.0).floor().max(0.0))
    }

    fn row_y(y: f32, row: usize) -> f32 {
        y + 56.0 + row as f32 * ROW_H
    }

    /// Read this frame's input. Returns false when the screen should close.
    pub fn update(&mut self) -> bool {
        if any_pressed(&[KeyCode::Escape, KeyCode::Enter, KeyCode::KpEnter]) {
            return false;
        }
        let hit = |keys: &[KeyCode]| keys.iter().any(|k| is_key_pressed(*k) || crate::key_repeat(*k));
        if any_pressed(&[KeyCode::Up, KeyCode::W, KeyCode::Kp8]) {
            self.selected = (self.selected + ROWS.len() - 1) % ROWS.len();
        }
        if any_pressed(&[KeyCode::Down, KeyCode::X, KeyCode::Kp2]) {
            self.selected = (self.selected + 1) % ROWS.len();
        }
        if hit(&[KeyCode::Left, KeyCode::A, KeyCode::Kp4]) {
            self.change(-STEP);
        }
        if hit(&[KeyCode::Right, KeyCode::D, KeyCode::Kp6]) {
            self.change(STEP);
        }
        let (x, y) = Self::corner();
        scale::add_handle((x + BAR_X, Self::row_y(y, 0), W - BAR_X - 16.0, ROWS.len() as f32 * ROW_H));
        if is_mouse_button_pressed(MouseButton::Left) {
            self.drag = (0..ROWS.len()).find(|r| mouse_in(x + 8.0, Self::row_y(y, *r), W - 16.0, ROW_H));
        }
        if !is_mouse_button_down(MouseButton::Left) {
            self.drag = None;
        }
        if let Some(row) = self.drag {
            self.selected = row;
            *self.volume(row) = volume_at(mouse_position().0, x + BAR_X);
        }
        true
    }

    pub fn draw(&self) {
        let (x, y) = Self::corner();
        panel(x, y, W, H);
        draw_text("Sound", x + 16.0, y + 34.0, 28.0, HIGHLIGHT);
        let volumes = [self.volumes.all, self.volumes.effects, self.volumes.background];
        for (row, ((label, about), volume)) in ROWS.into_iter().zip(volumes).enumerate() {
            let top = Self::row_y(y, row);
            let selected = row == self.selected;
            if selected {
                draw_rectangle(x + 8.0, top, W - 16.0, ROW_H, SELECT_BG);
            }
            draw_text(label, x + 16.0, top + 19.0, SIZE, if selected { HIGHLIGHT } else { TEXT_COLOR });
            draw_text(about, x + 16.0, top + 36.0, 16.0, DIM_TEXT);
            let (bar_x, bar_y) = (x + BAR_X, top + 6.0);
            draw_rectangle(bar_x, bar_y, BAR_W * volume as f32 / 100.0, 14.0, GOOD_COLOR);
            draw_rectangle_lines(bar_x, bar_y, BAR_W, 14.0, 2.0, PANEL_BORDER);
            let text = if volume == 0 { "off".to_string() } else { volume.to_string() };
            let w = measure_text(&text, None, SIZE as u16, 1.0).width;
            draw_text(&text, x + W - 16.0 - w, top + 19.0, SIZE, TEXT_COLOR);
        }
        draw_text(HELP, x + 16.0, y + H - 16.0, 17.0, DIM_TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn volumes_stop_at_the_ends_and_the_bar_gives_steps() {
        let mut s = SoundScreen::new(Volumes { all: 5, effects: 100, background: 50 });
        s.change(-STEP);
        s.change(-STEP);
        assert_eq!(s.volumes.all, 0);
        s.selected = 1;
        s.change(STEP);
        s.selected = 2;
        s.change(-STEP);
        assert_eq!(s.volumes, Volumes { all: 0, effects: 100, background: 45 });
        assert_eq!(volume_at(-50.0, 0.0), 0);
        assert_eq!(volume_at(BAR_W * 0.52, 0.0), 50);
        assert_eq!(volume_at(BAR_W * 2.0, 0.0), 100);
    }
}
