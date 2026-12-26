//! The aliens' offer after Freedom (`game::endings`): the scene, and the
//! player's two answers. It opens by itself and stays until one is picked.
//! Nothing is highlighted at first, and a digit or a click on an answer that
//! isn't highlighted only highlights it, so that a key still held or a click
//! too many from the fight can't end the run.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};
use super::sidebar::wrap_words;
use super::slot_menu::MenuInput;
use super::*;
use crate::game::endings::Ending;
use crate::game::{Action, Game};
use crate::input::{is_key_pressed, is_mouse_button_pressed};

const W: f32 = 760.0;
const TEXT_SIZE: f32 = 22.0;
const LINE_H: f32 = 28.0;
const ROW_H: f32 = 34.0;
const PAD: f32 = 28.0;

#[derive(Default)]
pub struct EndingScreen {
    /// Highlighted answer: 0 takes the offer, 1 turns it down.
    highlight: Option<usize>,
    last_mouse: Option<(f32, f32)>,
}

/// Where the panel is and what is in it.
struct Geom {
    x: f32,
    y: f32,
    w: f32,
    h: f32,
    lines: Vec<String>,
}

impl Geom {
    fn of(ending: &Ending) -> Geom {
        let w = W.min(screen_width() - 16.0);
        let width = |s: &str| measure_text(s, None, TEXT_SIZE as u16, 1.0).width;
        let lines = wrap_words(ending.scene, w - 2.0 * PAD, width);
        let h = PAD + lines.len() as f32 * LINE_H + LINE_H + 2.0 * ROW_H + LINE_H + PAD;
        let (x, y) = ((screen_width() - w) / 2.0, (screen_height() - h) / 2.0);
        Geom { x: x.floor().max(0.0), y: y.floor().max(4.0), w, h, lines }
    }

    /// The top of answer `i`.
    fn row(&self, i: usize) -> f32 {
        self.y + PAD + (self.lines.len() as f32 + 1.0) * LINE_H + i as f32 * ROW_H
    }
}

impl EndingScreen {
    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot(self.highlight)
    }

    /// What a frame's input does.
    fn handle(&mut self, input: MenuInput) -> ScreenResult {
        let answer = |i: usize| ScreenResult::Act(Action::AnswerAliens { accept: i == 0 });
        if let Some(i) = input.click.filter(|i| self.highlight == Some(*i)) {
            return answer(i);
        }
        if input.up {
            self.highlight = Some(0);
        } else if input.down {
            self.highlight = Some(1);
        }
        self.highlight = input.digit.filter(|d| *d < 2).or(input.click).or(input.hover).or(self.highlight);
        match self.highlight {
            Some(i) if input.confirm => answer(i),
            _ => ScreenResult::Stay,
        }
    }

    pub fn update(&mut self, game: &Game) -> ScreenResult {
        let Some(ending) = game.open_ending() else { return ScreenResult::Close };
        let at = Geom::of(ending);
        let mouse = mouse_position();
        let moved = self.last_mouse.is_some_and(|m| m != mouse);
        self.last_mouse = Some(mouse);
        let under = (0..2).find(|i| mouse_in(at.x + 8.0, at.row(*i), at.w - 16.0, ROW_H));
        self.handle(MenuInput {
            close: false,
            up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
            down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::X),
            confirm: any_pressed(&[KeyCode::Enter, KeyCode::KpEnter]),
            digit: digit_pressed(),
            hover: under.filter(|_| moved),
            click: under.filter(|_| is_mouse_button_pressed(MouseButton::Left)),
        })
    }

    pub fn draw(&self, game: &Game) {
        let Some(ending) = game.open_ending() else { return };
        let at = Geom::of(ending);
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.75));
        panel(at.x, at.y, at.w, at.h);
        for (i, line) in at.lines.iter().enumerate() {
            draw_text(line, at.x + PAD, at.y + PAD + (i as f32 + 0.7) * LINE_H, TEXT_SIZE, TEXT_COLOR);
        }
        for (i, answer) in [ending.accept, ending.deny].into_iter().enumerate() {
            let chosen = self.highlight == Some(i);
            if chosen {
                draw_rectangle(at.x + 8.0, at.row(i), at.w - 16.0, ROW_H, SELECT_BG);
            }
            let color = if chosen { HIGHLIGHT } else { TEXT_COLOR };
            draw_text(format!("{}) {answer}", i + 1), at.x + PAD, at.row(i) + ROW_H * 0.68, TEXT_SIZE, color);
        }
        let help = "1-2 or Up/Down: choose   Enter or click: do it   Esc: menu";
        draw_text(help, at.x + PAD, at.y + at.h - PAD * 0.8, 17.0, DIM_TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_key_held_from_the_fight_ends_nothing() {
        let mut screen = EndingScreen::default();
        let press = |confirm, digit| MenuInput { confirm, digit, ..Default::default() };
        for input in [press(true, None), press(false, Some(0)), press(false, Some(5))] {
            assert_eq!(screen.handle(input), ScreenResult::Stay);
        }
        assert_eq!(screen.handle(press(true, None)), ScreenResult::Act(Action::AnswerAliens { accept: true }));
    }

    #[test]
    fn each_answer_can_be_picked() {
        let answer = |input| EndingScreen::default().handle(input);
        let no = ScreenResult::Act(Action::AnswerAliens { accept: false });
        assert_eq!(answer(MenuInput { down: true, confirm: true, ..Default::default() }), no);
        // The mouse highlights on its way there, and then the click counts.
        let mut screen = EndingScreen::default();
        let click = || MenuInput { click: Some(1), ..Default::default() };
        assert_eq!(screen.handle(click()), ScreenResult::Stay);
        assert_eq!(screen.handle(click()), no);
    }
}
