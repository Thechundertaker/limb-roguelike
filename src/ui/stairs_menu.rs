//! The choice at the stairs (`>` or Enter on open stairs): the two floors
//! they lead to, with what each is like and who lives there. 1 / 2, a
//! click, or Up / Down and Enter goes down; Esc stays, at no cost. What is
//! not shown: special rooms, loot and how hard it is.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::slot_menu::{step, MenuEvent, MenuInput};
use super::*;
use crate::game::Action;
use crate::theme::Theme;

const W: f32 = 610.0;
const LINE_H: f32 = 24.0;
/// An option: two lines of text and a little air.
const ROW_H: f32 = LINE_H * 2.0 + 10.0;
const TEXT_SIZE: f32 = 20.0;
const PAD: f32 = 18.0;
/// Column of what a floor is like, from the panel's left edge.
const COL_TEXT: f32 = 200.0;
const H: f32 = PAD + LINE_H * 1.5 + 2.0 * ROW_H + LINE_H * 1.25 + PAD;

pub struct StairsMenu {
    floors: [Theme; 2],
    /// The floor number they would be.
    depth: u32,
    /// Highlighted row.
    highlight: usize,
    /// Mouse position last frame: hovering only moves the highlight when
    /// the mouse moves, so it doesn't fight the arrow keys.
    last_mouse: Option<(f32, f32)>,
}

/// The panel's top left corner.
fn corner() -> (f32, f32) {
    (((screen_width() - W) / 2.0).floor().max(0.0), ((screen_height() - H) / 2.0).floor().max(4.0))
}

/// The top of row `i`, for a panel at `y`.
fn row_top(y: f32, i: usize) -> f32 {
    y + PAD + LINE_H * 1.5 + i as f32 * ROW_H
}

impl StairsMenu {
    pub fn new(floors: [Theme; 2], depth: u32) -> StairsMenu {
        StairsMenu { floors, depth, highlight: 0, last_mouse: None }
    }

    /// What a frame's input does.
    fn handle(&mut self, input: MenuInput) -> ScreenResult {
        match step(input, &mut self.highlight, self.floors.len()) {
            MenuEvent::Stay => ScreenResult::Stay,
            MenuEvent::Close => ScreenResult::Close,
            MenuEvent::Pick(i) => ScreenResult::Act(Action::DescendTo(self.floors[i])),
        }
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot(self.highlight)
    }

    pub fn update(&mut self) -> ScreenResult {
        let (x, y) = corner();
        let mouse = mouse_position();
        let moved = self.last_mouse.is_some_and(|m| m != mouse);
        self.last_mouse = Some(mouse);
        let under = (0..self.floors.len()).find(|i| mouse_in(x + 8.0, row_top(y, *i), W - 16.0, ROW_H));
        self.handle(MenuInput {
            close: is_key_pressed(KeyCode::Escape),
            up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
            down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::X),
            confirm: any_pressed(&[KeyCode::Enter, KeyCode::KpEnter]),
            digit: digit_pressed(),
            hover: under.filter(|_| moved),
            click: under.filter(|_| is_mouse_button_pressed(MouseButton::Left)),
        })
    }

    pub fn draw(&self) {
        let (x, y) = corner();
        let tx = x + PAD;
        let text = |s: &str, x: f32, top: f32, color: Color| draw_text(s, x, top + LINE_H * 0.75, TEXT_SIZE, color);
        panel(x, y, W, H);
        draw_text("The stairs split", tx, y + PAD + 18.0, 24.0, HIGHLIGHT);
        let floor = format!("floor {}", self.depth);
        let width = measure_text(&floor, None, TEXT_SIZE as u16, 1.0).width;
        draw_text(&floor, x + W - PAD - width, y + PAD + 18.0, TEXT_SIZE, DIM_TEXT);
        for (i, theme) in self.floors.into_iter().enumerate() {
            let top = row_top(y, i);
            let chosen = i == self.highlight;
            if chosen {
                draw_rectangle(x + 8.0, top, W - 16.0, ROW_H, SELECT_BG);
            }
            let top = top + 5.0;
            let color = if chosen { HIGHLIGHT } else { TEXT_COLOR };
            text(&format!("{})", i + 1), tx, top, color);
            text(theme.name(), tx + 30.0, top, color);
            text(theme.looks(), x + COL_TEXT, top, TEXT_COLOR);
            text(theme.dwellers(), x + COL_TEXT, top + LINE_H, DIM_TEXT);
        }
        let help = "1-2 / click: go down   Up/Down + Enter   Esc: stay here";
        draw_text(help, tx, y + H - PAD, 17.0, DIM_TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn each_row_goes_to_its_floor_and_esc_stays() {
        let two = [Theme::Rifts, Theme::Crypts];
        let goes = |input| match StairsMenu::new(two, 4).handle(input) {
            ScreenResult::Act(Action::DescendTo(t)) => Some(t),
            _ => None,
        };
        assert_eq!(goes(MenuInput { digit: Some(0), ..Default::default() }), Some(Theme::Rifts));
        assert_eq!(goes(MenuInput { digit: Some(1), ..Default::default() }), Some(Theme::Crypts));
        assert_eq!(goes(MenuInput { digit: Some(2), ..Default::default() }), None);
        assert_eq!(goes(MenuInput { click: Some(1), ..Default::default() }), Some(Theme::Crypts));
        assert_eq!(goes(MenuInput { down: true, confirm: true, ..Default::default() }), Some(Theme::Crypts));
        assert!(matches!(
            StairsMenu::new(two, 4).handle(MenuInput { close: true, ..Default::default() }),
            ScreenResult::Close
        ));
    }
}
