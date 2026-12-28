//! What a picture is drawn on: a small grid of coloured letters.

use macroquad::prelude::Color;

pub const COLS: i32 = 72;
pub const ROWS: i32 = 22;

pub struct Canvas {
    cells: Vec<Option<(char, Color)>>,
}

impl Canvas {
    pub fn new() -> Canvas {
        Canvas { cells: vec![None; (COLS * ROWS) as usize] }
    }

    fn index(x: i32, y: i32) -> Option<usize> {
        let inside = (0..COLS).contains(&x) && (0..ROWS).contains(&y);
        inside.then_some((y * COLS + x) as usize)
    }

    /// Put a letter on a cell. What falls outside is lost.
    pub fn put(&mut self, x: i32, y: i32, ch: char, color: Color) {
        if let Some(i) = Self::index(x, y) {
            self.cells[i] = (ch != ' ').then_some((ch, color));
        }
    }

    pub fn write(&mut self, x: i32, y: i32, text: &str, color: Color) {
        for (i, ch) in text.chars().enumerate() {
            self.put(x + i as i32, y, ch, color);
        }
    }

    #[cfg(test)]
    pub fn at(&self, x: i32, y: i32) -> Option<char> {
        Self::index(x, y).and_then(|i| self.cells[i]).map(|c| c.0)
    }

    /// Change every letter that is there.
    pub fn repaint(&mut self, paint: impl Fn(i32, i32, char, Color) -> (char, Color)) {
        for (i, cell) in self.cells.iter_mut().enumerate() {
            let (x, y) = (i as i32 % COLS, i as i32 / COLS);
            *cell = cell.map(|(ch, color)| paint(x, y, ch, color));
        }
    }

    /// Every letter with its place.
    pub fn cells(&self) -> impl Iterator<Item = (i32, i32, char, Color)> + '_ {
        self.cells
            .iter()
            .enumerate()
            .filter_map(|(i, c)| c.map(|(ch, col)| (i as i32 % COLS, i as i32 / COLS, ch, col)))
    }
}
