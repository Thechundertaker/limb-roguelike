//! The slot menu (N on a body part in the body screen): pick which type of
//! slot to grow on the part, each with its own mulch price. Rows are keyed
//! 1-4 (head, structural, limb, appendage: `BUYABLE_SLOTS`); extra slots
//! can't be bought. Up / Down or hovering moves the highlight, Enter or a
//! click buys, Esc or N closes. Rows you can't afford are drawn dimmed;
//! picking one still asks the game (which refuses with a message and spends
//! nothing) and leaves the menu open, while a buy you can afford closes it.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::body_screen::turns;
use super::*;
use crate::body::{Body, Category, PartId, BUYABLE_SLOTS};
use crate::game::{Action, Game, GROW_SLOT_COST};
use crate::input::{is_key_pressed, is_mouse_button_pressed};

const W: f32 = 480.0;
const ROW_H: f32 = 24.0;
const TEXT_SIZE: f32 = 20.0;
const PAD: f32 = 18.0;
/// Column of the price, from the panel's left edge.
const COL_PRICE: f32 = 210.0;
/// Column of "need n more", from the panel's left edge.
const COL_NEED: f32 = 320.0;

pub struct SlotMenu {
    pub part: PartId,
    /// Highlighted row (index into `BUYABLE_SLOTS`).
    highlight: usize,
    /// Mouse position last frame: hovering only moves the highlight when
    /// the mouse moves, so it doesn't fight the arrow keys.
    last_mouse: Option<(f32, f32)>,
}

/// One frame's menu keys and clicks, as row indices, for `step` (also
/// `stairs_menu`'s).
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct MenuInput {
    /// Esc (or N in the slot menu).
    pub close: bool,
    pub up: bool,
    pub down: bool,
    /// Enter / numpad Enter: take the highlighted row.
    pub confirm: bool,
    /// Digit key pressed, as 0 for '1'.
    pub digit: Option<usize>,
    /// Row under the mouse, if the mouse moved this frame.
    pub hover: Option<usize>,
    /// Row left-clicked this frame.
    pub click: Option<usize>,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum MenuEvent {
    Stay,
    Close,
    /// Take the row with this index.
    Pick(usize),
}

/// What the menu does with a frame's input, moving `highlight` among `n`
/// rows. Close wins over everything; a digit or click past the last row is
/// ignored.
pub fn step(input: MenuInput, highlight: &mut usize, n: usize) -> MenuEvent {
    if input.close {
        return MenuEvent::Close;
    }
    if n == 0 {
        return MenuEvent::Stay;
    }
    *highlight = (*highlight).min(n - 1);
    if let Some(d) = input.digit.filter(|&d| d < n) {
        *highlight = d;
        return MenuEvent::Pick(d);
    }
    if let Some(c) = input.click.filter(|&c| c < n) {
        *highlight = c;
        return MenuEvent::Pick(c);
    }
    if input.up {
        *highlight = (*highlight + n - 1) % n;
    }
    if input.down {
        *highlight = (*highlight + 1) % n;
    }
    if let Some(h) = input.hover.filter(|&h| h < n) {
        *highlight = h;
    }
    if input.confirm {
        return MenuEvent::Pick(*highlight);
    }
    MenuEvent::Stay
}

/// Each buyable slot type with its price on part `id` (None: can't buy).
fn prices(body: &Body, id: PartId) -> [(Category, Option<u32>); BUYABLE_SLOTS.len()] {
    BUYABLE_SLOTS.map(|k| (k, body.slot_cost(id, k)))
}

/// Screen positions shared by `update` (for clicks) and `draw`.
struct Geom {
    x: f32,
    y: f32,
    h: f32,
    /// Top of the first row.
    rows_y: f32,
}

impl Geom {
    fn new() -> Geom {
        let n = BUYABLE_SLOTS.len() as f32;
        // Title, mulch line, half gap, rows, half gap, help line.
        let h = PAD + ROW_H * 2.0 + ROW_H * 0.5 + n * ROW_H + ROW_H * 0.5 + ROW_H + PAD;
        let x = ((screen_width() - W) / 2.0).floor();
        let y = ((screen_height() - h) / 2.0).floor().max(4.0);
        Geom { x, y, h, rows_y: y + PAD + ROW_H * 2.5 }
    }

    fn row_under_mouse(&self) -> Option<usize> {
        (0..BUYABLE_SLOTS.len()).find(|&i| mouse_in(self.x + 8.0, self.rows_y + i as f32 * ROW_H, W - 16.0, ROW_H))
    }
}

impl SlotMenu {
    pub fn new(part: PartId) -> SlotMenu {
        SlotMenu { part, highlight: 0, last_mouse: None }
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot(self.highlight)
    }

    /// Handle a frame of input: what the body screen should do, and whether
    /// the menu stays open. Nothing else on the screen sees this frame's
    /// input while the menu is open.
    pub fn update(&mut self, game: &Game) -> (ScreenResult, bool) {
        let body = &game.player().body;
        if body.part(self.part).is_none() {
            return (ScreenResult::Stay, false);
        }
        let g = Geom::new();
        let mouse = mouse_position();
        let moved = self.last_mouse.is_some_and(|m| m != mouse);
        self.last_mouse = Some(mouse);
        let under = g.row_under_mouse();
        let input = MenuInput {
            close: is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::N),
            up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
            down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::X),
            confirm: is_key_pressed(KeyCode::Enter) || is_key_pressed(KeyCode::KpEnter),
            digit: digit_pressed(),
            hover: under.filter(|_| moved),
            click: under.filter(|_| is_mouse_button_pressed(MouseButton::Left)),
        };
        match step(input, &mut self.highlight, BUYABLE_SLOTS.len()) {
            MenuEvent::Stay => (ScreenResult::Stay, true),
            MenuEvent::Close => (ScreenResult::Stay, false),
            MenuEvent::Pick(i) => {
                let (kind, cost) = prices(body, self.part)[i];
                let action = ScreenResult::Act(Action::GrowSlot { part: self.part, kind });
                // Something you can't afford is refused with a message;
                // keep the menu open to pick another.
                let keep = cost.is_none_or(|c| c > game.mulch);
                (action, keep)
            }
        }
    }

    pub fn draw(&self, game: &Game) {
        let body = &game.player().body;
        let Some(part) = body.part(self.part) else { return };
        let g = Geom::new();
        let tx = g.x + PAD;
        let base = |top: f32| top + ROW_H * 0.75;
        let text = |s: &str, x: f32, top: f32, color: Color| draw_text(s, x, base(top), TEXT_SIZE, color);
        panel(g.x, g.y, W, g.h);

        let title = clip_text(&format!("Grow a slot on your {}", part.name()), W - 2.0 * PAD, 24.0);
        draw_text(&title, tx, g.y + PAD + 18.0, 24.0, HIGHLIGHT);
        let mulch_top = g.y + PAD + ROW_H * 1.25;
        let x = tx + measure_text("You have ", None, TEXT_SIZE as u16, 1.0).width;
        text("You have ", tx, mulch_top, DIM_TEXT);
        let mulch = format!("{} mulch", game.mulch);
        text(&mulch, x, mulch_top, MULCH_COLOR);
        let x = x + measure_text(&mulch, None, TEXT_SIZE as u16, 1.0).width;
        text(&format!("   each takes {}", turns(GROW_SLOT_COST)), x, mulch_top, DIM_TEXT);

        for (i, (kind, cost)) in prices(body, self.part).into_iter().enumerate() {
            let top = g.rows_y + i as f32 * ROW_H;
            if i == self.highlight {
                draw_rectangle(g.x + 8.0, top, W - 16.0, ROW_H, SELECT_BG);
            }
            let affordable = cost.is_some_and(|c| c <= game.mulch);
            let (name_color, price_color) = match cost {
                Some(_) if affordable => (if i == self.highlight { HIGHLIGHT } else { TEXT_COLOR }, GOOD_COLOR),
                Some(_) => (DIM_TEXT, ENEMY_COLOR),
                None => (DIM_TEXT, DIM_TEXT),
            };
            text(&format!("{})", i + 1), tx, top, name_color);
            text(&format!("{} slot", kind.name()), tx + 36.0, top, name_color);
            let price = match cost {
                Some(c) => format!("{c} mulch"),
                None => "n/a".to_string(),
            };
            text(&price, g.x + COL_PRICE, top, price_color);
            if let Some(c) = cost.filter(|_| !affordable) {
                text(&format!("need {} more", c - game.mulch), g.x + COL_NEED, top, DIM_TEXT);
            }
        }

        draw_text(
            "1-4 / click: buy   Up/Down + Enter   Esc/N: close",
            tx,
            base(g.y + g.h - PAD - ROW_H),
            17.0,
            DIM_TEXT,
        );
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn run(input: MenuInput, start: usize) -> (MenuEvent, usize) {
        let mut h = start;
        let e = step(input, &mut h, 4);
        (e, h)
    }

    #[test]
    fn digits_buy_their_row() {
        assert_eq!(run(MenuInput { digit: Some(2), ..Default::default() }, 0), (MenuEvent::Pick(2), 2));
        // Past the last row: ignored.
        assert_eq!(run(MenuInput { digit: Some(4), ..Default::default() }, 1), (MenuEvent::Stay, 1));
    }

    #[test]
    fn arrows_wrap_and_enter_buys_the_highlight() {
        assert_eq!(run(MenuInput { up: true, ..Default::default() }, 0), (MenuEvent::Stay, 3));
        assert_eq!(run(MenuInput { down: true, ..Default::default() }, 3), (MenuEvent::Stay, 0));
        assert_eq!(run(MenuInput { confirm: true, ..Default::default() }, 2), (MenuEvent::Pick(2), 2));
    }

    #[test]
    fn hover_moves_and_click_buys() {
        assert_eq!(run(MenuInput { hover: Some(1), ..Default::default() }, 3), (MenuEvent::Stay, 1));
        assert_eq!(run(MenuInput { click: Some(3), hover: Some(3), ..Default::default() }, 0), (MenuEvent::Pick(3), 3));
    }

    #[test]
    fn close_wins() {
        let input = MenuInput { close: true, digit: Some(0), confirm: true, ..Default::default() };
        assert_eq!(run(input, 1), (MenuEvent::Close, 1));
    }
}
