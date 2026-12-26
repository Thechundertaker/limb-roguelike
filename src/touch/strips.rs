//! Where the buttons go: a strip on each side of the screen, under the
//! thumbs, with the game between them, so that no button covers anything.

use macroquad::prelude::*;

use super::buttons::{Button, Press, Sheet};
use crate::ui::{DIM_TEXT, HIGHLIGHT, PANEL_BG, PANEL_BORDER, SELECT_BG, TEXT_COLOR};

pub type Rect = (f32, f32, f32, f32);

/// Button rows in the window's height: about 9 mm each on a phone. A tablet
/// is taller, so it has more. GUESS.
const ROWS_PHONE: usize = 7;
const ROWS_TABLET: usize = 11;
/// Wider than this many times its height, a window is a phone's.
const PHONE_SHAPE: f32 = 1.7;
/// Columns of buttons on the right, and of letters on the left.
const COLUMNS: usize = 2;
const LETTER_COLUMNS: usize = 5;
/// The least rows of letters, so that a few don't become huge.
const LETTER_ROWS: usize = 8;
/// The most of the window's width that letters take: a folding phone is
/// nearly square. GUESS.
const LETTERS_MOST: f32 = 0.4;
/// Space between buttons, as a share of one.
const GAP: f32 = 0.05;

/// A button and where it is, in the window's own pixels.
#[derive(Clone, Debug)]
pub struct Placed {
    pub rect: Rect,
    pub button: Button,
}

fn rows((w, h): (f32, f32)) -> usize {
    if w > h * PHONE_SHAPE {
        ROWS_PHONE
    } else {
        ROWS_TABLET
    }
}

fn letter_rows(sheet: &Sheet) -> usize {
    sheet.letters.len().div_ceil(LETTER_COLUMNS).max(LETTER_ROWS)
}

/// How wide the strips on the left and right are.
pub fn widths(window: (f32, f32), sheet: &Sheet) -> (f32, f32) {
    let cell = window.1 / rows(window) as f32;
    let left = if !sheet.letters.is_empty() {
        (window.1 / letter_rows(sheet) as f32 * LETTER_COLUMNS as f32).min(window.0 * LETTERS_MOST)
    } else if sheet.pad.is_some() {
        cell * 3.0
    } else {
        0.0
    };
    (left.floor(), (cell * COLUMNS as f32).floor())
}

/// Put `buttons` in rows of `columns` from (x, y) on.
fn grid(out: &mut Vec<Placed>, buttons: &[Button], (x, y): (f32, f32), columns: usize, (w, h): (f32, f32)) {
    for (i, button) in buttons.iter().enumerate().filter(|(_, b)| b.press != Press::Nothing) {
        let (col, row) = ((i % columns) as f32, (i / columns) as f32);
        let gap = w.min(h) * GAP;
        let rect = (x + col * w + gap, y + row * h + gap, w - 2.0 * gap, h - 2.0 * gap);
        out.push(Placed { rect, button: button.clone() });
    }
}

/// Where each button of a sheet goes.
pub fn place(window: (f32, f32), sheet: &Sheet) -> Vec<Placed> {
    let (w, h) = window;
    let (left, right) = widths(window, sheet);
    let cell = h / rows(window) as f32;
    let mut out = Vec::new();
    // More buttons than rows for them: lower ones.
    let right_rows = sheet.right.len().div_ceil(COLUMNS).max(rows(window));
    let size = (right / COLUMNS as f32, h / right_rows as f32);
    grid(&mut out, &sheet.right, (w - right, 0.0), COLUMNS, size);
    if !sheet.letters.is_empty() {
        let size = (left / LETTER_COLUMNS as f32, h / letter_rows(sheet) as f32);
        grid(&mut out, &sheet.letters, (0.0, 0.0), LETTER_COLUMNS, size);
    } else if let Some(pad) = &sheet.pad {
        let pad_top = h - 3.0 * cell;
        grid(&mut out, pad, (0.0, pad_top), 3, (left / 3.0, cell));
        // The abilities, right above the thumb.
        let above = sheet.left.len().div_ceil(3) as f32 * cell;
        grid(&mut out, &sheet.left, (0.0, pad_top - above), 3, (left / 3.0, cell));
    }
    out
}

/// Draw the strips and the buttons over whatever the game drew there.
/// `held` are the ones under a finger.
pub fn draw(window: (f32, f32), sheet: &Sheet, placed: &[Placed], held: &[Press]) {
    set_default_camera();
    let (w, h) = window;
    let (left, right) = widths(window, sheet);
    draw_rectangle(0.0, 0.0, left, h, BLACK);
    draw_rectangle(w - right, 0.0, right, h, BLACK);
    for Placed { rect: (x, y, w, h), button } in placed {
        let fill = if held.contains(&button.press) { SELECT_BG } else { PANEL_BG };
        draw_rectangle(*x, *y, *w, *h, fill);
        draw_rectangle_lines(*x, *y, *w, *h, 2.0, PANEL_BORDER);
        let middle = (x + w / 2.0, y + h / 2.0);
        if let Some(way) = button.arrow() {
            arrow(middle, way, w.min(*h) * 0.26);
        } else if button.name.is_empty() {
            label(&button.cap, middle, h * 0.55, *w, HIGHLIGHT);
        } else {
            label(&button.cap, (middle.0, y + h * 0.33), h * 0.34, *w, HIGHLIGHT);
            label(&button.name, (middle.0, y + h * 0.73), h * 0.27, *w, TEXT_COLOR);
        }
    }
}

/// Text centred on a point, as big as `size` or as fits in `w`.
fn label(text: &str, (x, y): (f32, f32), size: f32, w: f32, color: Color) {
    let full = measure_text(text, None, size as u16, 1.0).width;
    let size = (size * (w * 0.92 / full.max(1.0)).min(1.0)).floor();
    let width = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, (x - width / 2.0).floor(), (y + size * 0.3).floor(), size, color);
}

/// The font has no arrows, so they are drawn.
fn arrow((x, y): (f32, f32), (dx, dy): (i32, i32), size: f32) {
    let middle = vec2(x, y);
    let way = vec2(dx as f32, dy as f32) * size;
    if dx != 0 && dy != 0 {
        // A corner, pointing where it goes.
        let way = way * 0.7;
        draw_triangle(middle + way, middle + vec2(way.x, -way.y), middle + vec2(-way.x, way.y), DIM_TEXT);
        return;
    }
    let side = vec2(-way.y, way.x) * 0.8;
    draw_triangle(middle + way, middle - way * 0.6 + side, middle - way * 0.6 - side, TEXT_COLOR);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::touch::buttons;

    /// A phone, a small old phone, a tablet and a square window.
    const WINDOWS: [(f32, f32); 4] = [(2400.0, 1080.0), (1280.0, 720.0), (2560.0, 1600.0), (1000.0, 1000.0)];

    #[test]
    fn buttons_stay_in_their_strips_and_never_overlap() {
        let many: Vec<Button> = (0..19).map(|_| Button::new(KeyCode::G, "G", "pick up")).collect();
        let sheets = [
            Sheet { right: many.clone(), left: many[..9].to_vec(), pad: Some(buttons::pad(false)), ..Sheet::default() },
            Sheet { right: many[..3].to_vec(), letters: buttons::letters(|_| true), ..Sheet::default() },
            Sheet { right: many, ..Sheet::default() },
        ];
        for window in WINDOWS {
            for sheet in &sheets {
                let (left, right) = widths(window, sheet);
                assert!(left + right < window.0 * 0.65, "{window:?}: the game keeps its room");
                let placed = place(window, sheet);
                let pads = sheet.pad.as_ref().map_or(0, Vec::len);
                assert_eq!(placed.len(), sheet.right.len() + sheet.left.len() + sheet.letters.len() + pads);
                for (i, a) in placed.iter().enumerate() {
                    let (x, y, w, h) = a.rect;
                    assert!(y >= 0.0 && y + h <= window.1 + 0.5, "{window:?} {:?}", a);
                    assert!((x >= 0.0 && x + w <= left) || (x >= window.0 - right && x + w <= window.0));
                    for b in &placed[i + 1..] {
                        let (bx, by, bw, bh) = b.rect;
                        assert!(x + w <= bx || bx + bw <= x || y + h <= by || by + bh <= y, "{a:?} {b:?}");
                    }
                }
            }
        }
    }
}
