//! The Wu Xing (feng shui) chart drawn in ASCII, for the right of the main
//! menu: the five elements on a pentagon, the generative cycle (feeds) as
//! grey arrows round the outside and the destructive cycle (beats) as a
//! blue star inside, like the picture Chig gave
//! (handoff/notes/elements/wuxing-chart.png). The arrows are worked out
//! from `Element::feeds` and `Element::beats`, so the drawing follows the
//! rules.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text};

use super::*;
use crate::element::Element;

/// Grid size in characters.
pub const COLS: usize = 56;
pub const ROWS: usize = 24;

/// What a grid cell is drawn as.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Ink {
    Blank,
    /// A node's name.
    Node(Element),
    /// The generative cycle (grey).
    Feeds,
    /// The destructive cycle (blue).
    Beats,
    /// The "WU XING" label in the middle.
    Title,
}

pub type Grid = Vec<Vec<(char, Ink)>>;

/// Blue of the destructive-cycle star.
const BEATS_COLOR: Color = Color::new(0.35, 0.5, 1.0, 1.0);
/// Grey of the generative-cycle arrows.
const FEEDS_COLOR: Color = Color::new(0.6, 0.6, 0.6, 1.0);

/// Centre of each element on the pentagon, in grid cells: Wood at the top,
/// then clockwise Fire, Earth, Metal, Water, as in the picture.
fn node_pos(e: Element) -> (i32, i32) {
    match e {
        Element::Wood => (28, 1),
        Element::Fire => (52, 9),
        Element::Earth => (42, 22),
        Element::Metal => (14, 22),
        Element::Water => (4, 9),
        Element::Lightning => (28, 12),
    }
}

/// The node's label, as drawn: "[WOOD]".
fn label(e: Element) -> String {
    format!("[{}]", e.name().to_uppercase())
}

/// The cells a node's label covers: (first column, row, width).
fn node_box(e: Element) -> (i32, i32, i32) {
    let (x, y) = node_pos(e);
    let w = label(e).len() as i32;
    (x - w / 2, y, w)
}

fn in_any_box(x: i32, y: i32) -> bool {
    Element::FIVE.iter().any(|e| {
        let (bx, by, w) = node_box(*e);
        y == by && x >= bx - 1 && x <= bx + w
    })
}

/// The line character for a slant of (dx, dy) cells. Cells are about
/// twice as tall as wide, so a row counts double.
fn line_char(dx: i32, dy: i32) -> char {
    let (ax, ay) = (dx.abs() as f32, (dy.abs() * 2) as f32);
    if ay < ax * 0.2 {
        '-'
    } else if ax < ay * 0.2 {
        '|'
    } else if (dx > 0) == (dy > 0) {
        '\\'
    } else {
        '/'
    }
}

/// The arrowhead for a line heading (dx, dy).
fn arrow_char(dx: i32, dy: i32) -> char {
    if (dx.abs() as f32) >= (dy.abs() * 2) as f32 {
        if dx > 0 {
            '>'
        } else {
            '<'
        }
    } else if dy > 0 {
        'v'
    } else {
        '^'
    }
}

/// Draw a line from `a` to `b` (node centres), skipping cells under the
/// labels, with an arrowhead on its last free cell before `b`. One cell
/// per row or column (whichever it crosses more of), all in the slant's
/// character, so a shallow slant reads as runs of `/`.
fn line(grid: &mut Grid, a: (i32, i32), b: (i32, i32), ink: Ink) {
    let (dx, dy) = (b.0 - a.0, b.1 - a.1);
    let steps = dx.abs().max(dy.abs()).max(1);
    let c = line_char(dx, dy);
    let mut last = None;
    for i in 0..=steps {
        let t = i as f32 / steps as f32;
        let x = (a.0 as f32 + dx as f32 * t).round() as i32;
        let y = (a.1 as f32 + dy as f32 * t).round() as i32;
        if in_any_box(x, y) || x < 0 || y < 0 || x >= COLS as i32 || y >= ROWS as i32 {
            continue;
        }
        grid[y as usize][x as usize] = (c, ink);
        last = Some((x, y));
    }
    if let Some((x, y)) = last {
        grid[y as usize][x as usize] = (arrow_char(dx, dy), ink);
    }
}

/// The whole chart as a grid of characters.
pub fn grid() -> Grid {
    let mut g = vec![vec![(' ', Ink::Blank); COLS]; ROWS];
    for e in Element::FIVE {
        if let Some(t) = e.beats() {
            line(&mut g, node_pos(e), node_pos(t), Ink::Beats);
        }
    }
    // The outer ring goes on top where the two meet.
    for e in Element::FIVE {
        if let Some(t) = e.feeds() {
            line(&mut g, node_pos(e), node_pos(t), Ink::Feeds);
        }
    }
    let put = |g: &mut Grid, x: i32, y: i32, s: &str, ink: Ink| {
        for (i, ch) in s.chars().enumerate() {
            g[y as usize][x as usize + i] = (ch, ink);
        }
    };
    for e in Element::FIVE {
        let (x, y, _) = node_box(e);
        put(&mut g, x, y, &label(e), Ink::Node(e));
    }
    let title = "WU XING";
    put(&mut g, 28 - title.len() as i32 / 2, 13, title, Ink::Title);
    g
}

/// Pixel size of the drawing (with its legend) at `cell_w` x `cell_h`.
pub fn size(cell_w: f32, cell_h: f32) -> (f32, f32) {
    (COLS as f32 * cell_w, (ROWS + 4) as f32 * cell_h)
}

/// Draw the chart with its top-left at (x, y), each character in a fixed
/// `cell_w` x `cell_h` cell so the lines join up in the proportional font.
pub fn draw(x: f32, y: f32, cell_w: f32, cell_h: f32) {
    let size = (cell_h * 0.9).round();
    for (r, row) in grid().iter().enumerate() {
        for (c, (ch, ink)) in row.iter().enumerate() {
            let color = match ink {
                Ink::Blank => continue,
                Ink::Node(e) => element_color(*e),
                Ink::Feeds => FEEDS_COLOR,
                Ink::Beats => BEATS_COLOR,
                Ink::Title => HIGHLIGHT,
            };
            let s = ch.to_string();
            let w = measure_text(&s, None, size as u16, 1.0).width;
            // Centre each character in its cell.
            let cx = x + c as f32 * cell_w + (cell_w - w) / 2.0;
            draw_text(&s, cx.floor(), y + (r as f32 + 0.8) * cell_h, size, color);
        }
    }
    // Legend.
    let ly = y + (ROWS as f32 + 1.6) * cell_h;
    draw_text("-->  feeds (generative cycle)", x, ly, size, FEEDS_COLOR);
    draw_text("-->  beats (destructive cycle)", x, ly + cell_h, size, BEATS_COLOR);
    draw_text(
        "Lightning: strong against all five, weak to all",
        x,
        ly + cell_h * 2.0,
        size,
        element_color(Element::Lightning),
    );
}

#[cfg(test)]
mod tests {
    use super::*;

    fn text(g: &Grid) -> String {
        g.iter()
            .map(|r| r.iter().map(|(c, _)| *c).collect::<String>().trim_end().to_string())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn every_element_is_labelled_once() {
        let t = text(&grid());
        for e in Element::FIVE {
            assert_eq!(t.matches(&label(e)).count(), 1, "{e:?}\n{t}");
        }
    }

    #[test]
    fn one_arrowhead_per_cycle_link() {
        let g = grid();
        let heads = |ink: Ink| g.iter().flatten().filter(|(c, i)| *i == ink && "<>^v".contains(*c)).count();
        assert_eq!(heads(Ink::Feeds), 5, "\n{}", text(&g));
        assert_eq!(heads(Ink::Beats), 5, "\n{}", text(&g));
    }

    #[test]
    fn print_chart() {
        // `cargo test print_chart -- --nocapture` shows the drawing.
        println!("{}", text(&grid()));
    }
}
