//! The message log under the map, and the screen with all of it (L): which
//! turn each message belongs to, damage to the player in red, the same
//! message several times over as one line with a count, and the latest hint
//! on a line of its own.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, screen_height, screen_width};

use super::body_screen::{draw_help, text_at, text_width, wrap_help, MARGIN, ROW_H};
use super::element_ui::{log_spans, wrap_spans};
use super::encyclopedia::TITLE_Y;
use super::prefs::{shows, Show};
use super::*;
use crate::game::Game;
use crate::hints;
use crate::input::{is_key_pressed, mouse_wheel};

const LOG_FONT: f32 = 20.0;
/// Contextual hints: a light blue nothing else in the log uses.
const HINT_COLOR: Color = Color::new(0.55, 0.85, 1.0, 1.0);
/// A status that just landed on you.
const STATUS_COLOR: Color = Color::new(0.95, 0.8, 0.3, 1.0);
/// How much older keyword lines (and element words) fade: they keep their
/// hue at this share of its brightness.
const OLD_LOG_FADE: f32 = 0.7;
/// Turns a hint stays on its own line. GUESS: long enough to be read by
/// someone in a fight.
const HINT_TURNS: u64 = 15;
/// Space between a turn's number and its messages.
const TURN_GAP: f32 = 14.0;
/// Most messages the log screen goes back. GUESS: a long run's worth.
const MAX_HISTORY: usize = 5000;
const WHEEL_ROWS: i64 = 3;
const HELP: &str = "Up/Down PgUp/PgDn Home/End wheel: scroll   Esc or L: close";

/// A message, with how many times in a row it was said.
#[derive(Debug, PartialEq)]
struct Entry<'a> {
    turn: u64,
    text: &'a str,
    count: usize,
}

/// The last `max` messages, oldest first. `hints`: contextual hints are
/// among them; `join`: the same message again only raises the count.
fn entries(game: &Game, max: usize, hints: bool, join: bool) -> Vec<Entry<'_>> {
    let mut out: Vec<Entry> = Vec::new();
    for (i, text) in game.log.iter().enumerate().rev() {
        if !hints && text.starts_with(hints::PREFIX) {
            continue;
        }
        let full = out.len() == max;
        match out.last_mut() {
            Some(e) if join && e.text == text => e.count += 1,
            _ if full => break,
            _ => out.push(Entry { turn: game.log_turn(i), text, count: 1 }),
        }
    }
    out.reverse();
    out
}

/// One drawn row.
struct Row {
    turn: u64,
    /// It starts a message, not runs one on.
    first: bool,
    spans: Vec<(String, Color)>,
}

/// Messages as rows at most `width` px wide, the latest turn's bright.
fn rows(entries: &[Entry], width: f32) -> Vec<Row> {
    let fits = |s: &str| measure_text(s, None, LOG_FONT as u16, 1.0).width <= width;
    let latest = entries.last().map_or(0, |e| e.turn);
    let mut out = Vec::new();
    for e in entries {
        let new = e.turn == latest;
        let mut spans = message_spans(e.text, new);
        if e.count > 1 {
            spans.push((format!(" (x{})", e.count), if new { HIGHLIGHT } else { DIM_TEXT }));
        }
        let whole: String = spans.iter().map(|(s, _)| s.as_str()).collect();
        let wrapped = if fits(&whole) { vec![spans] } else { wrap_spans(&spans, fits) };
        out.extend(wrapped.into_iter().enumerate().map(|(i, spans)| Row { turn: e.turn, first: i == 0, spans }));
    }
    out
}

/// The last `max` rows, starting with a whole message if one starts there.
fn last_rows(rows: &[Row], max: usize) -> &[Row] {
    let from = rows.len().saturating_sub(max);
    let from = (from..rows.len()).find(|i| rows[*i].first).unwrap_or(from);
    &rows[from..]
}

/// A message's coloured pieces: element words in their colours, damage to
/// the player in red.
fn message_spans(msg: &str, new: bool) -> Vec<(String, Color)> {
    let (base, fade) = (log_color(msg, new), if new { 1.0 } else { OLD_LOG_FADE });
    let Some((from, to)) = own_damage(msg) else { return log_spans(msg, base, fade) };
    let red = Color::new(ENEMY_COLOR.r * fade, ENEMY_COLOR.g * fade, ENEMY_COLOR.b * fade, 1.0);
    let mut out = log_spans(&msg[..from], base, fade);
    out.push((msg[from..to].to_string(), red));
    out.extend(log_spans(&msg[to..], base, fade));
    out
}

/// Where a message says how much damage the player took: the "2 metal" of
/// "The snake bites your arm with its jaws for 2 metal (80%).", or the "1"
/// of "Poison eats at your hand (1)."
fn own_damage(msg: &str) -> Option<(usize, usize)> {
    let yours = msg.find(" your ")?;
    if msg.starts_with("You ") || msg.contains("mends") {
        return None;
    }
    let digits = |at: usize| msg[at..].bytes().take_while(u8::is_ascii_digit).count();
    if let Some(at) = msg[yours..].find(" for ").map(|i| yours + i + 5) {
        let n = digits(at);
        if n > 0 {
            // With its element's word, if it has one.
            let rest = &msg[at + n..];
            let word = rest.strip_prefix(' ').map_or(0, |w| w.bytes().take_while(u8::is_ascii_lowercase).count());
            let element = word > 0 && crate::element::Element::ALL.iter().any(|e| rest[1..=word] == *e.name());
            return Some((at, at + n + if element { word + 1 } else { 0 }));
        }
    }
    let at = msg[yours..].find('(').map(|i| yours + i + 1)?;
    let n = digits(at);
    (n > 0 && msg[at + n..].starts_with(')')).then_some((at, at + n))
}

fn log_color(msg: &str, new: bool) -> Color {
    // t3ai: a tier 3 head-shot warning reads in the warning colour.
    // Creature batch 4: the first tier 3 mind of a run reads as a warning.
    // A contextual hint stays bright, whatever words are in it.
    if msg.starts_with(hints::PREFIX) {
        return HINT_COLOR;
    }
    let base = if msg.contains("You die") || msg.contains("takes aim at your head") || msg == crate::game::T3_NOTICE {
        ENEMY_COLOR
    } else if msg.contains("severed") {
        HIGHLIGHT
    } else if msg.contains("dies.") || msg.contains("fully accepted") {
        GOOD_COLOR
    } else if msg.contains("mulch") {
        MULCH_COLOR
    } else if msg.starts_with("You are ") && msg.contains(" turn") {
        STATUS_COLOR
    } else if new {
        TEXT_COLOR
    } else {
        return DIM_TEXT;
    };
    if new {
        base
    } else {
        // Older keyword lines keep their hue but fade.
        Color::new(base.r * OLD_LOG_FADE, base.g * OLD_LOG_FADE, base.b * OLD_LOG_FADE, 1.0)
    }
}

/// Width of the turn numbers' column; none when they are hidden.
fn turn_column(game: &Game) -> f32 {
    if !shows(Show::TurnMarks) {
        return 0.0;
    }
    measure_text(format!("Turn {}", game.player_turns), None, LOG_FONT as u16, 1.0).width + TURN_GAP
}

/// Draw `rows` from `x`, `top` down, the turn's number beside its first
/// one. Turn 0 (what an older save kept) has no number.
fn draw_rows(game: &Game, rows: &[Row], x: f32, top: f32, column: f32) {
    let mut last = None;
    for (i, row) in rows.iter().enumerate() {
        let y = top + (i as f32 + 1.0) * LOG_LINE_H - 4.0;
        if column > 0.0 && last != Some(row.turn) && row.turn > 0 {
            let color = if row.turn >= game.player_turns { HIGHLIGHT } else { Color::new(0.4, 0.4, 0.45, 1.0) };
            draw_text(format!("Turn {}", row.turn), x, y, LOG_FONT, color);
        }
        last = Some(row.turn);
        let mut x = x + column;
        for (text, color) in &row.spans {
            x += super::keywords::draw_kw(text, x, y, LOG_FONT, *color);
        }
    }
}

/// The latest hint, while it is new enough for its own line.
fn current_hint(game: &Game) -> Option<&str> {
    let (i, text) =
        game.log.iter().enumerate().rev().take(200).find_map(|(i, l)| Some((i, l.strip_prefix(hints::PREFIX)?)))?;
    (game.player_turns < game.log_turn(i) + HINT_TURNS).then_some(text)
}

/// The message log along the bottom of the window, newest line last; as
/// many lines as fit its (resizable) height.
pub fn draw_log(game: &Game, lay: &Layout, border_hot: bool) {
    let top = lay.log_y;
    draw_rectangle(0.0, top, lay.screen_w, lay.screen_h - top, BLACK);
    // The draggable border along its top.
    if border_hot {
        draw_rectangle(0.0, top - 1.0, lay.screen_w, 3.0, HIGHLIGHT);
    } else {
        draw_line(0.0, top + 0.5, lay.screen_w, top + 0.5, 1.0, BORDER_FAINT);
    }
    let mut max = lay.log_lines();
    let own_line = shows(Show::HintLine);
    if let Some(hint) = current_hint(game).filter(|_| own_line && max > 1) {
        max -= 1;
        let y = top + 8.0 + max as f32 * LOG_LINE_H + 4.0;
        draw_line(0.0, y, lay.screen_w, y, 1.0, BORDER_FAINT);
        let hint = clip_text(&format!("{}{hint}", hints::PREFIX), lay.screen_w - 16.0, LOG_FONT);
        super::keywords::draw_kw(&hint, 8.0, y + LOG_LINE_H - 3.0, LOG_FONT, HINT_COLOR);
    }
    let column = turn_column(game);
    let entries = entries(game, max, !own_line, shows(Show::Repeats));
    let rows = rows(&entries, lay.screen_w - 16.0 - column);
    draw_rows(game, last_rows(&rows, max), 8.0, top + 8.0, column);
}

/// The last messages of a finished run in a box `w` px wide and at most
/// `h` high; returns the height used.
pub fn draw_last(game: &Game, x: f32, y: f32, w: f32, h: f32) -> f32 {
    let max = (h / LOG_LINE_H).floor().max(0.0) as usize;
    let column = turn_column(game);
    let rows = rows(&entries(game, max, false, true), w - column);
    let rows = last_rows(&rows, max);
    draw_rows(game, rows, x, y, column);
    rows.len() as f32 * LOG_LINE_H
}

/// Every message of the run. It only looks: no game time passes.
pub struct LogScreen {
    rows: Vec<Row>,
    /// The window width `rows` were wrapped for.
    width: f32,
    /// Rows scrolled up from the end.
    up: usize,
}

impl LogScreen {
    pub fn new(game: &Game) -> LogScreen {
        let mut screen = LogScreen { rows: Vec::new(), width: 0.0, up: 0 };
        screen.wrap(game);
        screen
    }

    fn wrap(&mut self, game: &Game) {
        if self.width != screen_width() {
            self.width = screen_width();
            self.rows = rows(
                &entries(game, MAX_HISTORY, true, shows(Show::Repeats)),
                self.width - 2.0 * MARGIN - turn_column(game),
            );
        }
    }

    fn visible() -> usize {
        let help = wrap_help(HELP).len() as f32 * ROW_H;
        ((screen_height() - TITLE_Y - 24.0 - help) / LOG_LINE_H).floor().max(1.0) as usize
    }

    /// Read this frame's input. Returns false when the screen should close.
    pub fn update(&mut self, game: &Game) -> bool {
        if any_pressed(&[KeyCode::Escape, KeyCode::L]) {
            return false;
        }
        self.wrap(game);
        let page = Self::visible() as i64;
        let mut by = mouse_wheel().1.signum() as i64 * i64::from(mouse_wheel().1 != 0.0) * WHEEL_ROWS;
        for (keys, n) in [
            (&[KeyCode::Up, KeyCode::W][..], 1),
            (&[KeyCode::Down, KeyCode::X], -1),
            (&[KeyCode::PageUp], page),
            (&[KeyCode::PageDown], -page),
            (&[KeyCode::Home], self.rows.len() as i64),
            (&[KeyCode::End], -(self.rows.len() as i64)),
        ] {
            if keys.iter().any(|k| is_key_pressed(*k) || crate::key_repeat(*k)) {
                by += n;
            }
        }
        let most = self.rows.len().saturating_sub(Self::visible());
        self.up = (self.up as i64 + by).clamp(0, most as i64) as usize;
        true
    }

    pub fn draw(&self, game: &Game) {
        let (w, h) = (screen_width(), screen_height());
        draw_rectangle(0.0, 0.0, w, h, BLACK);
        panel(0.0, 0.0, w, h);
        text_at("Messages", MARGIN, TITLE_Y, HIGHLIGHT);
        let visible = Self::visible();
        let end = self.rows.len() - self.up.min(self.rows.len());
        let start = end.saturating_sub(visible);
        draw_rows(game, &self.rows[start..end], MARGIN, TITLE_Y + 8.0, turn_column(game));
        if self.rows.len() > visible {
            let place = format!("{}-{} of {} lines", start + 1, end, self.rows.len());
            text_at(&place, w - MARGIN - text_width(&place), TITLE_Y, DIM_TEXT);
        }
        draw_help(HELP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Action;
    use crate::test_util::bare_arena;

    fn red(msg: &str) -> Option<&str> {
        own_damage(msg).map(|(a, b)| &msg[a..b])
    }

    #[test]
    fn damage_to_you_is_picked_out() {
        assert_eq!(red("The metal snake bites your human arm with its jaws for 2 metal (80%)."), Some("2 metal"));
        assert_eq!(
            red("The ape punches your human head with its ape hand for 3, +1 to your human torso (70%)."),
            Some("3")
        );
        assert_eq!(red("Poison eats at your human hand (1)."), Some("1"));
        // Yours to deal, a miss, or good news.
        assert_eq!(red("You punch the ape's arm with your human hand for 3 (70%)."), None);
        assert_eq!(red("The ape punches at your human head with its ape hand and misses (70%)."), None);
        assert_eq!(red("Flourishing mends your human arm (2)."), None);
        assert_eq!(red("The ape waits."), None);
    }

    #[test]
    fn repeats_are_joined_and_hints_left_out() {
        let mut g = bare_arena(1, (3, 4));
        g.log.clear();
        for text in ["a", "b", "b", "Hint: look", "b", "c"] {
            g.message(text.to_string());
        }
        let short = |max, hints, join| {
            entries(&g, max, hints, join).iter().map(|e| format!("{}{}", e.text, e.count)).collect::<Vec<_>>()
        };
        assert_eq!(short(9, false, true), ["a1", "b3", "c1"]);
        assert_eq!(short(2, false, true), ["b3", "c1"]);
        assert_eq!(short(3, true, true), ["Hint: look1", "b1", "c1"]);
        assert_eq!(short(3, false, false), ["b1", "b1", "c1"]);
    }

    #[test]
    fn lines_know_their_turn() {
        let mut g = bare_arena(1, (3, 4));
        let id = crate::test_util::spawn(&mut g, crate::game::Species::Ape, (4, 4));
        let _ = id;
        let from = g.log.len();
        assert!(g.player_act(Action::Move(1, 0)));
        assert!(g.log.len() > from, "the blow is logged");
        assert_eq!(g.player_turns, 1);
        // The player's blow comes before the turn is counted, but is on it.
        assert!((from..g.log.len()).all(|i| g.log_turn(i) == 1), "{:?}", g.log_turns);
        // What is refused costs no turn, and is said on the last one.
        let from = g.log.len();
        assert!(!g.player_act(Action::Reload));
        assert!(g.log.len() > from);
        assert_eq!(g.log_turn(from), 1);
        // A log with lines of unknown turns (an older save) still lines up.
        g.log_turns.clear();
        g.message("new".to_string());
        assert_eq!((g.log_turn(0), g.log_turn(g.log.len() - 1)), (0, 1));
    }

    #[test]
    fn a_hint_has_its_line_for_a_while() {
        let mut g = bare_arena(1, (3, 4));
        assert_eq!(current_hint(&g), None);
        g.message("Hint: look".to_string());
        g.message("something else".to_string());
        assert_eq!(current_hint(&g), Some("look"));
        g.player_turns += HINT_TURNS;
        assert_eq!(current_hint(&g), None);
    }
}
