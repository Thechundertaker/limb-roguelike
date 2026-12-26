//! The tutorial's text box: what to do now, at the top of the map, or in the
//! left column of the body screen under the list, which makes room for it.

use std::cell::Cell;

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text};

use super::element_ui::wrap_spans;
use super::*;
use crate::game::Game;
use crate::touch;

const SIZE: f32 = 20.0;
const LINE_H: f32 = 23.0;
const PAD: f32 = 10.0;
/// Colour of the box's border and heading.
const ACCENT: Color = Color::new(0.55, 0.85, 1.0, 1.0);

thread_local! {
    /// Height the body screen leaves free under its body list.
    static RESERVED: Cell<f32> = const { Cell::new(0.0) };
}

/// Height the body screen leaves free under its body list.
pub fn reserved() -> f32 {
    RESERVED.with(Cell::get)
}

/// Keep room under the body list for the box, if `on` and `game` is the
/// tutorial. Call before the screen reads input and before it is drawn.
pub fn reserve(game: &Game, on: bool) {
    let h =
        if on && game.tutorial.is_some() { height(lines(game, body_screen::tutorial_place().2).len()) } else { 0.0 };
    RESERVED.with(|r| r.set(h));
}

/// A line of the tutorial's text, with its keys ("[Tab]") highlighted.
fn spans(line: &str) -> Vec<(String, Color)> {
    let mut out = Vec::new();
    let mut rest = line;
    while let Some(open) = rest.find('[') {
        let Some(close) = rest[open..].find(']') else { break };
        out.push((rest[..open].to_string(), TEXT_COLOR));
        out.push((rest[open..=open + close].to_string(), HIGHLIGHT));
        rest = &rest[open + close + 1..];
    }
    out.push((rest.to_string(), TEXT_COLOR));
    out
}

/// The text wrapped to a box `w` px wide.
fn lines(game: &Game, w: f32) -> Vec<Vec<(String, Color)>> {
    let fits = |s: &str| measure_text(s, None, SIZE as u16, 1.0).width <= w - 2.0 * PAD;
    game.tutorial_text().iter().flat_map(|l| wrap_spans(&spans(&touch::worded(l)), fits)).collect()
}

/// The height of a box of `rows` lines.
fn height(rows: usize) -> f32 {
    rows as f32 * LINE_H + 2.0 * PAD
}

/// Draw the box: over the top of the map with a heading, or under the body
/// list if that has made room (`reserve`).
pub fn draw(game: &Game, lay: &Layout) {
    let Some(t) = &game.tutorial else { return };
    let in_body = reserved() > 0.0;
    let (left, w) = if in_body {
        (body_screen::tutorial_place().0, body_screen::tutorial_place().2)
    } else {
        (0.0, lay.map_area_w)
    };
    let lines = lines(game, w);
    let h = height(lines.len() + usize::from(!in_body));
    let top = if in_body { body_screen::tutorial_place().1 - h } else { 0.0 };
    draw_rectangle(left, top, w, h, PANEL_BG);
    draw_rectangle_lines(left, top, w, h, 2.0, ACCENT);
    let mut base = top + PAD - LINE_H * 0.3;
    if !in_body {
        base += LINE_H;
        draw_text(format!("Tutorial: {}", t.progress()), PAD, base, SIZE, ACCENT);
        let note = "Shift+R: restart this room   Esc: menu";
        let note_w = measure_text(note, None, 16, 1.0).width;
        draw_text(note, w - PAD - note_w, base, 16.0, DIM_TEXT);
    }
    for line in &lines {
        base += LINE_H;
        let mut x = left + PAD;
        for (text, color) in line {
            // Keys are not game words: no tooltip on them.
            x += if *color == HIGHLIGHT {
                draw_text(text, x, base, SIZE, *color).width
            } else {
                keywords::draw_kw(text, x, base, SIZE, *color)
            };
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn keys_are_highlighted() {
        let got: Vec<(String, bool)> =
            spans("Press [Tab] or [>].").into_iter().map(|(s, c)| (s, c == HIGHLIGHT)).collect();
        let want = [("Press ", false), ("[Tab]", true), (" or ", false), ("[>]", true), (".", false)];
        assert_eq!(got, want.map(|(s, k)| (s.to_string(), k)));
        assert_eq!(spans("no keys").len(), 1);
    }
}
