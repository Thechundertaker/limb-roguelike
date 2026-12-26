//! The high scores screen of the main menu: one line per run, best first,
//! with a tab for the runs from a typed-in subject code.

use macroquad::prelude::*;

use super::main_menu::BUTTON_COLOR;
use super::scale::{draw_text, measure_text, screen_height, screen_width};

use super::*;
use crate::input::{is_key_pressed, is_mouse_button_pressed};
use crate::scores::{Score, ScoreList};

const SIZE: f32 = 20.0;
const TITLE_Y: f32 = 60.0;
const TITLE_SIZE: f32 = 36.0;
const TABS_Y: f32 = 96.0;
const HEAD_Y: f32 = 136.0;
const ROW_H: f32 = 28.0;
/// Column places from the left edge; how it ended takes what is left.
const COLUMNS: [f32; 8] = [0.0, 36.0, 110.0, 165.0, 235.0, 335.0, 410.0, 510.0];

#[derive(Default)]
pub struct ScoresScreen {
    /// Which of `ScoreList::ALL` shows.
    tab: usize,
}

fn tab_name(list: ScoreList) -> &'static str {
    match list {
        ScoreList::Drawn => "New runs",
        ScoreList::Seeded => "From a subject code",
    }
}

fn left() -> f32 {
    ((screen_width() - 1000.0) / 2.0).max(16.0).floor()
}

/// Left and width of each tab.
fn tabs() -> [(f32, f32); 2] {
    let width = |list| measure_text(tab_name(list), None, SIZE as u16, 1.0).width + 20.0;
    let [first, second] = ScoreList::ALL.map(width);
    [(left(), first), (left() + first + 8.0, second)]
}

impl ScoresScreen {
    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot(self.tab)
    }

    /// Read this frame's input. Returns false when the screen should close.
    pub fn update(&mut self) -> bool {
        if any_pressed(&[KeyCode::Tab, KeyCode::Left, KeyCode::Right]) {
            self.tab = 1 - self.tab;
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            match tabs().iter().position(|(x, w)| mouse_in(*x, TABS_Y - 18.0, *w, 26.0)) {
                Some(tab) => self.tab = tab,
                None => return false,
            }
        }
        !is_key_pressed(KeyCode::Escape)
    }

    /// `lists` are in `ScoreList::ALL`'s order.
    pub fn draw(&self, lists: &[Vec<Score>; 2]) {
        draw_text("High scores", left(), TITLE_Y, TITLE_SIZE, PLAYER_COLOR);
        for (i, (x, w)) in tabs().into_iter().enumerate() {
            let on = i == self.tab;
            draw_rectangle(x, TABS_Y - 18.0, w, 26.0, if on { HOVER_COLOR } else { BUTTON_COLOR });
            draw_rectangle_lines(x, TABS_Y - 18.0, w, 26.0, 2.0, if on { HIGHLIGHT } else { PANEL_BORDER });
            let color = if on { HIGHLIGHT } else { TEXT_COLOR };
            draw_text(tab_name(ScoreList::ALL[i]), x + 10.0, TABS_Y, SIZE, color);
        }
        draw_runs(&lists[self.tab]);
        let help = "Tab or Left/Right: the other list   Esc or click: back";
        draw_text(help, left(), screen_height() - 16.0, SIZE, DIM_TEXT);
    }
}

fn draw_runs(scores: &[Score]) {
    let row = |y: f32, cells: [&str; 8], color: Color| {
        for (x, cell) in COLUMNS.iter().zip(cells) {
            draw_text(cell, left() + x, y, SIZE, color);
        }
    };
    row(HEAD_Y, ["", "Score", "Floor", "Turns", "Date", "Version", "Subject", "How it ended"], DIM_TEXT);
    if scores.is_empty() {
        draw_text("No finished runs yet.", left(), HEAD_Y + 30.0, SIZE, TEXT_COLOR);
    }
    for (i, s) in scores.iter().enumerate() {
        // An old seed's code is long: it pushes how it ended to the right.
        let code_w = measure_text(&s.code, None, SIZE as u16, 1.0).width;
        let cause_x = left() + COLUMNS[7].max(COLUMNS[6] + code_w + 12.0);
        let cause = fit_text(&s.cause, screen_width() - cause_x - 16.0, SIZE);
        let (rank, score) = (format!("{}.", i + 1), crate::game::fmt_points(s.score));
        let (floor, turns) = (s.floor.to_string(), s.turns.to_string());
        let color = match (s.won, i) {
            (true, _) => GOOD_COLOR,
            (_, 0) => HIGHLIGHT,
            _ => TEXT_COLOR,
        };
        let y = HEAD_Y + 30.0 + i as f32 * ROW_H;
        row(y, [&rank, &score, &floor, &turns, &s.date, &s.version, &s.code, ""], color);
        draw_text(&cause, cause_x, y, SIZE, color);
    }
}

/// `text`, cut with "..." if it is wider than `max_w`.
fn fit_text(text: &str, max_w: f32, size: f32) -> String {
    let fits = |s: &str| measure_text(s, None, size as u16, 1.0).width <= max_w;
    if fits(text) {
        return text.to_string();
    }
    let mut cut: Vec<char> = text.chars().collect();
    while cut.pop().is_some() {
        let s = cut.iter().collect::<String>() + "...";
        if fits(&s) {
            return s;
        }
    }
    String::new()
}
