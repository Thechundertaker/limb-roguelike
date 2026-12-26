//! The enemy close-up (V over a creature, or a middle-click on it): that
//! creature's body in a read-only copy of the body screen. The part tree
//! on the left folds and selects as on your own screen; the right column
//! names the creature and shows the selected part's stats panel.
//!
//! It only looks. `update` gets the `Game` by shared reference and returns
//! nothing but "stay open or close", so nothing here can act, spend game
//! time or use the game's random numbers. Only creatures in view can be
//! opened (`open_target`), and the screen closes by itself if its creature
//! dies or goes out of view (`InspectScreen::subject`). The creature is
//! kept by actor id, never by its place in the actor list.

use std::cell::Cell;
use std::collections::HashSet;

use macroquad::prelude::*;

use super::scale::{screen_height, screen_width};

use super::body_screen::{
    body_row_under_mouse, draw_body_list, draw_body_summary, draw_help, draw_part_stats, list_rows, right_w, stats_top,
    text_at, text_width, toggle_fold, LEFT_X, LIST_TOP, MARGIN, RIGHT_X, ROW_H, TEXT_SIZE,
};
use super::sidebar::{changes_text, mind_text, role_line, state_texts, wrap_words};
use super::world::{threat_color, threat_word};
use super::*;
use crate::body::{Body, BodyRow, PartId, TreeRow};
use crate::game::{fmt_points, Actor, Game};
use crate::input::{is_key_pressed, is_mouse_button_pressed, mouse_wheel};
use crate::map::distance;

/// Most mutation changes named in the heading before "+N more". GUESS: the
/// right column is wide enough for a handful.
const MAX_CHANGES: usize = 6;

/// Rows of facts one PgUp, PgDn or wheel notch scrolls. GUESS.
const FACT_STEP: usize = 3;

/// The help line: only what works on this screen.
pub const HELP: &str =
    "Up/Down W/X: select  Space Left/Right: fold  Click: select, fold on the arrow  Esc or V: close  (looking takes no time)";

/// Which creature a V press or middle-click on the map opens, with the
/// mouse over tile `hover`: the creature there, if the player can see it
/// right now. Otherwise the reason for the log. Never the player (Tab is
/// your own body).
pub fn open_target(game: &Game, hover: Option<(i32, i32)>) -> Result<u32, &'static str> {
    let Some(pos) = hover else {
        return Err("Point the mouse at a creature, then press V to look at it closely.");
    };
    match game.seen_actor_at(pos) {
        Some(a) if a.is_player() => Err("That is you: Tab opens your own body."),
        Some(a) => Ok(a.id),
        None => Err("You see no creature there to look at."),
    }
}

/// One step of input on the part tree.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub enum Nav {
    /// Select the row above (wraps round).
    Up,
    /// Select the row below (wraps round).
    Down,
    /// Fold the selected part, or jump to its parent if it is already
    /// folded or has nothing attached.
    Left,
    /// Unfold the selected part, or step into it if it is open.
    Right,
    /// Fold or unfold the selected part.
    Toggle,
    /// A click on row `row`: selects it, and folds or unfolds it if the
    /// click was on its fold arrow.
    Click { row: usize, arrow: bool },
}

/// A fact about the creature for the heading: label (may be empty), text
/// and the text's colour.
pub type Fact = (&'static str, String, Color);

pub struct InspectScreen {
    /// The creature shown, by actor id.
    actor: u32,
    /// The selected row of the folded tree.
    selected: usize,
    /// Folded parts, by part id.
    collapsed: HashSet<PartId>,
    /// The first row of facts shown, when they don't all fit. A cell,
    /// because only drawing knows how many rows there are.
    fact_scroll: Cell<usize>,
}

/// Which of `total` rows of facts to show in `max` rows, scrolled to
/// `scroll`: the first one and how many. When they don't all fit, one row
/// is left for a line saying so.
fn fact_window(total: usize, max: usize, scroll: usize) -> (usize, usize) {
    if total <= max {
        return (0, total);
    }
    let shown = max.saturating_sub(1).max(1);
    (scroll.min(total - shown), shown)
}

impl InspectScreen {
    pub fn new(actor: u32) -> InspectScreen {
        InspectScreen { actor, selected: 0, collapsed: HashSet::new(), fact_scroll: Cell::new(0) }
    }

    /// The id of the creature shown.
    #[cfg(test)]
    pub fn actor_id(&self) -> u32 {
        self.actor
    }

    #[cfg(test)]
    pub fn selected(&self) -> usize {
        self.selected
    }

    /// The creature shown, while it is still there, alive and in view;
    /// None means the screen must close.
    pub fn subject<'g>(&self, game: &'g Game) -> Option<&'g Actor> {
        game.actor(self.actor)
            .filter(|a| !a.is_player() && a.body.is_alive() && game.in_view(a.pos) && !game.out_of_sight(a))
    }

    /// The rows shown with the current folding.
    pub fn rows(&self, body: &Body) -> Vec<TreeRow> {
        body.tree_rows(&self.collapsed)
    }

    /// The selected row's part; None on an empty slot.
    pub fn selected_part(&self, body: &Body) -> Option<PartId> {
        let rows = self.rows(body);
        rows.get(self.selected.min(rows.len().saturating_sub(1)))?.row.part_id()
    }

    /// One frame of keys and clicks on the part tree of `body`, and of
    /// scrolling the facts beside it.
    pub(super) fn update_tree(&mut self, body: &Body) {
        let wheel = mouse_wheel().1;
        let at = self.fact_scroll.get();
        if is_key_pressed(KeyCode::PageDown) || wheel < 0.0 {
            self.fact_scroll.set(at + FACT_STEP);
        } else if is_key_pressed(KeyCode::PageUp) || wheel > 0.0 {
            self.fact_scroll.set(at.saturating_sub(FACT_STEP));
        }
        let nav = nav_key().or_else(|| {
            if !is_mouse_button_pressed(MouseButton::Left) {
                return None;
            }
            let rows = self.rows(body);
            let selected = self.selected.min(rows.len().saturating_sub(1));
            body_row_under_mouse(&rows, selected).map(|(row, arrow)| Nav::Click { row, arrow })
        });
        if let Some(nav) = nav {
            self.apply(body, nav);
        }
    }

    /// Move the selection or change the folding.
    pub fn apply(&mut self, body: &Body, nav: Nav) {
        let rows = self.rows(body);
        self.selected = apply_nav(body, &mut self.collapsed, self.selected, &rows, nav);
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot(self.selected)
    }

    /// One frame of input. Returns false when the screen should close:
    /// Esc or V, or the creature is gone. The game is only read.
    pub fn update(&mut self, game: &Game) -> bool {
        let Some(a) = self.subject(game) else { return false };
        if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::V) {
            return false;
        }
        self.update_tree(a.shown_body()); // tier 3 batch: a disguise's fake body
        true
    }

    pub fn draw(&self, game: &Game) {
        // `update` closes the screen before a frame without its creature
        // is drawn; this is only for safety.
        if let Some(a) = self.subject(game) {
            self.draw_actor(game, a, facts(game, a), HELP);
        }
    }

    /// The whole screen for `a`, with what the heading says about it.
    pub(super) fn draw_actor(&self, game: &Game, a: &Actor, facts: Vec<Fact>, help: &str) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), BLACK);
        panel(0.0, 0.0, screen_width(), screen_height());
        let body = a.shown_body(); // tier 3 batch: a disguise's fake body
        let tree = self.rows(body);
        let selected = self.selected.min(tree.len().saturating_sub(1));

        // ---- Left: its body ----
        let x = text_at(&title(a.name()), LEFT_X, 30.0, HIGHLIGHT);
        text_at(&format!("({} parts)", body.parts.len()), x + 12.0, 30.0, DIM_TEXT);
        draw_body_list(body, &tree, selected, None, false);

        draw_line(RIGHT_X - 10.0, 14.0, RIGHT_X - 10.0, stats_top() - 6.0, 1.0, PANEL_BORDER);

        // ---- Right: what it is, then the selected part ----
        let threat = game.shown_threat(a);
        let tc = threat_color(threat);
        let x = text_at(&format!("{} ", a.glyph()), RIGHT_X, 30.0, tc);
        let x = text_at(a.name(), x, 30.0, HIGHLIGHT);
        text_at(&format!(" ({})", threat_word(threat)), x, 30.0, tc);
        let pts = format!("{} pts", fmt_points(a.shown_points()));
        text_at(&pts, RIGHT_X + right_w() - text_width(&pts), 30.0, TEXT_COLOR);

        // The facts take at most half the column's rows; the part panel
        // gets the rest.
        let mut rows: Vec<(&str, f32, String, Color)> = Vec::new();
        for (label, text, color) in &facts {
            let label_w = text_width(label);
            for (n, line) in wrap_words(text, right_w() - label_w, text_width).into_iter().enumerate() {
                rows.push((if n == 0 { label } else { "" }, label_w, line, *color));
            }
        }
        let max_rows = (list_rows() / 2).max(1);
        let (first, shown) = fact_window(rows.len(), max_rows, self.fact_scroll.get());
        self.fact_scroll.set(first);
        let row_y = |row: usize| LIST_TOP - 8.0 + row as f32 * ROW_H;
        for (n, (label, label_w, line, color)) in rows[first..first + shown].iter().enumerate() {
            text_at(label, RIGHT_X, row_y(n), DIM_TEXT);
            super::keywords::draw_kw(
                &clip_text(line, right_w() - label_w, TEXT_SIZE),
                RIGHT_X + label_w,
                row_y(n),
                TEXT_SIZE,
                *color,
            );
        }
        let mut row = shown;
        if shown < rows.len() {
            let more = format!("Rows {}-{} of {}  (PgUp/PgDn or wheel)", first + 1, first + shown, rows.len());
            text_at(&more, RIGHT_X, row_y(row), HIGHLIGHT);
            row += 1;
        }
        let panel_top = LIST_TOP + row as f32 * ROW_H - 12.0;
        draw_line(RIGHT_X - 4.0, panel_top, RIGHT_X + right_w(), panel_top, 1.0, PANEL_BORDER);
        let stats_y = panel_top + 2.0;
        let max_rows = ((stats_top() - 8.0 - stats_y) / ROW_H).max(1.0) as usize;
        match tree.get(selected).map(|r| &r.row) {
            Some(BodyRow::Part { id, .. }) => {
                if let Some(part) = body.part(*id) {
                    draw_part_stats(part, &body.part_stats(*id), Some(body), stats_y, max_rows);
                }
            }
            Some(BodyRow::EmptySlot { holder, slot, .. }) => {
                text_at(&body.empty_slot_label(*holder, *slot), RIGHT_X, stats_y + ROW_H * 0.75, TEXT_COLOR);
                text_at("Nothing is attached here.", RIGHT_X, stats_y + ROW_H * 1.75, DIM_TEXT);
            }
            None => {}
        }

        // ---- Bottom: its stats and attacks ----
        draw_line(MARGIN, stats_top(), screen_width() - MARGIN, stats_top(), 1.0, PANEL_BORDER);
        draw_body_summary(body, game.actor_speed(a), game.actor_vision(a), None);
        draw_help(help);
    }
}

/// The part-tree key pressed this frame, if any: Space, Left, Right,
/// Up / W or Down / X. Shared with your own body screen.
pub(super) fn nav_key() -> Option<Nav> {
    if is_key_pressed(KeyCode::Space) {
        Some(Nav::Toggle)
    } else if is_key_pressed(KeyCode::Left) {
        Some(Nav::Left)
    } else if is_key_pressed(KeyCode::Right) {
        Some(Nav::Right)
    } else if is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W) {
        Some(Nav::Up)
    } else if is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::X) {
        Some(Nav::Down)
    } else {
        None
    }
}

/// Apply `nav` to a part tree showing `rows` (of `body`, folded by
/// `collapsed`) with row `selected` selected. Returns the new selected row.
pub(super) fn apply_nav(
    body: &Body,
    collapsed: &mut HashSet<PartId>,
    selected: usize,
    rows: &[TreeRow],
    nav: Nav,
) -> usize {
    if rows.is_empty() {
        return 0;
    }
    let selected = selected.min(rows.len() - 1);
    let sel = &rows[selected];
    let mut toggle = |at: usize| toggle_fold(body, collapsed, at, rows, at);
    match nav {
        Nav::Up => selected.checked_sub(1).unwrap_or(rows.len() - 1),
        Nav::Down => (selected + 1) % rows.len(),
        Nav::Toggle => toggle(selected),
        Nav::Left if sel.has_children && !sel.collapsed => toggle(selected),
        Nav::Left => rows[..selected].iter().rposition(|r| r.row.depth() < sel.row.depth()).unwrap_or(selected),
        Nav::Right if sel.collapsed => toggle(selected),
        Nav::Right if sel.has_children => selected + 1,
        Nav::Right => selected,
        Nav::Click { row, .. } if row >= rows.len() => selected,
        Nav::Click { row, arrow: true } => toggle(row),
        Nav::Click { row, arrow: false } => row,
    }
}

/// The left column's heading: "Rat's body".
pub fn title(name: &str) -> String {
    format!("{}'s body", crate::game::capitalised(name))
}

/// What the heading says about the creature, from what the sidebar's hover
/// panel already tells: how far it is, guardian / loner / seal, what mutation
/// changed, how it thinks, and its gear.
pub fn facts(game: &Game, a: &Actor) -> Vec<Fact> {
    let mut out: Vec<Fact> = Vec::new();
    let away = distance(game.player().pos, a.pos);
    out.push((
        "",
        format!("{away} tile{} away. Look only: nothing here can be changed.", if away == 1 { "" } else { "s" }),
        DIM_TEXT,
    ));
    // Tier 3 batch: a disguise hides its role, changes and mind.
    if let Some(text) = role_line(a).filter(|_| !a.disguised()) {
        out.push(("", text, STAIRS_SEALED));
    }
    out.extend(type_facts(game, a));
    // Tier 3 batch: a disguise shows no gear.
    let shown = a.shown_actor();
    let held: Vec<String> =
        held(&shown.body).into_iter().map(|(g, hands)| format!("{} ({hands})", g.gear.label())).collect();
    if !held.is_empty() {
        out.push(("Holds ", held.join(", "), GEAR_COLOR));
    }
    let worn: Vec<String> =
        worn(&shown.body).into_iter().map(|(g, p)| format!("{} ({})", g.label(), p.name())).collect();
    if !worn.is_empty() {
        out.push(("Wears ", worn.join(", "), GEAR_COLOR));
    }
    let pack: Vec<String> = shown.mind.pack.iter().map(|g| g.label()).collect();
    if !pack.is_empty() {
        out.push(("Carries ", pack.join(", "), GEAR_COLOR));
    }
    // What the hover panel may have had no room for.
    out.extend(state_texts(game, a).into_iter().map(|(text, color)| ("", text, color)));
    out.extend(change_fact(a));
    out
}

/// What is true of every creature of its type: how it thinks, its families
/// and its elements.
pub(super) fn type_facts(game: &Game, a: &Actor) -> Vec<Fact> {
    let mut out: Vec<Fact> = Vec::new();
    let (tier, temper) = game.shown_mind(a);
    out.push(("", mind_text(tier, temper), TEXT_COLOR));
    out.extend(game.tier3_hover_lines(a).into_iter().map(|s| ("", s, TEXT_COLOR)));
    // Its families, for bane enchantments (a disguise shows the families
    // of the species it passes for).
    let shown = a.rules.t3.disguise.as_ref().map(|d| d.species).or(a.species);
    if let Some(sp) = shown {
        let fams: Vec<&str> = crate::creatures::families::families(sp).iter().map(|f| f.name()).collect();
        if !fams.is_empty() {
            out.push(("Family ", fams.join(", "), TEXT_COLOR));
        }
    }
    // Elements: the net affinity and what it is weak to and resists, of
    // the body it shows (a disguise's fake one).
    let net = a.shown_body().net_affinity();
    if let Some(text) = super::element_ui::affinity_text(&net) {
        out.push(("Affinity ", text, TEXT_COLOR));
        if let Some(text) = super::element_ui::weak_resist_text(&net) {
            out.push(("", text, TEXT_COLOR));
        }
    }
    out
}

/// What mutation changed: often the longest fact, so it goes last.
pub(super) fn change_fact(a: &Actor) -> Option<Fact> {
    let text = changes_text(&a.changes, MAX_CHANGES).filter(|_| !a.disguised())?;
    Some(("", text, ITEM_COLOR))
}

#[cfg(test)]
mod tests {
    use super::fact_window;

    #[test]
    fn facts_that_do_not_fit_can_all_be_scrolled_to() {
        assert_eq!(fact_window(5, 8, 0), (0, 5));
        assert_eq!(fact_window(8, 8, 3), (0, 8));
        assert_eq!(fact_window(15, 8, 0), (0, 7));
        assert_eq!(fact_window(15, 8, 99), (8, 7), "the last page ends on the last row");
        assert_eq!(fact_window(3, 1, 9), (2, 1));
    }
}
