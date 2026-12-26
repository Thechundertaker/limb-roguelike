//! The last screen of a run: how you died, or how you won and what became of
//! you, your score, the last messages, what your body looked like at the end,
//! and the gear left where you fell.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, screen_height, screen_width};

use super::sidebar::wrap_words;
use super::*;
use crate::body::{Body, BodyRow, Category, Part};
use crate::game::Game;

const TITLE_SIZE: f32 = 72.0;
const TEXT_SIZE: f32 = 24.0;
const LIST_SIZE: f32 = 20.0;
/// Widest line of what became of a winner.
const ENDING_W: f32 = 1000.0;
const LIST_LINE_H: f32 = 22.0;
/// Fixed advance for tree-drawing characters, so the branches line up even
/// though the default font is proportional.
const TREE_CHAR_W: f32 = 9.0;
const TREE_CHARS: &str = "+-`| ";
/// Most lines of gear listed under the body. GUESS.
const MAX_GEAR_LINES: usize = 3;
/// Narrowest window with the last messages beside the body; under it they
/// go above. GUESS.
const TWO_COLUMNS_W: f32 = 1000.0;
/// Room for the last messages above the body in a narrow window.
const STACKED_LOG_H: f32 = 6.0 * LOG_LINE_H;

/// "human arm [upper] 6/6": the part's name, its slot type if it is a limb,
/// and its hit points.
fn part_label(part: &Part) -> String {
    let pos = if part.category() == Category::Limb { format!(" [{}]", part.pos.name()) } else { String::new() };
    format!("{}{} {}/{}", part.name(), pos, part.hp, part.max_hp())
}

/// ", wearing helmet, holding short sword" for a part with gear on it; the
/// helping hands of a grip say "helping hold" instead.
fn gear_note(body: &Body, part: &Part) -> String {
    let mut s = String::new();
    for a in part.worn() {
        s.push_str(&format!(", wearing {}", a.label()));
    }
    for g in body.grips_of(part.id) {
        let verb = if g.hands.first() == Some(&part.id) { "holding" } else { "helping hold" };
        s.push_str(&format!(", {verb} {}", g.gear.label()));
    }
    s
}

/// The body as an ASCII tree, one string per row, using only plain
/// characters so it renders in the default font:
///
/// ```text
/// human head 8/8
/// `- human torso 3/14
///    +- human arm [upper] 6/6
///    |  `- human hand 4/4
///    `- (empty slot)
/// ```
pub fn body_diagram(body: &Body) -> Vec<String> {
    let rows = body.rows();
    let depth = BodyRow::depth;
    // Does the row at `i` (at depth `d`) have a later sibling, i.e. another
    // row at depth `d` before the walk climbs above `d`?
    let has_next_sibling = |i: usize, d: usize| rows[i + 1..].iter().map(depth).take_while(|&e| e >= d).any(|e| e == d);

    let mut out = Vec::with_capacity(rows.len());
    // For each depth, the index of the most recent row at that depth.
    let mut ancestors: Vec<usize> = Vec::new();
    for (i, row) in rows.iter().enumerate() {
        let d = depth(row);
        ancestors.truncate(d);
        ancestors.push(i);

        let mut line = String::new();
        // Depths 1..d-1: a bar where that ancestor still has siblings to come.
        for (k, &a) in ancestors.iter().enumerate().take(d).skip(1) {
            line.push_str(if has_next_sibling(a, k) { "|  " } else { "   " });
        }
        if d > 0 {
            line.push_str(if has_next_sibling(i, d) { "+- " } else { "`- " });
        }
        match row {
            BodyRow::Part { id, .. } => match body.part(*id) {
                Some(p) => {
                    line.push_str(&part_label(p));
                    line.push_str(&gear_note(body, p));
                }
                None => line.push_str("(missing part)"),
            },
            BodyRow::EmptySlot { holder, slot, .. } => line.push_str(&body.empty_slot_label(*holder, *slot)),
        }
        out.push(line);
    }
    out
}

/// Cut `lines` to at most `max` entries, ending with "..." if anything was
/// dropped.
fn fit_lines(mut lines: Vec<String>, max: usize) -> Vec<String> {
    if lines.len() > max {
        lines.truncate(max.saturating_sub(1));
        lines.push("...".to_string());
    }
    lines
}

pub(super) fn draw_centered(text: &str, y: f32, size: f32, color: Color) {
    draw_centered_at(text, screen_width() / 2.0, y, size, color);
}

fn draw_centered_at(text: &str, cx: f32, y: f32, size: f32, color: Color) {
    let w = measure_text(text, None, size as u16, 1.0).width;
    draw_text(text, (cx - w / 2.0).floor(), y, size, color);
}

/// Byte index where a diagram line's tree prefix ends and its label begins.
fn prefix_len(line: &str) -> usize {
    line.find(|c| !TREE_CHARS.contains(c)).unwrap_or(line.len())
}

/// Width of a diagram line as drawn by `draw_tree_line`.
fn tree_line_width(line: &str) -> f32 {
    let split = prefix_len(line);
    split as f32 * TREE_CHAR_W + measure_text(&line[split..], None, LIST_SIZE as u16, 1.0).width
}

/// Draw a diagram line with the tree prefix on a fixed grid.
fn draw_tree_line(line: &str, x: f32, y: f32) {
    let split = prefix_len(line);
    for (i, ch) in line[..split].chars().enumerate() {
        if ch != ' ' {
            draw_text(ch.to_string(), x + i as f32 * TREE_CHAR_W, y, LIST_SIZE, DIM_TEXT);
        }
    }
    let label = &line[split..];
    let color = if label.starts_with('(') { DIM_TEXT } else { TEXT_COLOR };
    draw_text(label, x + split as f32 * TREE_CHAR_W, y, LIST_SIZE, color);
}

/// The run's numbers on one line, the floor reached first.
fn death_stats(floor: u32, score: &str, kills: u32, turns: u64, mulch: u32) -> String {
    format!("Floor {floor}     Score {score}     Kills {kills}     Turns {turns}     Mulch {mulch}")
}

/// How the run ended, from the title down. Returns where the next line goes.
fn draw_outcome(game: &Game) -> f32 {
    let mut y = 90.0;
    let cause = game.cause_of_death.clone().unwrap_or_else(|| "You died.".to_string());
    let Some(ending) = game.won_ending() else {
        draw_centered("YOU DIED", y, TITLE_SIZE, ENEMY_COLOR);
        y += 50.0;
        draw_centered(&cause, y, TEXT_SIZE, TEXT_COLOR);
        return y + 36.0;
    };
    draw_centered("VICTORY", y, TITLE_SIZE, GOOD_COLOR);
    y += 44.0;
    let width = |s: &str| measure_text(s, None, TEXT_SIZE as u16, 1.0).width;
    for line in wrap_words(ending.accepted, (screen_width() - 48.0).min(ENDING_W), width) {
        draw_centered(&line, y, TEXT_SIZE, TEXT_COLOR);
        y += 28.0;
    }
    y + 12.0
}

pub fn draw_last_screen(game: &Game) {
    let (w, h) = (screen_width(), screen_height());
    draw_rectangle(0.0, 0.0, w, h, Color::new(0.0, 0.0, 0.0, 0.98));

    let mut y = draw_outcome(game);
    let stats =
        death_stats(game.depth, &crate::game::fmt_points(game.score), game.kills, game.player_turns, game.mulch);
    draw_centered(&stats, y, TEXT_SIZE, HIGHLIGHT);
    if let Some(code) = game.subject_code() {
        draw_centered(&format!("Subject {code}"), y + 24.0, LIST_SIZE, DIM_TEXT);
    }
    y += 52.0;
    let footer_y = h - 36.0;

    // The last messages: right of the body, or above it in a narrow window.
    let two = w >= TWO_COLUMNS_W;
    let (cx, col_w) = if two { ((w * 0.21).floor(), w * 0.42 - 32.0) } else { ((w / 2.0).floor(), w - 32.0) };
    if two {
        let x = (w * 0.43).floor();
        draw_text("Your last turns", x, y, TEXT_SIZE, ITEM_COLOR);
        super::message_log::draw_last(game, x, y + 14.0, w - x - 24.0, footer_y - 40.0 - y - 14.0);
    } else {
        draw_centered("Your last turns", y, TEXT_SIZE, ITEM_COLOR);
        y += 14.0 + super::message_log::draw_last(game, 16.0, y + 14.0, w - 32.0, STACKED_LOG_H) + 34.0;
    }

    let body = &game.player().body;
    let (title, lines, tree) = if !body.parts.is_empty() {
        ("Your body at the end", body_diagram(body), true)
    } else {
        let left: Vec<String> = game.items_at(game.player().pos).into_iter().map(part_label).collect();
        let lines = if left.is_empty() { vec!["(nothing)".to_string()] } else { left };
        ("What was left of you", lines, false)
    };
    draw_centered_at(title, cx, y, TEXT_SIZE, ITEM_COLOR);
    y += 34.0;

    // Gear left on your tile, wrapped under the list. A winner left nothing.
    let left = game.gear_at(game.player().pos).into_iter().filter(|_| game.won_ending().is_none());
    let labels: Vec<String> = left.map(|g| g.label()).collect();
    let gear_lines = if labels.is_empty() {
        Vec::new()
    } else {
        fit_lines(wrap_labels(&labels, (col_w - 48.0).min(900.0)), MAX_GEAR_LINES)
    };
    let gear_h = if gear_lines.is_empty() { 0.0 } else { 34.0 + 8.0 + gear_lines.len() as f32 * LIST_LINE_H };

    // List baselines run from `y` down to at most `last_y`, clear of the
    // footer and the gear list.
    let last_y = footer_y - 40.0 - gear_h;
    let max_lines = ((last_y - y) / LIST_LINE_H).floor().max(0.0) as usize + 1;
    let lines = fit_lines(lines, max_lines);
    let block_w = lines
        .iter()
        .map(|l| if tree { tree_line_width(l) } else { measure_text(l, None, LIST_SIZE as u16, 1.0).width })
        .fold(0.0, f32::max);
    let x = (cx - block_w / 2.0).max(16.0);
    for l in &lines {
        if tree {
            draw_tree_line(&clip_text(l, cx + col_w / 2.0 - x, LIST_SIZE), x, y);
        } else {
            draw_text(clip_text(l, cx + col_w / 2.0 - x, LIST_SIZE), x, y, LIST_SIZE, TEXT_COLOR);
        }
        y += LIST_LINE_H;
    }

    if !gear_lines.is_empty() {
        y += 8.0;
        draw_centered_at("Gear left where you fell", cx, y, TEXT_SIZE, GEAR_COLOR);
        y += 34.0;
        for l in &gear_lines {
            draw_centered_at(l, cx, y, LIST_SIZE, TEXT_COLOR);
            y += LIST_LINE_H;
        }
    }

    draw_centered(
        "R: new run    I: look back at this run    L: all messages    Esc: menu",
        footer_y,
        TEXT_SIZE,
        DIM_TEXT,
    );
}

/// Join labels with ", " into lines at most `width` px wide at the list
/// font size.
fn wrap_labels(labels: &[String], width: f32) -> Vec<String> {
    let fits = |s: &str| measure_text(s, None, LIST_SIZE as u16, 1.0).width <= width;
    let mut lines = Vec::new();
    let mut cur = String::new();
    for (i, label) in labels.iter().enumerate() {
        let piece = if i + 1 < labels.len() { format!("{label},") } else { label.clone() };
        let candidate = if cur.is_empty() { piece.clone() } else { format!("{cur} {piece}") };
        if cur.is_empty() || fits(&candidate) {
            cur = candidate;
        } else {
            lines.push(std::mem::replace(&mut cur, piece));
        }
    }
    if !cur.is_empty() {
        lines.push(cur);
    }
    lines
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{human, IdGen};

    #[test]
    fn stats_start_with_the_floor_reached() {
        assert_eq!(death_stats(3, "12.5", 7, 240, 31), "Floor 3     Score 12.5     Kills 7     Turns 240     Mulch 31");
    }

    #[test]
    fn diagram_of_a_whole_human() {
        let mut ids = IdGen::default();
        let body = human(&mut ids);
        let lines = body_diagram(&body);
        assert_eq!(lines.len(), body.rows().len());
        // The head comes first, with the torso it hangs from under it.
        assert_eq!(lines[0], "human head 8/8");
        assert_eq!(lines[1], "`- human torso 14/14");
        assert!(lines.iter().any(|l| l.starts_with("   +- human arm [upper] ")), "{lines:#?}");
        assert!(lines.iter().any(|l| l.contains("- human leg [lower] ")));
        // A hand hangs under an arm that has later siblings.
        assert!(lines.iter().any(|l| l.starts_with("   |  `- human hand ")), "{lines:#?}");
        // The torso's last child closes the branch, and nothing below it
        // keeps the torso's bar.
        let idx = lines.iter().rposition(|l| l.starts_with("   +- ") || l.starts_with("   `- ")).unwrap();
        assert!(lines[idx].starts_with("   `- "), "{lines:#?}");
        assert!(lines[idx + 1..].iter().all(|l| l.starts_with("      ")), "{lines:#?}");
    }

    #[test]
    fn diagram_shows_empty_slots_and_damage() {
        let mut ids = IdGen::default();
        let mut body = human(&mut ids);
        let hand = body.parts.iter().find(|p| p.name() == "human hand").unwrap().id;
        body.sever(hand);
        body.parts[0].hp = 3;
        let lines = body_diagram(&body);
        assert_eq!(lines[1], "`- human torso 3/14");
        assert_eq!(lines.iter().filter(|l| l.contains("human hand")).count(), 1);
        // The slot label names its kind once slots have kinds.
        assert!(lines.iter().any(|l| l.starts_with("   |  `- (empty") && l.ends_with("slot)")), "{lines:#?}");
    }

    #[test]
    fn diagram_shows_held_and_worn_gear() {
        use crate::items::{Gear, GREATSWORD, HELMET};
        let mut ids = IdGen::default();
        let mut body = human(&mut ids);
        let hands = body.hands();
        body.hold(hands[0], Gear::new(ids.next(), &GREATSWORD)).unwrap();
        let head = body.parts.iter().find(|p| p.name() == "human head").unwrap().id;
        body.wear(head, Gear::new(ids.next(), &HELMET)).unwrap();
        let lines = body_diagram(&body);
        assert_eq!(lines[0], "human head 8/8, wearing helmet");
        assert_eq!(
            lines.iter().filter(|l| l.contains("human hand") && l.ends_with(", holding greatsword")).count(),
            1,
            "{lines:#?}"
        );
        assert_eq!(lines.iter().filter(|l| l.ends_with(", helping hold greatsword")).count(), 1, "{lines:#?}");
    }

    #[test]
    fn diagram_of_empty_body_is_empty() {
        assert!(body_diagram(&Body::default()).is_empty());
    }

    #[test]
    fn fit_lines_adds_ellipsis() {
        let lines: Vec<String> = (0..10).map(|i| i.to_string()).collect();
        assert_eq!(fit_lines(lines.clone(), 4), vec!["0", "1", "2", "..."]);
        assert_eq!(fit_lines(lines, 10).len(), 10);
    }
}
