//! The body screen (Tab): view your body tree, flip limbs between upper and
//! lower, graft loose parts from the inventory or the floor, and spend mulch
//! to heal a part or grow a new slot on it (N opens the slot menu,
//! `slot_menu`, to pick the slot type). Shift+letter (or right-click)
//! mulches a spare part for its full effectiveness.
//!
//! More mulch spending (design changes 5): Shift+H heals every damaged
//! part at once (the total cost shows beside the headings); N on an
//! empty slot grows a random basic part there, and P on a part upgrades it
//! into a random one of its upgrade options (no picker: Chig 2026-12-15).
//! The controls at the bottom list only the keys that do something for the
//! selected row, with their price (`selection_keys`); `?` lists them all.
//!
//! The body list starts at your head and can be folded: a part with
//! anything attached shows an arrow (pointing down when open, right when
//! folded). Click the arrow, or press Space (toggle) / Left (fold, or jump
//! to the parent) / Right (unfold) on the selected row. Folding is kept by
//! part id while the screen is open.
//!
//! Clicking a body row selects it; clicking a loose part once focuses it.
//! The stats panel under the loose-part list shows the full stats of the
//! focused loose part, or else of the selected body part: size, max HP
//! and the rest after every effectiveness bonus, with the base value in
//! brackets when bonuses change it ("Damage 2-4 (1-3)"). A second click on
//! the focused loose part (or its letter) grafts it into an empty slot at
//! once; swapping out a part first opens the side-by-side comparison
//! (`swap_compare`), confirmed with Enter / Y and cancelled with Esc / N.
//!
//! The loose-part list (carried, then on the floor) scrolls as one list
//! with the mouse wheel over the right column, with a scrollbar when it
//! overflows; letters stay tied to parts, not rows, so they never shift.
//!
//! Gear (items pass 1) shares the right-hand lists with loose parts:
//! carried gear under "Carried n/cap", floor gear under "On the floor".
//! Clicking a piece of gear once shows its stats and highlights the body
//! parts it can go on (`Game::equip_targets`); clicking a highlighted body
//! row, or a second click / its letter with a valid row selected, equips
//! it. Body rows show worn armour ("[helmet]") and what hands hold. U takes
//! off / lets go of the selected part's gear (1-9 picks which, when it has
//! more than one); D drops the focused carried item, or else that gear.
//!
//! Consumables (potions and organs, handoff/consumables-build-handoff.md)
//! share the lists too, carried and underfoot. A letter or click focuses
//! one and shows its one description line ("Effect unknown." until
//! learned); E uses it: a potion is drunk at once, an organ waits for a
//! body part (click one, or select it and press Enter / E; Esc cancels).
//! D drops a carried one. The map's Shift+E opens this screen with one
//! focused (`BodyScreen::for_use`).
//!
//! Shift+Tab, or a click on its heading, changes what the left column shows:
//! the body list, a picture of every body slot, or a picture of every place
//! for gear (`slot_view`). The pictures have no folding: arrows move between
//! boxes, and the rest of the screen works on the selected box. The screen
//! opens again in the view it was left in.
//!
//! Everything shown is recomputed from `Game` each frame, because the
//! screen stays open while actions change the body, the inventory and the
//! floor (and so shift their indices).

mod loose_list;
pub(crate) use loose_list::*;
mod selection_keys;
mod touch_buttons;
use selection_keys::*;
mod input;
mod drawing;
pub(in crate::ui) use drawing::*;
mod stat_lines;
pub(crate) use stat_lines::*;

use std::collections::HashSet;

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::consumable_ui::{self, UseStep};
use super::element_ui::{affinity_text, attack_kind_text};
use super::inspect::{apply_nav, nav_key, Nav};
use super::prefs::{shows, Show};
use super::slot_menu::SlotMenu;
use super::slot_view::{self, Picked, Picture, View, Way};
use super::swap_compare::{self, choose, read_input, Choice, PendingSwap, SwapView};
use super::*;
use crate::body::{Body, BodyRow, Category, LimbPos, Part, PartId, PartStat, SlotOrigin, TreeRow, HUMAN_HAND};
use crate::consumables::{Consumable, Item, Lore};
use crate::game::{
    Action, ConsumableSource, Game, GearSource, Source, Thing, ATTACH_COST, EQUIP_COST, MULCH_PART_COST, TURN,
};
use crate::input::{is_key_pressed, is_mouse_button_pressed, mouse_wheel};
use crate::items::{Gear, GearId, AMMO_FALLOFF_PER_SIZE};

pub(super) const TEXT_SIZE: f32 = 20.0;
pub(super) const ROW_H: f32 = 24.0;
pub(super) const MARGIN: f32 = 16.0;
const INDENT: f32 = 20.0;
/// Width of the fold-arrow box before each name (also its click target).
const ARROW_W: f32 = 18.0;

pub(super) const LEFT_X: f32 = MARGIN;
pub(super) const LEFT_W: f32 = 740.0;
pub(super) const RIGHT_X: f32 = LEFT_X + LEFT_W + 16.0;
/// Top of the first list row (below the column headings).
pub(super) const LIST_TOP: f32 = 64.0;

// Left-column offsets, relative to LEFT_X.
const COL_HP: f32 = 262.0;
const COL_ACC: f32 = 330.0;
const COL_POS: f32 = 390.0;
const POS_TAG_W: f32 = 76.0;
const COL_INFO: f32 = 470.0;

// Right-column offsets, relative to RIGHT_X.
const COL_R_NAME: f32 = 34.0;
const COL_R_MULCH: f32 = 210.0;
const COL_R_HP: f32 = 320.0;
const COL_R_ATK: f32 = 390.0;
/// The right column's hint lines (graft/swap, the part's acceptance,
/// mulching spares) sit above its list.
const RIGHT_HINT_ROWS: usize = 4;
const RIGHT_ITEMS_TOP: f32 = LIST_TOP + RIGHT_HINT_ROWS as f32 * ROW_H;
/// Rows of the part stats panel at the bottom of the right column.
/// GUESS: 8 rows fits every part at the default window size (header,
/// tags and attack, two or three rows of stats, slots); longer slot lists
/// or narrow windows are cut with "...". It leaves room for 3 loose things
/// before the list scrolls.
const PART_STATS_ROWS: usize = 8;
/// Width of the scrollbar beside the loose-part list.
const SCROLLBAR_W: f32 = 6.0;

// The screen fills the (resizable) window, so these depend on its size.

/// Width of the right column.
pub(super) fn right_w() -> f32 {
    (screen_width() - RIGHT_X - MARGIN).max(100.0)
}
/// Rows at the bottom of your body screen for the selected row's keys, and
/// one for the keys that always work.
const SELECTION_ROWS: usize = 2;
/// Most rows a controls line may wrap onto before it is cut with "..".
const HELP_MAX_ROWS: usize = 3;

/// Split a controls line (entries separated by two spaces) into rows that
/// fit the window, never splitting an entry. At most `HELP_MAX_ROWS` rows;
/// the last is cut with ".." if the window is too narrow even for that.
pub(super) fn wrap_help(help: &str) -> Vec<String> {
    let max_w = screen_width() - 2.0 * MARGIN;
    let fits = |s: &str| measure_text(s, None, TEXT_SIZE as u16, 1.0).width <= max_w;
    let mut rows: Vec<String> = Vec::new();
    for entry in help.split("  ").filter(|e| !e.is_empty()) {
        match rows.last_mut() {
            Some(row) if fits(&format!("{row}  {entry}")) => {
                row.push_str("  ");
                row.push_str(entry);
            }
            _ => rows.push(entry.to_string()),
        }
    }
    if rows.len() > HELP_MAX_ROWS {
        let rest = rows.split_off(HELP_MAX_ROWS - 1).join("  ");
        rows.push(rest);
    }
    if let Some(last) = rows.last_mut() {
        *last = clip_text(last, max_w, TEXT_SIZE);
    }
    rows
}

/// Draw a controls line at the bottom of the screen, wrapped onto as many
/// rows as it needs (see `wrap_help`), the last row at the very bottom.
pub(super) fn draw_help(help: &str) {
    let rows = wrap_help(help);
    let n = rows.len();
    for (i, row) in rows.iter().enumerate() {
        text_at(row, LEFT_X, screen_height() - 10.0 - (n - 1 - i) as f32 * ROW_H, HIGHLIGHT);
    }
}

/// Top of the bottom stats strip: over the controls, the latest message
/// and what the strip shows (the close-up shares this layout).
pub(super) fn stats_top() -> f32 {
    let strip = [(Show::BodyStats, 1.0), (Show::BodyAttacks, 2.0), (Show::BodyMessage, 1.0)];
    let rows: f32 = strip.into_iter().filter(|(what, _)| shows(*what)).map(|(_, rows)| rows).sum();
    screen_height() - 12.0 - (rows + SELECTION_ROWS as f32 + 1.0) * ROW_H
}
/// Rows between the headings and the bottom stats strip.
fn column_rows() -> usize {
    ((stats_top() - 8.0 - LIST_TOP) / ROW_H).max(1.0) as usize
}
/// Body rows that fit in the left column, over the tutorial's text if there
/// is one.
pub(super) fn list_rows() -> usize {
    ((stats_top() - 8.0 - LIST_TOP - super::tutorial_box::reserved()) / ROW_H).max(1.0) as usize
}
/// Where the tutorial's text goes in the left column: left edge, bottom and
/// width.
pub(super) fn tutorial_place() -> (f32, f32, f32) {
    (MARGIN, stats_top() - 8.0, RIGHT_X - 20.0 - MARGIN)
}
/// Rows of the loose-part list.
fn right_rows() -> usize {
    column_rows().saturating_sub(RIGHT_HINT_ROWS + PART_STATS_ROWS).max(1)
}
/// Top of the part stats panel.
fn part_stats_top() -> f32 {
    RIGHT_ITEMS_TOP + right_rows() as f32 * ROW_H
}

/// A scroll offset kept in range: the first of `visible` rows shown out
/// of `total`.
fn clamp_scroll(top: usize, total: usize, visible: usize) -> usize {
    top.min(total.saturating_sub(visible))
}

/// Scroll `top` by `delta` rows (negative: up), kept in range.
fn scroll_by(top: usize, delta: i32, total: usize, visible: usize) -> usize {
    let top = clamp_scroll(top, total, visible) as i64 + delta as i64;
    clamp_scroll(top.max(0) as usize, total, visible)
}

/// The list line under a point `dy` px below the list's top, with the
/// list scrolled to `top` and `visible` rows shown out of `total`.
fn line_at(dy: f32, top: usize, total: usize, visible: usize) -> Option<usize> {
    if dy < 0.0 {
        return None;
    }
    let row = (dy / ROW_H) as usize;
    (row < visible).then_some(top + row).filter(|&n| n < total)
}

/// The scrollbar thumb's offset and length along a track `track` px long.
pub(super) fn scrollbar_thumb(top: usize, total: usize, visible: usize, track: f32) -> (f32, f32) {
    if total <= visible || total == 0 {
        return (0.0, track);
    }
    let len = (track * visible as f32 / total as f32).max(12.0_f32.min(track));
    let max_top = (total - visible) as f32;
    let off = (track - len) * (clamp_scroll(top, total, visible) as f32 / max_top);
    (off, len)
}

/// Colour for gear names (parts use `ITEM_COLOR`).
const GEAR_COLOR: Color = Color::new(0.5, 0.85, 0.85, 1.0);

/// Colour for the clickable [upper]/[lower] tag.
const TAG_COLOR: Color = Color::new(0.5, 0.75, 1.0, 1.0);

/// Behind body rows the focused gear can be equipped on.
pub(super) const TARGET_BG: Color = Color::new(0.45, 0.85, 0.45, 0.18);

/// Letters reserved for screen commands: W/X move, T flips, G picks up,
/// H heals with mulch (Shift+H heals everything), N grows a new slot (or,
/// on an empty slot, a part) with mulch, P upgrades a part with mulch, U
/// unequips, D drops, E uses a consumable.
pub(crate) const RESERVED: [char; 10] = ['d', 'e', 'g', 'h', 'n', 'p', 't', 'u', 'w', 'x'];

/// First body row shown, so the selected row stays on screen.
fn scroll(selected: usize) -> usize {
    selected.saturating_sub(list_rows() - 1)
}

/// Top of body row `i` on screen, with the list scrolled to keep
/// `selected` in view.
fn row_top(i: usize, selected: usize) -> f32 {
    LIST_TOP + (i - scroll(selected)) as f32 * ROW_H
}

pub(super) fn hp_color(part: &Part) -> Color {
    if part.hp * 2 <= part.max_hp() {
        ENEMY_COLOR
    } else {
        TEXT_COLOR
    }
}

/// Red once a piece of gear is at half its durability or less.
fn durability_color(gear: &Gear) -> Color {
    if gear.durability * 2 <= gear.max_durability() {
        ENEMY_COLOR
    } else {
        TEXT_COLOR
    }
}

/// Green if the player has `cost` mulch to spend, else red.
fn afford_color(game: &Game, cost: u32) -> Color {
    if game.mulch >= cost {
        GOOD_COLOR
    } else {
        ENEMY_COLOR
    }
}

fn attack_text(part: &Part) -> Option<String> {
    part.def.attack.as_ref().filter(|_| part.is_readable()).map(|a| {
        format!(
            "{} {}-{} {}",
            a.verb,
            a.damage.0,
            a.damage.1,
            attack_kind_text(a.damage_type(), part.def.attack_element())
        )
    })
}

/// "1 turn" / "3 turns" for a time cost.
pub(super) fn turns(cost: i32) -> String {
    crate::game::turns_text(cost / TURN)
}

fn is_limb_row(game: &Game, row: &BodyRow) -> bool {
    row.part_id().and_then(|id| game.player().body.part(id)).is_some_and(|p| p.category() == Category::Limb)
}

/// Draw text and return the x just after it.
pub(super) fn text_at(text: &str, x: f32, y: f32, color: Color) -> f32 {
    draw_text(text, x, y, TEXT_SIZE, color);
    x + text_width(text)
}

/// Left edge of a row's fold arrow (the name starts `ARROW_W` after it).
fn arrow_x(depth: usize) -> f32 {
    LEFT_X + depth as f32 * INDENT
}

/// A small filled triangle: pointing down when open, right when folded.
/// Drawn with shapes because the default font has no arrow glyphs.
fn draw_fold_arrow(x: f32, y: f32, collapsed: bool, color: Color) {
    let (cx, cy) = (x + ARROW_W / 2.0 - 2.0, y + ROW_H / 2.0);
    if collapsed {
        draw_triangle(vec2(cx - 3.0, cy - 5.5), vec2(cx - 3.0, cy + 5.5), vec2(cx + 4.5, cy), color);
    } else {
        draw_triangle(vec2(cx - 5.5, cy - 3.0), vec2(cx + 5.5, cy - 3.0), vec2(cx, cy + 4.5), color);
    }
}

/// Whose stats the stats panel shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
enum Focus {
    /// The selected body row.
    #[default]
    Body,
    /// A loose part or piece of gear, by id (indices shift as the floor
    /// and inventory change). Falls back to `Body` once it is no longer
    /// loose.
    Loose(LooseKey),
}

impl Focus {
    /// The focused loose thing, if it is still there.
    fn find<'a>(self, loose: &[Loose<'a>]) -> Option<(usize, Loose<'a>)> {
        match self {
            Focus::Loose(key) => loose.iter().position(|l| l.key() == key).map(|i| (i, loose[i])),
            Focus::Body => None,
        }
    }

    fn is_gear(self) -> bool {
        matches!(self, Focus::Loose(LooseKey::Gear(_)))
    }

    fn is_consumable(self) -> bool {
        matches!(self, Focus::Loose(LooseKey::Consumable { .. }))
    }
}

#[derive(Default)]
pub struct BodyScreen {
    pub selected: usize,
    focus: Focus,
    /// Folded parts. Kept while the screen is open; ids that leave the
    /// body are harmless.
    collapsed: HashSet<PartId>,
    /// First line of the loose-part list shown (it scrolls as one list:
    /// carried, then on the floor). Clamped whenever it is used.
    right_top: usize,
    /// A swap shown in the comparison overlay, waiting to be confirmed.
    pending: Option<PendingSwap>,
    /// Which of a body part's gear (`on_part` order) U / D act on, picked
    /// with 1-9; it only counts while that part stays selected, else the
    /// first is used.
    gear_pick: Option<(PartId, usize)>,
    /// The slot menu (N on a part), open over the screen; while it is,
    /// nothing else responds.
    slot_menu: Option<SlotMenu>,
    /// The focused organ waits for a body part to be used on (E on an
    /// organ). Esc cancels; it ends when the organ is no longer there.
    picking: bool,
    /// Del and Shift+U on a part ask before it comes off (`Removal`); while
    /// one asks, nothing else responds.
    confirm_removal: Option<(Removal, PartId)>,
    /// What the left column shows.
    view: View,
    /// How far a picture is scrolled; None until it is first shown, with
    /// the selected box in the middle.
    pan: Option<(f32, f32)>,
}

/// A way to take a part off your own body.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Removal {
    /// Destroyed (`Action::CutOff`).
    CutOff,
    /// Whole (`Action::Detach`).
    Detach,
}

impl Removal {
    fn action(self, part: PartId) -> Action {
        match self {
            Removal::CutOff => Action::CutOff { part },
            Removal::Detach => Action::Detach { part },
        }
    }

    fn allowed(self, game: &Game, part: PartId) -> bool {
        match self {
            Removal::CutOff => game.can_cut_off(part).is_ok(),
            Removal::Detach => game.can_detach(part).is_ok(),
        }
    }

    /// What its key and its button say.
    fn name(self) -> &'static str {
        match self {
            Removal::CutOff => "cut off",
            Removal::Detach => "detach",
        }
    }

    /// The question before it is done to the part called `part`.
    fn prompt(self, game: &Game, part: &str) -> String {
        match self {
            Removal::CutOff => format!(
                "Cut off your {part}? It is destroyed; what hangs from it drops loose, its gear falls to the floor. ({}) Y / N",
                turns(crate::game::CUT_OFF_COST)
            ),
            Removal::Detach => format!(
                "Detach your {part}? You keep it and what hangs from it, at 0% acceptance. ({}) Y / N",
                turns(game.detach_cost())
            ),
        }
    }
}

/// What picking a loose part for the selected row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Pick {
    /// Graft into an empty slot at once.
    Act(Action),
    /// Swapping out a part: compare first.
    Compare(PendingSwap),
}

/// Picking the loose part `new` (at `source`) for body row `row`.
fn pick(row: &BodyRow, source: Source, new: PartId) -> Pick {
    match *row {
        BodyRow::EmptySlot { holder, slot, .. } => Pick::Act(Action::Graft { holder, slot, source }),
        BodyRow::Part { id, .. } => Pick::Compare(PendingSwap { old: id, new }),
    }
}

/// The comparison for `p`, with the loose part's current source; None if
/// either part has gone.
fn pending_view(game: &Game, p: PendingSwap) -> Option<(SwapView, Source)> {
    let body = &game.player().body;
    let old = body.part(p.old)?;
    loose_things(game).into_iter().find_map(|l| match l {
        Loose::Part { source, part } if part.id == p.new => Some((SwapView::new(body, old, part), source)),
        _ => None,
    })
}

/// The selected body row's part id, if it is a part (not an empty slot).
fn row_part(rows: &[TreeRow], selected: usize) -> Option<PartId> {
    rows.get(selected)?.row.part_id()
}

/// The equip targets of the focused gear, if gear is focused.
fn focused_targets(game: &Game, focused: Option<(usize, Loose)>) -> Option<(GearSource, Vec<PartId>)> {
    match focused {
        Some((_, Loose::Gear { source, .. })) => Some((source, game.equip_targets(source))),
        _ => None,
    }
}

/// Fold or unfold the part on row `i` of `rows` (if it has anything
/// attached) and return the new selected row: the same row as before, or
/// the folded part if the selected row was hidden.
pub(super) fn toggle_fold(
    body: &Body,
    collapsed: &mut HashSet<PartId>,
    selected: usize,
    rows: &[TreeRow],
    i: usize,
) -> usize {
    let Some(TreeRow { row: BodyRow::Part { id, .. }, has_children: true, .. }) = rows.get(i) else { return selected };
    if !collapsed.remove(id) {
        collapsed.insert(*id);
    }
    let kept = rows.get(selected).map(|r| r.row.clone());
    let new = body.tree_rows(collapsed);
    new.iter()
        .position(|r| Some(&r.row) == kept.as_ref())
        .or_else(|| new.iter().position(|r| r.row == rows[i].row))
        .unwrap_or(0)
}

/// The body-list row under the mouse (with the list scrolled to keep
/// `selected` on screen), and whether the mouse is on its fold arrow.
pub(super) fn body_row_under_mouse(tree: &[TreeRow], selected: usize) -> Option<(usize, bool)> {
    tree.iter().enumerate().skip(scroll(selected)).take(list_rows()).find_map(|(i, r)| {
        let y = row_top(i, selected);
        mouse_in(LEFT_X, y, LEFT_W, ROW_H)
            .then(|| (i, r.has_children && mouse_in(arrow_x(r.row.depth()), y, ARROW_W, ROW_H)))
    })
}

impl BodyScreen {
    pub fn new() -> BodyScreen {
        BodyScreen { view: View::last(), ..BodyScreen::default() }
    }

    /// The screen opened by the map's Use key (Shift+E), with the
    /// consumable at `source` focused so its description shows; E uses it.
    pub fn for_use(game: &Game, source: ConsumableSource) -> BodyScreen {
        let mut screen = BodyScreen::new();
        if let Some(l) = loose_things(game).into_iter().find(|l| l.consumable().is_some_and(|(s, _)| s == source)) {
            screen.focus = Focus::Loose(l.key());
        }
        screen
    }

    /// The focused consumable, if one is focused and still there.
    pub(crate) fn focused_consumable<'a>(&self, game: &'a Game) -> Option<(ConsumableSource, &'a Consumable)> {
        self.focus.find(&loose_things(game)).and_then(|(_, l)| l.consumable())
    }

    /// Whether an organ waits for a part.
    pub(crate) fn picking(&self) -> bool {
        self.picking
    }

    /// E: use the focused consumable (a potion at once, an organ after
    /// a part is picked), else focus the first one in the lists.
    pub(crate) fn press_use(&mut self, game: &Game) -> ScreenResult {
        let loose = loose_things(game);
        match self.focus.find(&loose).and_then(|(_, l)| l.consumable()) {
            Some((source, c)) => match consumable_ui::use_step(source, c) {
                UseStep::Act(action) => ScreenResult::Act(action),
                UseStep::PickPart => {
                    self.picking = true;
                    ScreenResult::Stay
                }
            },
            None => {
                if let Some(l) = loose.iter().find(|l| l.consumable().is_some()) {
                    self.focus = Focus::Loose(l.key());
                }
                ScreenResult::Stay
            }
        }
    }

    /// While an organ waits for a part: choose body row `row`. A part
    /// uses the organ on it; an empty slot does nothing.
    pub(crate) fn pick_row(&mut self, game: &Game, row: &BodyRow) -> ScreenResult {
        let Some((source, _)) = self.focused_consumable(game) else {
            self.picking = false;
            return ScreenResult::Stay;
        };
        match consumable_ui::organ_use_on(row, source) {
            Some(action) => {
                self.picking = false;
                ScreenResult::Act(action)
            }
            None => ScreenResult::Stay,
        }
    }

    /// Esc: cancel picking a part, then let go of focused gear or a
    /// consumable; true if it did one of those (else Esc closes).
    pub(crate) fn press_escape(&mut self) -> bool {
        if self.picking {
            self.picking = false;
            return true;
        }
        if self.focus.is_gear() || self.focus.is_consumable() {
            self.focus = Focus::Body;
            return true;
        }
        false
    }

    /// Input while an organ waits for a part: move the selection, click
    /// or Enter / E on a part to use it there.
    fn update_picking(&mut self, game: &Game, tree: &[TreeRow]) -> ScreenResult {
        if let Some(nav) = nav_key() {
            self.navigate(game, tree, nav);
            return ScreenResult::Stay;
        }
        if any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::E]) {
            return self.pick_row(game, &tree[self.selected].row);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some((i, arrow, _)) = self.body_under_mouse(game, tree) {
                self.selected = i;
                if arrow {
                    self.toggle(game, tree, i);
                    return ScreenResult::Stay;
                }
                return self.pick_row(game, &tree[i].row);
            }
        }
        ScreenResult::Stay
    }

    /// The loose-part list line under the mouse, if any, allowing for
    /// the scroll offset.
    fn right_line_under_mouse<'l>(&self, lines: &'l [RightLine]) -> Option<&'l RightLine> {
        let (mx, my) = mouse_position();
        if mx < RIGHT_X || mx >= RIGHT_X + right_w() {
            return None;
        }
        let top = clamp_scroll(self.right_top, lines.len(), right_rows());
        line_at(my - RIGHT_ITEMS_TOP, top, lines.len(), right_rows()).map(|n| &lines[n])
    }

    /// The rows shown with the current folding (the pictures show all).
    fn tree(&self, game: &Game) -> Vec<TreeRow> {
        let body = &game.player().body;
        if self.view == View::List {
            body.tree_rows(&self.collapsed)
        } else {
            body.tree_rows(&HashSet::new())
        }
    }

    /// The picture in the left column with the body rows it draws; None
    /// while that is the list.
    fn picture(&self, game: &Game) -> Option<(Picture, Vec<BodyRow>)> {
        let (_, _, w, h) = slot_view::space();
        let body = &game.player().body;
        (self.view != View::List).then(|| {
            let rows = body.rows();
            (slot_view::picture(body, &rows, self.view, w, h), rows)
        })
    }

    /// How far picture `pic` is scrolled.
    fn pan(&self, pic: &Picture) -> (f32, f32) {
        let (_, _, w, h) = slot_view::space();
        self.pan.unwrap_or_else(|| pic.pan_to(self.selected, None, (w, h)))
    }

    /// Show `view`, with the same row selected (unfolded in the list).
    fn show(&mut self, body: &Body, view: View) {
        if view == self.view {
            return;
        }
        let was =
            if self.view == View::List { body.tree_rows(&self.collapsed) } else { body.tree_rows(&HashSet::new()) };
        let row = was.get(self.selected).map(|r| r.row.clone());
        let all = body.rows();
        let at = all.iter().position(|r| Some(r) == row.as_ref()).unwrap_or(0);
        self.selected = at;
        if view == View::List {
            // Unfold what the row is under.
            let mut depth = all.get(at).map_or(0, |r| r.depth());
            for r in all[..at].iter().rev() {
                if r.depth() < depth {
                    depth = r.depth();
                    if let Some(id) = r.part_id() {
                        self.collapsed.remove(&id);
                    }
                }
            }
            self.selected =
                body.tree_rows(&self.collapsed).iter().position(|r| Some(&r.row) == row.as_ref()).unwrap_or(0);
        }
        self.view = view;
        self.pan = None;
        view.remember();
    }

    /// Move the selection by a key: along the list, or between the boxes
    /// of a picture (which has nothing to fold).
    fn navigate(&mut self, game: &Game, tree: &[TreeRow], nav: Nav) {
        self.selected = match (self.picture(game), nav) {
            (None, _) => apply_nav(&game.player().body, &mut self.collapsed, self.selected, tree, nav),
            (Some((pic, _)), Nav::Up) => pic.step(self.selected, Way::Up),
            (Some((pic, _)), Nav::Down) => pic.step(self.selected, Way::Down),
            (Some((pic, _)), Nav::Left) => pic.step(self.selected, Way::Left),
            (Some((pic, _)), Nav::Right) => pic.step(self.selected, Way::Right),
            _ => self.selected,
        };
    }

    /// What the mouse is on in the left column: the body row, whether it
    /// is on the row's fold arrow, and in the gear picture which place for
    /// gear of that part (`slot_view::gear_slots`).
    fn body_under_mouse(&self, game: &Game, tree: &[TreeRow]) -> Option<(usize, bool, Option<usize>)> {
        match self.picture(game) {
            None => body_row_under_mouse(tree, self.selected).map(|(i, arrow)| (i, arrow, None)),
            Some((pic, _)) => pic.under_mouse(self.pan(&pic)).map(|(i, slot)| (i, false, slot)),
        }
    }

    /// Keep a picture's selection on a box it has, and scroll to it if
    /// the selection moved (from `before`) or the wheel turned.
    fn settle_picture(&mut self, game: &Game, before: usize) {
        let Some((pic, rows)) = self.picture(game) else { return };
        self.selected = pic.shown_row(&rows, self.selected);
        let (x, y, w, h) = slot_view::space();
        let mut pan = self.pan(&pic);
        if self.selected != before || self.pan.is_none() {
            pan = pic.pan_to(self.selected, self.pan, (w, h));
        }
        let (wx, wy) = mouse_wheel();
        if (wx, wy) != (0.0, 0.0)
            && self.pending.is_none()
            && self.slot_menu.is_none()
            && self.confirm_removal.is_none()
            && mouse_in(x, y, w, h)
        {
            // Shift turns the wheel sideways.
            let (dx, dy) = if shift_down() { (wx + wy, 0.0) } else { (wx, wy) };
            let turn = |d: f32| if d == 0.0 { 0.0 } else { -d.signum() * 2.0 * ROW_H };
            pan = (pan.0 + turn(dx), pan.1 + turn(dy));
        }
        self.pan = Some(pic.clamp_pan(pan, (w, h)));
    }

    /// Fold or unfold the part on row `i` (`toggle_fold`).
    fn toggle(&mut self, game: &Game, rows: &[TreeRow], i: usize) {
        self.selected = toggle_fold(&game.player().body, &mut self.collapsed, self.selected, rows, i);
    }

    /// Input while the swap comparison is open: nothing else responds.
    fn update_pending(&mut self, game: &Game, p: PendingSwap) -> ScreenResult {
        let Some((view, source)) = pending_view(game, p) else {
            self.pending = None;
            return ScreenResult::Stay;
        };
        match choose(read_input(&view.geom()), view.refused.is_none()) {
            Choice::Wait => ScreenResult::Stay,
            Choice::Cancel => {
                self.pending = None;
                ScreenResult::Stay
            }
            Choice::Confirm => {
                self.pending = None;
                ScreenResult::Act(Action::Replace { part: p.old, source })
            }
        }
    }

    /// Input while "Cut off your X?" or "Detach your X?" shows: Y / Enter does
    /// it, N / Esc cancels; it closes by itself if the part is gone.
    fn update_confirm_removal(&mut self, game: &Game, (removal, part): (Removal, PartId)) -> ScreenResult {
        if game.player().body.part(part).is_none() {
            self.confirm_removal = None;
            return ScreenResult::Stay;
        }
        if any_pressed(&[KeyCode::Escape, KeyCode::N]) {
            self.confirm_removal = None;
            return ScreenResult::Stay;
        }
        if any_pressed(&[KeyCode::Y, KeyCode::Enter, KeyCode::KpEnter]) {
            self.confirm_removal = None;
            return ScreenResult::Act(removal.action(part));
        }
        ScreenResult::Stay
    }

    /// Which of the gear on part `id` (`on_part` order) U / D act on.
    fn gear_pick(&self, id: PartId) -> usize {
        match self.gear_pick {
            Some((p, n)) if p == id => n,
            _ => 0,
        }
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot((
            self.selected,
            self.focus,
            self.pending,
            self.picking,
            self.confirm_removal,
            self.slot_menu.as_ref().map(SlotMenu::spot),
        ))
    }

    pub fn update(&mut self, game: &Game) -> ScreenResult {
        let before = self.selected;
        let result = self.take_input(game);
        self.settle_picture(game, before);
        result
    }
}

#[cfg(test)]
mod tests;
