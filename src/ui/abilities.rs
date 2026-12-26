//! The abilities screen (B on the map, build handoff section 1, O1): every
//! active rule on your body with its key, part, mode and whether it is
//! ready. Up / Down picks a row, Left / Right or Space cycles its mode
//! (Off, Auto, Key), a digit 1-9 binds that key to the row (taking it from
//! any other row), Esc or B closes. Changing settings takes no time.

use macroquad::prelude::*;

use super::scale::{draw_text, mouse_position, screen_height, screen_width};

use super::*;
use crate::game::{AbilityMode, AbilityRow, Game};
use crate::input::{is_key_pressed, is_mouse_button_pressed};

const W: f32 = 820.0;
const ROW_H: f32 = 24.0;
const TEXT_SIZE: f32 = 20.0;
const PAD: f32 = 18.0;
/// Most rows shown at once. GUESS: no body has more active rules.
const MAX_ROWS: usize = 16;
/// Columns, from the panel's left edge.
const COL_NAME: f32 = 58.0;
const COL_PART: f32 = 250.0;
const COL_MODE: f32 = 460.0;
const COL_STATUS: f32 = 560.0;

/// One frame's keys and clicks, for `step`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct AbilityInput {
    /// Esc or B.
    pub close: bool,
    pub up: bool,
    pub down: bool,
    /// Left: cycle the mode backwards.
    pub back: bool,
    /// Right or Space: cycle the mode forwards.
    pub forward: bool,
    /// Top-row digit pressed, 1-9.
    pub digit: Option<u8>,
    /// Row under the mouse, if the mouse moved this frame.
    pub hover: Option<usize>,
    /// Row left-clicked this frame: picks it and cycles its mode.
    pub click: Option<usize>,
}

/// What a frame of input asks for.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum AbilityEvent {
    Stay,
    Close,
    /// Cycle row `.0`'s mode, backwards if `.1`.
    Cycle(usize, bool),
    /// Bind row `.0` to digit `.1`.
    Bind(usize, u8),
}

/// What the screen does with a frame's input, moving `highlight` among
/// `n` rows. Close wins over everything.
pub fn step(input: AbilityInput, highlight: &mut usize, n: usize) -> AbilityEvent {
    if input.close {
        return AbilityEvent::Close;
    }
    if n == 0 {
        return AbilityEvent::Stay;
    }
    *highlight = (*highlight).min(n - 1);
    if let Some(c) = input.click.filter(|&c| c < n) {
        *highlight = c;
        return AbilityEvent::Cycle(c, false);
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
    if let Some(d) = input.digit.filter(|d| (1..=9).contains(d)) {
        return AbilityEvent::Bind(*highlight, d);
    }
    if input.back || input.forward {
        return AbilityEvent::Cycle(*highlight, input.back);
    }
    AbilityEvent::Stay
}

/// "Key 3", "Auto", "Off" for the mode column.
fn mode_text(mode: AbilityMode) -> String {
    match mode {
        AbilityMode::Off => "Off".to_string(),
        AbilityMode::Auto => "Auto".to_string(),
        AbilityMode::Key(d) => format!("Key {d}"),
    }
}

/// The key column: the digit, "A" for Automatic, "-" for Off.
fn key_text(mode: AbilityMode) -> String {
    match mode {
        AbilityMode::Off => "-".to_string(),
        AbilityMode::Auto => "A".to_string(),
        AbilityMode::Key(d) => d.to_string(),
    }
}

/// The ability's name on the screen: a natural shot names its verb.
pub fn row_name(game: &Game, row: &AbilityRow) -> String {
    if game.player().body.part(row.part).is_some_and(|p| !p.is_readable()) {
        return game.ability_name(row);
    }
    let verb = game.player().body.part(row.part).and_then(|p| p.def.ranged.as_ref()).map(|r| r.verb);
    match verb {
        Some(v) if row.kind == crate::game::AbilityKind::Ranged => format!("{} ({v})", row.kind.name()),
        _ => row.kind.name().to_string(),
    }
}

/// "ready", "ready in 3", or why it can't be used now, and whether it can.
pub fn status_text(game: &Game, row: &AbilityRow) -> (String, bool) {
    if let Some(why) = game.ability_blocked(row) {
        return (why, false);
    }
    match game.ability_wait(row) {
        Some(w) if w > 0 => (format!("ready in {w}"), false),
        _ => ("ready".to_string(), true),
    }
}

/// Screen positions shared by input and drawing.
struct Geom {
    x: f32,
    y: f32,
    h: f32,
    rows_y: f32,
    rows: usize,
}

impl Geom {
    fn new(n: usize) -> Geom {
        let rows = n.clamp(1, MAX_ROWS);
        // Title, subtitle, header, rows, note, help.
        let h = PAD + ROW_H * 3.0 + rows as f32 * ROW_H + ROW_H * 0.5 + ROW_H * 2.0 + PAD;
        let x = ((screen_width() - W) / 2.0).floor().max(4.0);
        let y = ((screen_height() - h) / 2.0).floor().max(4.0);
        Geom { x, y, h, rows_y: y + PAD + ROW_H * 3.0, rows }
    }

    fn row_under_mouse(&self) -> Option<usize> {
        (0..self.rows).find(|&i| mouse_in(self.x + 8.0, self.rows_y + i as f32 * ROW_H, W - 16.0, ROW_H))
    }
}

/// The abilities screen.
pub struct AbilitiesScreen {
    highlight: usize,
    /// Mouse position last frame: hovering only moves the highlight when
    /// the mouse moves.
    last_mouse: Option<(f32, f32)>,
    /// What the last change did ("3 now uses leap."), or why it was
    /// refused.
    note: Option<String>,
}

impl Default for AbilitiesScreen {
    fn default() -> Self {
        Self::new()
    }
}

impl AbilitiesScreen {
    pub fn new() -> AbilitiesScreen {
        AbilitiesScreen { highlight: 0, last_mouse: None, note: None }
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot((self.highlight, &self.note))
    }

    /// Handle a frame of input; false once the screen closes. Changes
    /// settings on `game` directly: free, no turn passes.
    pub fn update(&mut self, game: &mut Game) -> bool {
        let rows = game.ability_rows();
        let g = Geom::new(rows.len());
        let mouse = mouse_position();
        let moved = self.last_mouse.is_some_and(|m| m != mouse);
        self.last_mouse = Some(mouse);
        let under = g.row_under_mouse().filter(|&r| r < rows.len());
        let input = AbilityInput {
            close: is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::B),
            up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::Kp8),
            down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::Kp2),
            back: is_key_pressed(KeyCode::Left) || is_key_pressed(KeyCode::Kp4),
            forward: any_pressed(&[KeyCode::Right, KeyCode::Kp6, KeyCode::Space, KeyCode::Enter, KeyCode::KpEnter]),
            digit: digit_pressed().map(|d| d as u8 + 1),
            hover: under.filter(|_| moved),
            click: under.filter(|_| is_mouse_button_pressed(MouseButton::Left)),
        };
        match step(input, &mut self.highlight, rows.len()) {
            AbilityEvent::Close => return false,
            AbilityEvent::Stay => {}
            AbilityEvent::Cycle(i, back) => {
                let r = rows[i];
                game.cycle_ability_mode(r.part_name, r.kind, back);
                let now = game.ability_mode_of(r.part_name, r.kind);
                self.note = Some(format!("{} ({}): {}.", row_name(game, &r), r.label, mode_text(now)));
            }
            AbilityEvent::Bind(i, d) => {
                let r = rows[i];
                let old = rows
                    .iter()
                    .find(|o| o.mode == AbilityMode::Key(d) && !(o.part_name == r.part_name && o.kind == r.kind));
                self.note = Some(if game.set_ability_mode(r.part_name, r.kind, AbilityMode::Key(d)) {
                    match old {
                        Some(o) => format!("{d} now uses {}. {} lost its key.", row_name(game, &r), row_name(game, o)),
                        None => format!("{d} now uses {}.", row_name(game, &r)),
                    }
                } else {
                    format!("{} can only be Off or Auto.", row_name(game, &r))
                });
            }
        }
        true
    }

    pub fn draw(&self, game: &Game) {
        let rows = game.ability_rows();
        let g = Geom::new(rows.len());
        let tx = g.x + PAD;
        let base = |top: f32| top + ROW_H * 0.75;
        let text = |s: &str, x: f32, top: f32, c: Color| draw_text(s, x, base(top), TEXT_SIZE, c);
        panel(g.x, g.y, W, g.h);
        draw_text("Abilities", tx, g.y + PAD + 18.0, 24.0, HIGHLIGHT);
        text("Auto: works by itself.  Key: press its digit on the map.  Off: never.", tx, g.y + PAD + ROW_H, DIM_TEXT);
        let head = g.rows_y - ROW_H;
        text("key", tx, head, DIM_TEXT);
        text("ability", g.x + COL_NAME, head, DIM_TEXT);
        text("part", g.x + COL_PART, head, DIM_TEXT);
        text("mode", g.x + COL_MODE, head, DIM_TEXT);
        text("status", g.x + COL_STATUS, head, DIM_TEXT);

        if rows.is_empty() {
            text("Your body has no active rules. Graft parts that do (Tab).", tx, g.rows_y, DIM_TEXT);
        }
        for (i, r) in rows.iter().take(g.rows).enumerate() {
            let top = g.rows_y + i as f32 * ROW_H;
            if i == self.highlight {
                draw_rectangle(g.x + 8.0, top, W - 16.0, ROW_H, SELECT_BG);
            }
            let (status, ready) = status_text(game, r);
            let off = r.mode == AbilityMode::Off;
            let name_color = if off || !ready {
                DIM_TEXT
            } else if i == self.highlight {
                HIGHLIGHT
            } else {
                TEXT_COLOR
            };
            let mode_color = match r.mode {
                AbilityMode::Off => DIM_TEXT,
                AbilityMode::Auto => GOOD_COLOR,
                AbilityMode::Key(_) => HIGHLIGHT,
            };
            text(&key_text(r.mode), tx + 6.0, top, mode_color);
            text(
                &clip_text(&row_name(game, r), COL_PART - COL_NAME - 10.0, TEXT_SIZE),
                g.x + COL_NAME,
                top,
                name_color,
            );
            text(&clip_text(r.label, COL_MODE - COL_PART - 10.0, TEXT_SIZE), g.x + COL_PART, top, name_color);
            text(&mode_text(r.mode), g.x + COL_MODE, top, mode_color);
            let status_color = if ready { GOOD_COLOR } else { DIM_TEXT };
            text(&clip_text(&status, W - COL_STATUS - PAD, TEXT_SIZE), g.x + COL_STATUS, top, status_color);
        }
        if rows.len() > g.rows {
            text(&format!("... {} more", rows.len() - g.rows), tx, g.rows_y + g.rows as f32 * ROW_H, DIM_TEXT);
        }
        let note_top = g.y + g.h - PAD - ROW_H * 2.0;
        if let Some(note) = &self.note {
            text(&clip_text(note, W - 2.0 * PAD, TEXT_SIZE), tx, note_top, TEXT_COLOR);
        }
        draw_text(
            "Up/Down: pick   Left/Right/Space: mode   1-9: bind key   Esc/B: close   (no turn)",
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

    fn run(input: AbilityInput, start: usize) -> (AbilityEvent, usize) {
        let mut h = start;
        let e = step(input, &mut h, 3);
        (e, h)
    }

    #[test]
    fn arrows_move_and_wrap() {
        assert_eq!(run(AbilityInput { up: true, ..Default::default() }, 0), (AbilityEvent::Stay, 2));
        assert_eq!(run(AbilityInput { down: true, ..Default::default() }, 2), (AbilityEvent::Stay, 0));
    }

    #[test]
    fn digits_bind_the_highlighted_row() {
        assert_eq!(run(AbilityInput { digit: Some(4), ..Default::default() }, 1), (AbilityEvent::Bind(1, 4), 1));
        assert_eq!(run(AbilityInput { digit: Some(0), ..Default::default() }, 1), (AbilityEvent::Stay, 1));
    }

    #[test]
    fn left_right_and_click_cycle() {
        assert_eq!(run(AbilityInput { back: true, ..Default::default() }, 2), (AbilityEvent::Cycle(2, true), 2));
        assert_eq!(run(AbilityInput { forward: true, ..Default::default() }, 0), (AbilityEvent::Cycle(0, false), 0));
        assert_eq!(run(AbilityInput { click: Some(1), ..Default::default() }, 0), (AbilityEvent::Cycle(1, false), 1));
    }

    #[test]
    fn close_wins() {
        let input = AbilityInput { close: true, digit: Some(2), forward: true, ..Default::default() };
        assert_eq!(run(input, 1), (AbilityEvent::Close, 1));
        assert_eq!(step(AbilityInput::default(), &mut 0, 0), AbilityEvent::Stay);
    }
}
