//! The choice at the stairs (`>` or Enter on open stairs): the two floors
//! they lead to, with what each is like and who lives there, or above a boss
//! floor the two bosses, with what each is and its element. 1 / 2, a
//! click, or Up / Down and Enter goes down; Esc stays, at no cost. What is
//! not shown: special rooms, loot and how hard it is.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::slot_menu::{step, MenuEvent, MenuInput};
use super::*;
use crate::game::boss_floor::Boss;
use crate::game::capitalised;
use crate::game::{Action, Game, Way};
use crate::theme::Theme;

const W: f32 = 610.0;
const LINE_H: f32 = 24.0;
/// An option: two lines of text and a little air.
const ROW_H: f32 = LINE_H * 2.0 + 10.0;
const TEXT_SIZE: f32 = 20.0;
const PAD: f32 = 18.0;
/// Column of what a floor or a boss is like, from the panel's left edge.
const COL_TEXT: f32 = 200.0;
const H: f32 = PAD + LINE_H * 1.5 + 2.0 * ROW_H + LINE_H * 1.25 + PAD;

/// One way down: its name, and two lines on what it is.
struct Row {
    way: Way,
    name: String,
    lines: [(String, Color); 2],
}

impl Row {
    fn floor(theme: Theme) -> Row {
        let lines = [(theme.looks().to_string(), TEXT_COLOR), (theme.dwellers().to_string(), DIM_TEXT)];
        Row { way: Way::Floor(theme), name: theme.name().to_string(), lines }
    }

    fn boss(which: usize, boss: &Boss) -> Row {
        let element = match boss.element {
            Some(e) => (capitalised(e.name()), element_color(e)),
            None => ("No element".to_string(), DIM_TEXT),
        };
        let lines = [(capitalised(boss.type_name), TEXT_COLOR), element];
        Row { way: Way::Boss(which), name: boss.given.to_string(), lines }
    }
}

pub struct StairsMenu {
    title: &'static str,
    rows: Vec<Row>,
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
    /// The menu for the two ways down from where the player stands.
    pub fn new(ways: [Way; 2], game: &Game) -> StairsMenu {
        let bosses = game.bosses_below();
        let row = |way| match (way, &bosses) {
            (Way::Floor(theme), _) => Some(Row::floor(theme)),
            (Way::Boss(which), Some(two)) => two.get(which).map(|b| Row::boss(which, b)),
            (Way::Boss(_), None) => None,
        };
        let title = if bosses.is_some() { "A boss waits below" } else { "The stairs split" };
        let rows = ways.into_iter().filter_map(row).collect();
        StairsMenu { title, rows, depth: game.depth + 1, highlight: 0, last_mouse: None }
    }

    /// What a frame's input does.
    fn handle(&mut self, input: MenuInput) -> ScreenResult {
        match step(input, &mut self.highlight, self.rows.len()) {
            MenuEvent::Stay => ScreenResult::Stay,
            MenuEvent::Close => ScreenResult::Close,
            MenuEvent::Pick(i) => ScreenResult::Act(Action::DescendTo(self.rows[i].way)),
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
        let under = (0..self.rows.len()).find(|i| mouse_in(x + 8.0, row_top(y, *i), W - 16.0, ROW_H));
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
        draw_text(self.title, tx, y + PAD + 18.0, 24.0, HIGHLIGHT);
        let floor = format!("floor {}", self.depth);
        let width = measure_text(&floor, None, TEXT_SIZE as u16, 1.0).width;
        draw_text(&floor, x + W - PAD - width, y + PAD + 18.0, TEXT_SIZE, DIM_TEXT);
        for (i, row) in self.rows.iter().enumerate() {
            let top = row_top(y, i);
            let chosen = i == self.highlight;
            if chosen {
                draw_rectangle(x + 8.0, top, W - 16.0, ROW_H, SELECT_BG);
            }
            let top = top + 5.0;
            let color = if chosen { HIGHLIGHT } else { TEXT_COLOR };
            text(&format!("{})", i + 1), tx, top, color);
            text(&row.name, tx + 30.0, top, color);
            for (n, (line, color)) in row.lines.iter().enumerate() {
                let line = clip_text(line, W - COL_TEXT - PAD, TEXT_SIZE);
                text(&line, x + COL_TEXT, top + n as f32 * LINE_H, *color);
            }
        }
        let help = "1-2 / click: go down   Up/Down + Enter   Esc: stay here";
        draw_text(help, tx, y + H - PAD, 17.0, DIM_TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn picked(menu: &mut StairsMenu, input: MenuInput) -> Option<Way> {
        match menu.handle(input) {
            ScreenResult::Act(Action::DescendTo(way)) => Some(way),
            _ => None,
        }
    }

    #[test]
    fn each_row_goes_its_way_and_esc_stays() {
        let mut g = Game::new(1);
        // Above a floor to choose by its look, and above a boss floor.
        for depth in [3, 4] {
            g.depth = depth;
            let two = g.ways_below().expect("a choice");
            let goes = |input| picked(&mut StairsMenu::new(two, &g), input);
            assert_eq!(goes(MenuInput { digit: Some(0), ..Default::default() }), Some(two[0]));
            assert_eq!(goes(MenuInput { digit: Some(1), ..Default::default() }), Some(two[1]));
            assert_eq!(goes(MenuInput { digit: Some(2), ..Default::default() }), None);
            assert_eq!(goes(MenuInput { click: Some(1), ..Default::default() }), Some(two[1]));
            assert_eq!(goes(MenuInput { down: true, confirm: true, ..Default::default() }), Some(two[1]));
            let close = MenuInput { close: true, ..Default::default() };
            assert!(matches!(StairsMenu::new(two, &g).handle(close), ScreenResult::Close));
        }
    }

    /// Chig: you see the boss's name, its element and its species.
    #[test]
    fn a_boss_row_tells_its_name_what_it_is_and_its_element() {
        for seed in 0..40 {
            let mut g = Game::new(seed);
            g.depth = 4;
            let menu = StairsMenu::new(g.ways_below().expect("a choice"), &g);
            for (row, boss) in menu.rows.iter().zip(g.bosses_below().expect("two bosses")) {
                assert_eq!(row.name, boss.given);
                assert_eq!(row.lines[0].0.to_lowercase(), boss.type_name.to_lowercase());
                let element = boss.element.map_or("no element", |e| e.name());
                assert_eq!(row.lines[1].0.to_lowercase(), element);
            }
        }
    }
}
