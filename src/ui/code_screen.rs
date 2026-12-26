//! "Enter a subject code" on the main menu: type the code of a run to play
//! that run.

use macroquad::prelude::*;

use super::death::draw_centered;
use super::scale::{measure_text, screen_height, screen_width};

use super::sidebar::wrap_words;
use super::*;
use crate::input::{get_char_pressed, is_key_pressed};
use crate::subject_code::{grouped, seed_of, symbol, LONGEST};
use crate::touch::{buttons, Sheet};

const TEXT_SIZE: f32 = 24.0;
const CODE_SIZE: f32 = 48.0;
/// Widest line of the notes under the code.
const NOTES_W: f32 = 700.0;
const NOTES: [&str; 2] = [
    "Every run has a code: the run screen (I) and the last screen show it. The same code gives the same starting body and the same floors, but only in the same version of the game.",
    "Runs from a code have a high score list of their own.",
];
const LOOK_ALIKES: &str = "Codes never have a 0, O, 1, I, L or U.";
const NO_CODE: &str = "That is not a subject code. Most have six letters and digits.";

/// What a frame on the screen came to.
#[derive(Debug, PartialEq, Eq)]
pub enum Entry {
    Typing,
    Back,
    /// The seed of the code that was entered.
    Play(u64),
}

#[derive(Default)]
pub struct CodeScreen {
    /// What is typed so far, without dashes.
    typed: Vec<char>,
    /// Why the last key did nothing.
    problem: Option<&'static str>,
    /// The first frame is over. Keys typed on the menu are still waiting in it,
    /// and aren't meant for here.
    ready: bool,
}

impl CodeScreen {
    /// The buttons for fingers: those a code can have.
    pub fn touch_sheet() -> Sheet {
        let right = vec![buttons::esc("back"), buttons::enter("play"), buttons::backspace()];
        Sheet { letters: buttons::letters(|c| symbol(c).is_some()), ..buttons::full(right) }
    }

    /// Read this frame's input.
    pub fn update(&mut self) -> Entry {
        while let Some(c) = get_char_pressed() {
            if self.ready {
                self.type_char(c);
            }
        }
        self.ready = true;
        if is_key_pressed(KeyCode::Backspace) {
            self.typed.pop();
            self.problem = None;
        }
        if is_key_pressed(KeyCode::Escape) {
            return Entry::Back;
        }
        if any_pressed(&[KeyCode::Enter, KeyCode::KpEnter]) {
            return self.enter();
        }
        Entry::Typing
    }

    fn type_char(&mut self, c: char) {
        if !c.is_alphanumeric() {
            return; // a dash or a space: the screen puts in its own
        }
        self.problem = None;
        match symbol(c) {
            Some(s) if self.typed.len() < LONGEST => self.typed.push(s),
            Some(_) => {}
            None => self.problem = Some(LOOK_ALIKES),
        }
    }

    fn enter(&mut self) -> Entry {
        match seed_of(&grouped(&self.typed)) {
            Some(seed) => Entry::Play(seed),
            None => {
                self.problem = Some(NO_CODE);
                Entry::Typing
            }
        }
    }

    pub fn draw(&self) {
        let (w, h) = (screen_width(), screen_height());
        let mut y = (h * 0.3).floor();
        draw_centered("Enter a subject code", y, 36.0, PLAYER_COLOR);
        y += 70.0;
        draw_centered(&(grouped(&self.typed) + "_"), y, CODE_SIZE, HIGHLIGHT);
        y += 36.0;
        if let Some(problem) = self.problem {
            draw_centered(problem, y, TEXT_SIZE, ENEMY_COLOR);
        }
        y += 48.0;
        let width = |s: &str| measure_text(s, None, 20, 1.0).width;
        for note in NOTES {
            for line in wrap_words(note, (w - 32.0).min(NOTES_W), width) {
                draw_centered(&line, y, 20.0, DIM_TEXT);
                y += 24.0;
            }
            y += 8.0;
        }
        draw_centered("Enter: play   Backspace: delete   Esc: back", h - 16.0, 20.0, DIM_TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn typing(text: &str) -> CodeScreen {
        let mut s = CodeScreen::default();
        text.chars().for_each(|c| s.type_char(c));
        s
    }

    #[test]
    fn a_whole_code_plays_its_run() {
        let mut s = typing("k7q-4mx");
        assert_eq!(grouped(&s.typed), "K7Q-4MX");
        assert_eq!(s.enter(), Entry::Play(seed_of("K7Q-4MX").expect("a code")));
    }

    #[test]
    fn half_a_code_and_look_alikes_say_what_is_wrong() {
        let mut s = typing("k7q");
        assert_eq!((s.enter(), s.problem), (Entry::Typing, Some(NO_CODE)));
        s.type_char('0');
        assert_eq!((s.typed.len(), s.problem), (3, Some(LOOK_ALIKES)));
        s.type_char('4');
        assert_eq!((s.typed.len(), s.problem), (4, None));
        assert_eq!(typing(&"Z".repeat(40)).typed.len(), LONGEST);
    }
}
