//! The swap comparison, drawn over the body screen. Swapping an occupied
//! body part for a loose one no longer happens at once: this shows the
//! current part and the incoming one side by side (the incoming part's
//! stats as they would be on your body after the swap), with what would
//! fall off and whether the swap would be refused. Enter / Y or the
//! Confirm button swaps; Esc / N or the Cancel button goes back. Grafting
//! into an empty slot stays immediate.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, screen_height, screen_width};

use super::body_screen::{acceptance_text, attack_kind, hp_color, stat_chunk, turns, Chunk};
use super::*;
use crate::body::{Body, Part, PartId, PartStat};
use crate::game::{swap_cost, SWAP_COST};
use crate::input::is_mouse_button_pressed;

const TEXT_SIZE: f32 = 20.0;
const ROW_H: f32 = 24.0;
const PAD: f32 = 16.0;
/// Width of the label column.
const LABEL_W: f32 = 150.0;
/// Widest the panel gets (it shrinks with the window).
const MAX_W: f32 = 860.0;
const BUTTON_W: f32 = 200.0;
const BUTTON_H: f32 = 30.0;
/// Behind the better value of a stat both sides have.
const BETTER_BG: Color = Color::new(0.45, 0.85, 0.45, 0.16);

/// A swap waiting for the player to confirm it, by part id (the loose
/// part's index shifts as the floor and inventory change).
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub struct PendingSwap {
    /// The part on the body that would come off.
    pub old: PartId,
    /// The loose part that would go on.
    pub new: PartId,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Side {
    Old,
    New,
}

/// The number in a stat's value, for comparing: "3" and "+1.5" as they
/// are, "20%" as 20, a damage range "2-4" as its mean. None for text.
pub fn stat_number(value: &str) -> Option<f32> {
    let v = value.trim().trim_end_matches('%');
    if let Ok(x) = v.parse::<f32>() {
        return Some(x);
    }
    // A range: the '-' after the first character separates the ends.
    let dash = v.char_indices().skip(1).find(|&(_, c)| c == '-')?.0;
    let lo: f32 = v[..dash].parse().ok()?;
    let hi: f32 = v[dash + 1..].parse().ok()?;
    Some((lo + hi) / 2.0)
}

/// Which side's value of a stat is better, where that is obvious: higher
/// is better for every number a part has except size (bigger is neither
/// better nor worse). None when equal or not numbers.
pub fn better(label: &str, old: &str, new: &str) -> Option<Side> {
    if label == "Size" {
        return None;
    }
    let (o, n) = (stat_number(old)?, stat_number(new)?);
    if n > o {
        Some(Side::New)
    } else if o > n {
        Some(Side::Old)
    } else {
        None
    }
}

/// One stat of the comparison. A side is None if its part has no such
/// stat (an arm has no damage of its own, a hand does).
#[derive(Clone, Debug, PartialEq)]
pub struct StatRow {
    pub label: &'static str,
    pub old: Option<PartStat>,
    pub new: Option<PartStat>,
    pub better: Option<Side>,
}

/// Line up two parts' stats by label: the current part's order first,
/// then any the incoming part has that it doesn't.
pub fn compare_stats(old: &[PartStat], new: &[PartStat]) -> Vec<StatRow> {
    let mut labels: Vec<&'static str> = old.iter().map(|s| s.label).collect();
    labels.extend(new.iter().map(|s| s.label).filter(|l| !old.iter().any(|s| s.label == *l)));
    labels
        .into_iter()
        .map(|label| {
            let o = old.iter().find(|s| s.label == label).cloned();
            let n = new.iter().find(|s| s.label == label).cloned();
            let b = match (&o, &n) {
                (Some(o), Some(n)) => better(label, &o.value, &n.value),
                _ => None,
            };
            StatRow { label, old: o, new: n, better: b }
        })
        .collect()
}

/// The keys and clicks of one frame, for `choose`.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub struct ConfirmInput {
    /// Enter, Y or a click on Confirm.
    pub confirm: bool,
    /// Esc, N or a click on Cancel.
    pub cancel: bool,
}

#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Choice {
    Wait,
    Confirm,
    Cancel,
}

/// What the comparison does with a frame's input. Cancel wins if both are
/// pressed; a swap that would be refused can only be cancelled.
pub fn choose(input: ConfirmInput, can_confirm: bool) -> Choice {
    if input.cancel {
        Choice::Cancel
    } else if input.confirm && can_confirm {
        Choice::Confirm
    } else {
        Choice::Wait
    }
}

/// One row of the comparison: a label and each side's text.
struct Row {
    label: String,
    old: Chunk,
    new: Chunk,
    better: Option<Side>,
}

/// Everything the comparison shows.
pub struct SwapView {
    title: String,
    old_name: String,
    new_name: String,
    rows: Vec<Row>,
    /// Why the swap would be refused, if it would.
    pub refused: Option<&'static str>,
    /// Parts that would come off with the old one (besides it).
    falls_off: Vec<String>,
    /// The old part is a regrown head in its own regrown slot, which goes
    /// with it, and the holder has no other free slot for the new part:
    /// the swap only takes the old head off.
    slot_goes: bool,
    /// What the swap takes.
    cost: i32,
}

fn plain(text: impl Into<String>, color: Color) -> Chunk {
    vec![(text.into(), color)]
}

fn hp_chunk(p: &Part) -> Chunk {
    plain(format!("{}/{}", p.hp, p.max_hp()), hp_color(p))
}

fn accepted_chunk(p: &Part) -> Chunk {
    plain(acceptance_text(p), if p.acceptance >= 1.0 { GOOD_COLOR } else { TEXT_COLOR })
}

fn tags_chunk(p: &Part) -> Chunk {
    let tags = p.tags();
    if tags.is_empty() {
        plain("none", DIM_TEXT)
    } else {
        plain(tags.join(", "), GOOD_COLOR)
    }
}

fn attack_chunk(p: &Part) -> Chunk {
    attack_kind(p).map_or_else(|| plain("none", DIM_TEXT), |a| plain(a, ENEMY_COLOR))
}

impl SwapView {
    /// The comparison of swapping `old` (on `body`) for the loose part
    /// `new`. The incoming part's stats are as they would be on the body
    /// after the swap, or on its own if the swap would be refused.
    pub fn new(body: &Body, old: &Part, new: &Part) -> SwapView {
        let refused = || body.clone().swap(old.id, new.clone()).err();
        let view = SwapView::of(body, old, new, body.preview_swap(old.id, new).ok_or_else(refused));
        SwapView { cost: swap_cost(body), ..view }
    }

    /// `new` for a careful graft at an operating table.
    pub fn careful(body: &Body, old: &Part, new: &Part) -> SwapView {
        let refused = || body.clone().careful_swap(old.id, new.clone()).err();
        SwapView::of(body, old, new, body.preview_careful_swap(old.id, new).ok_or_else(refused))
    }

    /// The comparison, with the body after the swap or why it is refused.
    fn of(body: &Body, old: &Part, new: &Part, after: Result<Body, Option<&'static str>>) -> SwapView {
        let old_stats = body.part_stats(old.id);
        let (after, refused) = match after {
            Ok(after) => (Some(after), None),
            Err(why) => (None, Some(why.unwrap_or("it doesn't fit"))),
        };
        let (new_stats, new_after) = match &after {
            Some(b) => (b.part_stats(new.id), b.part(new.id).unwrap_or(new)),
            None => (new.stats(), new),
        };
        let falls_off = after.as_ref().map_or_else(Vec::new, |b| {
            body.parts
                .iter()
                .filter(|p| p.id != old.id && b.part(p.id).is_none())
                .map(|p| p.name().to_string())
                .collect()
        });

        let row = |label: &str, old: Chunk, new: Chunk| Row { label: label.into(), old, new, better: None };
        let mut rows = vec![
            row("Category", plain(old.category().name(), TEXT_COLOR), plain(new.category().name(), TEXT_COLOR)),
            row("HP", hp_chunk(old), hp_chunk(new_after)),
            row("Accepted", accepted_chunk(old), accepted_chunk(new_after)),
            row("Tags", tags_chunk(old), tags_chunk(new_after)),
            row("Attack", attack_chunk(old), attack_chunk(new_after)),
        ];
        // A stat's value without its label; "-" where the part has no such stat.
        let value = |stat: &Option<PartStat>| match stat {
            Some(s) => stat_chunk(s, DIM_TEXT, TEXT_COLOR).split_off(1),
            None => plain("-", DIM_TEXT),
        };
        rows.extend(compare_stats(&old_stats, &new_stats).iter().map(|r| Row {
            label: r.label.to_string(),
            old: value(&r.old),
            new: value(&r.new),
            better: r.better,
        }));
        let title = format!("Swap your {} for the {}?", old.name(), new.name());
        // A regrown head's slot goes with it, and no other head slot is free.
        let slot_goes = after.as_ref().is_some_and(|b| b.part(new.id).is_none());
        SwapView {
            title,
            old_name: old.name().to_string(),
            new_name: new.name().to_string(),
            rows,
            refused,
            falls_off,
            slot_goes,
            cost: SWAP_COST,
        }
    }

    /// Lines of notes under the table.
    fn notes(&self) -> Vec<(String, Color)> {
        let mut out = Vec::new();
        if let Some(why) = self.refused {
            out.push((format!("This swap would be refused: {why}."), ENEMY_COLOR));
        } else {
            let takes = turns(self.cost);
            out.push((
                format!("Takes {takes}. The old part comes off: carried if you can, else dropped here."),
                DIM_TEXT,
            ));
        }
        if self.slot_goes {
            out.push((
                "The old head's regrown slot goes with it: the new part will not be grafted.".to_string(),
                ENEMY_COLOR,
            ));
        }
        if !self.falls_off.is_empty() {
            out.push((format!("Also falls off: {}", self.falls_off.join(", ")), ENEMY_COLOR));
        }
        out
    }

    /// Where the panel and its buttons go in the current window.
    pub fn geom(&self) -> Geom {
        geom(screen_width(), screen_height(), self.rows.len(), self.notes().len())
    }
}

/// The panel and its two buttons.
#[derive(Clone, Copy, Debug, PartialEq)]
pub struct Geom {
    pub panel: Rect,
    pub confirm: Rect,
    pub cancel: Rect,
}

/// Layout for `rows` table rows and `notes` note lines, centred in a
/// `sw` x `sh` window: title, column headings, rows, notes, buttons.
fn geom(sw: f32, sh: f32, rows: usize, notes: usize) -> Geom {
    let w = MAX_W.min(sw - 2.0 * PAD).max(300.0);
    let h = PAD + (2 + rows + notes) as f32 * ROW_H + 8.0 + PAD + BUTTON_H + PAD;
    let (x, y) = ((sw - w) / 2.0, ((sh - h) / 2.0).max(4.0));
    let by = y + h - PAD - BUTTON_H;
    let gap = 24.0;
    let bx = x + (w - 2.0 * BUTTON_W - gap) / 2.0;
    Geom {
        panel: Rect::new(x, y, w, h),
        confirm: Rect::new(bx, by, BUTTON_W, BUTTON_H),
        cancel: Rect::new(bx + BUTTON_W + gap, by, BUTTON_W, BUTTON_H),
    }
}

fn hovered(r: Rect) -> bool {
    mouse_in(r.x, r.y, r.w, r.h)
}

/// This frame's confirm / cancel keys and button clicks.
pub fn read_input(g: &Geom) -> ConfirmInput {
    let click = is_mouse_button_pressed(MouseButton::Left);
    ConfirmInput {
        confirm: any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Y]) || (click && hovered(g.confirm)),
        cancel: any_pressed(&[KeyCode::Escape, KeyCode::N]) || (click && hovered(g.cancel)),
    }
}

/// Draw `chunk` from `x`, cut to fit `max_w`.
fn draw_chunk(chunk: &Chunk, x: f32, y: f32, max_w: f32) {
    let mut cx = x;
    for (text, color) in chunk {
        let room = x + max_w - cx;
        if room <= 0.0 {
            break;
        }
        let t = clip_text(text, room, TEXT_SIZE);
        cx += super::keywords::draw_kw(&t, cx, y, TEXT_SIZE, *color);
    }
}

fn draw_button(r: Rect, label: &str, enabled: bool) {
    let bg = if enabled && hovered(r) { HOVER_COLOR } else { Color::new(1.0, 1.0, 1.0, 0.05) };
    draw_rectangle(r.x, r.y, r.w, r.h, bg);
    draw_rectangle_lines(r.x, r.y, r.w, r.h, 1.5, if enabled { PANEL_BORDER } else { BORDER_FAINT });
    let w = measure_text(label, None, TEXT_SIZE as u16, 1.0).width;
    let color = if enabled { HIGHLIGHT } else { DIM_TEXT };
    draw_text(label, r.x + (r.w - w) / 2.0, r.y + r.h * 0.68, TEXT_SIZE, color);
}

/// Draw the comparison over whatever is on screen.
pub fn draw(view: &SwapView) {
    draw_rectangle(0.0, 0.0, screen_width(), screen_height(), Color::new(0.0, 0.0, 0.0, 0.55));
    let g = view.geom();
    let p = g.panel;
    panel(p.x, p.y, p.w, p.h);
    let col_w = (p.w - 2.0 * PAD - LABEL_W - PAD) / 2.0;
    let label_x = p.x + PAD;
    let old_x = label_x + LABEL_W;
    let new_x = old_x + col_w + PAD;
    let base = |row: usize| p.y + PAD + row as f32 * ROW_H + ROW_H * 0.75;

    draw_text(clip_text(&view.title, p.w - 2.0 * PAD, TEXT_SIZE), label_x, base(0), TEXT_SIZE, HIGHLIGHT);
    draw_chunk(&plain(view.old_name.clone(), ITEM_COLOR), old_x, base(1), col_w);
    draw_chunk(&plain(view.new_name.clone(), ITEM_COLOR), new_x, base(1), col_w);
    let line_y = p.y + PAD + 2.0 * ROW_H + 2.0;
    draw_line(label_x, line_y, p.x + p.w - PAD, line_y, 1.0, BORDER_FAINT);

    for (n, row) in view.rows.iter().enumerate() {
        let y = base(n + 2);
        let top = y - ROW_H * 0.75;
        match row.better {
            Some(Side::Old) => draw_rectangle(old_x - 4.0, top, col_w + 4.0, ROW_H, BETTER_BG),
            Some(Side::New) => draw_rectangle(new_x - 4.0, top, col_w + 4.0, ROW_H, BETTER_BG),
            None => {}
        }
        draw_chunk(&plain(row.label.clone(), DIM_TEXT), label_x, y, LABEL_W - 8.0);
        draw_chunk(&row.old, old_x, y, col_w - 4.0);
        draw_chunk(&row.new, new_x, y, col_w - 4.0);
    }
    for (n, (text, color)) in view.notes().iter().enumerate() {
        let y = base(view.rows.len() + 2 + n) + 8.0;
        draw_text(clip_text(text, p.w - 2.0 * PAD, TEXT_SIZE), label_x, y, TEXT_SIZE, *color);
    }
    draw_button(g.confirm, "Confirm (Enter / Y)", view.refused.is_none());
    draw_button(g.cancel, "Cancel (Esc / N)", true);
}

#[cfg(test)]
mod tests {
    use super::*;

    fn stat(label: &'static str, value: &str, base: &str) -> PartStat {
        PartStat { label, value: value.into(), base: base.into() }
    }

    #[test]
    fn stat_numbers_parse() {
        assert_eq!(stat_number("3"), Some(3.0));
        assert_eq!(stat_number("+1.5"), Some(1.5));
        assert_eq!(stat_number("-1"), Some(-1.0));
        assert_eq!(stat_number("+20%"), Some(20.0));
        assert_eq!(stat_number("2-4"), Some(3.0));
        assert_eq!(stat_number("opens doors"), None);
    }

    #[test]
    fn higher_is_better_except_size() {
        assert_eq!(better("Damage", "1-3", "2-5"), Some(Side::New));
        assert_eq!(better("Lower speed", "+25", "+15"), Some(Side::Old));
        assert_eq!(better("Max HP", "4", "4"), None);
        assert_eq!(better("Size", "2", "3"), None);
        assert_eq!(better("Effect", "a", "b"), None);
    }

    #[test]
    fn stats_line_up_by_label() {
        let old = [stat("Size", "2", "2"), stat("Max HP", "5", "4"), stat("Damage", "1-3", "1-3")];
        let new = [stat("Size", "2", "2"), stat("Max HP", "3", "3"), stat("Evasion", "+1", "+1")];
        let rows = compare_stats(&old, &new);
        let labels: Vec<_> = rows.iter().map(|r| r.label).collect();
        assert_eq!(labels, ["Size", "Max HP", "Damage", "Evasion"]);
        assert_eq!(rows[1].better, Some(Side::Old));
        assert!(rows[2].new.is_none() && rows[2].better.is_none());
        assert!(rows[3].old.is_none());
    }

    #[test]
    fn confirm_and_cancel() {
        let none = ConfirmInput::default();
        let yes = ConfirmInput { confirm: true, cancel: false };
        let no = ConfirmInput { confirm: false, cancel: true };
        assert_eq!(choose(none, true), Choice::Wait);
        assert_eq!(choose(yes, true), Choice::Confirm);
        assert_eq!(choose(no, true), Choice::Cancel);
        assert_eq!(choose(ConfirmInput { confirm: true, cancel: true }, true), Choice::Cancel);
        // A refused swap can't be confirmed, only cancelled.
        assert_eq!(choose(yes, false), Choice::Wait);
        assert_eq!(choose(no, false), Choice::Cancel);
    }

    #[test]
    fn buttons_sit_inside_the_panel() {
        for (sw, sh) in [(1280.0, 686.0), (640.0, 480.0)] {
            let g = geom(sw, sh, 12, 2);
            for b in [g.confirm, g.cancel] {
                assert!(b.x >= g.panel.x && b.right() <= g.panel.right());
                assert!(b.y >= g.panel.y && b.bottom() <= g.panel.bottom());
            }
            assert!(!g.confirm.overlaps(&g.cancel));
        }
    }
}
