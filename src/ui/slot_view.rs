//! The body screen's two pictures (Shift+Tab, or its headings): every body
//! slot you have, filled or empty, and every place on your body gear can
//! go. They stand in for the body list in the left column; everything else
//! on the screen (`body_screen`) works on the selected box as it does on
//! the selected row.
//!
//! The body is drawn from the front: the trunk (the head the body list
//! starts from, then the torsos below it) runs down the middle, and what
//! hangs from it goes out to both sides, column by column: heads at the
//! top, then upper limbs, empty limb slots, lower limbs, and appendages
//! and extras at the bottom. A trunk box is as tall as what hangs from it.
//! Bodies have no limb cap, so a body that doesn't fit is packed tighter,
//! then drawn with smaller boxes, and after that it scrolls.
//!
//! `picture` works the boxes out from `Body::rows` alone (no window), so
//! the tests can check that none is missing, overlaps or can't be reached.

use std::cell::Cell as StdCell;

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::body_screen::{hp_color, scrollbar_thumb, text_width, LEFT_W, LEFT_X, LIST_TOP, TARGET_BG};
use super::*;
use crate::body::{Body, BodyRow, Category, LimbPos, PartId};
use crate::items::ALL_GEAR;

/// What the body screen's left column shows.
#[derive(Clone, Copy, Debug, Default, PartialEq, Eq)]
pub(crate) enum View {
    #[default]
    List,
    /// Every body slot, filled or empty.
    Limbs,
    /// Every place gear can go.
    Gear,
}

impl View {
    pub(crate) const ALL: [View; 3] = [View::List, View::Limbs, View::Gear];

    fn title(self) -> &'static str {
        match self {
            View::List => "Body list",
            View::Limbs => "Limb slots",
            View::Gear => "Gear slots",
        }
    }

    pub(crate) fn next(self) -> View {
        match self {
            View::List => View::Limbs,
            View::Limbs => View::Gear,
            View::Gear => View::List,
        }
    }

    /// The view the body screen was last left in, which it opens in again
    /// (until the game is closed).
    pub(crate) fn last() -> View {
        LAST.with(StdCell::get)
    }

    pub(crate) fn remember(self) {
        LAST.with(|l| l.set(self));
    }
}

thread_local! {
    static LAST: StdCell<View> = const { StdCell::new(View::List) };
}

// Sizes in px. GUESS: at the default window a human fits with room to
// spare, five boxes across.
const GAP_X: f32 = 18.0;
const GAP_Y: f32 = 6.0;
/// Between two trunk boxes.
const GAP_TRUNK: f32 = 14.0;
const MIN_BOX_W: f32 = 104.0;
const MAX_BOX_W: f32 = 160.0;
const FONT: f32 = 16.0;
const LINE_H: f32 = 18.0;
const PAD: f32 = 5.0;

/// A place on a part for gear.
#[derive(Clone, Debug, PartialEq)]
pub(crate) struct GearSlot {
    /// "hand", "ammo", "armour" or "ring".
    pub what: &'static str,
    /// What is in it, with its colour.
    pub gear: Option<(String, Color)>,
    /// What is in it, counted as U, D and the digit keys do
    /// (`body_screen::on_part`: filled places in this order).
    pub pick: usize,
}

/// Whether some gear in the game goes in the armour place (or the ring
/// place, for `ring`) of part `id`. Goes by the gear itself
/// (`Body::wear_check`): an extra only takes a tail sheath or wing guard.
fn wears(body: &Body, id: PartId, ring: bool) -> bool {
    body.part(id).is_some_and(|p| {
        ALL_GEAR.iter().filter_map(|d| d.armour).any(|a| {
            a.ring == ring
                && a.fits == p.category()
                && p.def.size >= a.min_size
                && a.fits_name.is_none_or(|w| p.name().contains(w))
        })
    })
}

/// Every place for gear on part `id`, in `on_part`'s order.
pub(crate) fn gear_slots(body: &Body, id: PartId) -> Vec<GearSlot> {
    let mut out: Vec<GearSlot> = Vec::new();
    let Some(part) = body.part(id) else { return out };
    let mut pick = 0;
    let mut add = |what, gear: Option<(String, Color)>| {
        let filled = gear.is_some();
        out.push(GearSlot { what, gear, pick });
        pick += usize::from(filled);
    };
    let named = |g: &Gear| (g.label(), item_ui::gear_color(g));
    for grip in body.grips_of(id) {
        let main = grip.hands.first() == Some(&id);
        let (label, color) = named(&grip.gear);
        add("hand", Some((if main { label } else { format!("+ {label}") }, color)));
        if main && grip.gear.def.launcher.is_some() {
            add("ammo", grip.gear.loaded.as_deref().map(named));
        }
    }
    if body.is_hand(id) && !body.hand_is_full(id) {
        add("hand", None);
    }
    if part.armour.is_some() || wears(body, id, false) {
        add("armour", part.armour.as_ref().map(named));
    }
    if part.ring.is_some() || wears(body, id, true) {
        add("ring", part.ring.as_ref().map(named));
    }
    out
}

/// One box of a picture.
#[derive(Clone, Debug)]
pub(crate) struct SlotBox {
    /// Its row in `Body::rows`.
    pub row: usize,
    /// Where it is, from the picture's top left.
    pub rect: Rect,
    /// Columns right (or, negative, left) of the trunk.
    pub col: i32,
    /// The box it hangs from (index into `Picture::boxes`).
    pub parent: Option<usize>,
    /// Gear picture: its places for gear.
    pub gear: Vec<GearSlot>,
}

#[derive(Clone, Debug, Default)]
pub(crate) struct Picture {
    pub boxes: Vec<SlotBox>,
    pub w: f32,
    pub h: f32,
    /// One line a box instead of two.
    compact: bool,
}

/// How tightly a picture is packed.
#[derive(Clone, Copy)]
struct Fit {
    /// Left and right limbs of a pair start level.
    level: bool,
    compact: bool,
}

/// A row of the body with what hangs from it, before it has a place.
struct Node {
    row: usize,
    h: f32,
    group: usize,
    /// A head or structural part (not an empty slot).
    trunk: bool,
    structural: bool,
    kids: Vec<Node>,
    gear: Vec<GearSlot>,
}

impl Node {
    /// Boxes in it, itself included.
    fn count(&self) -> usize {
        1 + self.kids.iter().map(Node::count).sum::<usize>()
    }

    /// Columns it takes, itself included.
    fn columns(&self) -> i32 {
        1 + self.kids.iter().map(Node::columns).max().unwrap_or(0)
    }

    /// Height of the box or of what hangs from it, whichever is more.
    fn height(&self) -> f32 {
        self.h.max(stack_height(&self.kids))
    }
}

fn stack_height(nodes: &[Node]) -> f32 {
    nodes.iter().map(Node::height).sum::<f32>() + GAP_Y * nodes.len().saturating_sub(1) as f32
}

/// Where a side box goes, top to bottom: heads, torsos, upper limbs, empty
/// limb slots, lower limbs, then appendages and extras.
fn group(body: &Body, row: &BodyRow) -> usize {
    let (kind, pos) = match *row {
        BodyRow::Part { id, .. } => (body.part(id).map(|p| p.category()), body.part(id).map(|p| p.pos)),
        BodyRow::EmptySlot { holder, slot, .. } => (body.slot_kind(holder, slot), None),
    };
    match (kind, pos) {
        (Some(Category::Head), _) => 0,
        (Some(Category::Structural), _) => 1,
        (Some(Category::Limb), Some(LimbPos::Upper)) => 2,
        (Some(Category::Limb), None) => 3,
        (Some(Category::Limb), Some(LimbPos::Lower)) => 4,
        _ => 5,
    }
}

/// The nodes for `rows[*at..]` no shallower than `depth`.
fn nodes(body: &Body, rows: &[BodyRow], at: &mut usize, depth: usize, view: View, fit: Fit) -> Vec<Node> {
    let mut out = Vec::new();
    while let Some(row) = rows.get(*at).filter(|r| r.depth() >= depth) {
        let i = *at;
        *at += 1;
        let kids = nodes(body, rows, at, row.depth() + 1, view, fit);
        let part = row.part_id().and_then(|id| body.part(id));
        let gear =
            if view == View::Gear { part.map(|p| gear_slots(body, p.id)).unwrap_or_default() } else { Vec::new() };
        // The gear picture only has parts that take gear, and those that
        // join them to the rest.
        if view == View::Gear && gear.is_empty() && kids.is_empty() {
            continue;
        }
        let lines = match (view, fit.compact) {
            (View::Gear, _) => 1 + gear.len(),
            (_, true) => 1,
            (_, false) => 2,
        };
        let kind = part.map(|p| p.category());
        out.push(Node {
            row: i,
            h: lines as f32 * LINE_H + PAD,
            group: group(body, row),
            trunk: matches!(kind, Some(Category::Head | Category::Structural)),
            structural: kind == Some(Category::Structural),
            kids,
            gear,
        });
    }
    out
}

/// A trunk box and what hangs to its left and right, each with its top
/// measured from the band's.
struct Band {
    node: Node,
    sides: [Vec<(f32, Node)>; 2],
    h: f32,
}

/// Split `root` into its trunk: from the head down, always on to the
/// torso with the most hanging from it.
fn bands(root: Node, fit: Fit, out: &mut Vec<Band>) {
    let mut node = root;
    let next = (0..node.kids.len())
        .filter(|&i| node.trunk && node.kids[i].structural)
        .max_by_key(|&i| (node.kids[i].count(), std::cmp::Reverse(i)))
        .map(|i| node.kids.remove(i));
    let mut kids = std::mem::take(&mut node.kids);
    kids.sort_by_key(|k| k.group);
    let mut sides = [Vec::new(), Vec::new()];
    // The next free height on the left and on the right.
    let mut free = [0.0f32; 2];
    let mut last = None;
    let mut in_group = 0;
    for kid in kids {
        if last != Some(kid.group) {
            (last, in_group) = (Some(kid.group), 0);
        }
        let side = if fit.level {
            // Pairs: left, then right level with it.
            if in_group % 2 == 0 {
                free = [free[0].max(free[1]); 2];
            }
            in_group % 2
        } else {
            usize::from(free[1] < free[0])
        };
        in_group += 1;
        let h = kid.height();
        sides[side].push((free[side], kid));
        free[side] += h + GAP_Y;
    }
    let h = node.h.max(free[0].max(free[1]) - GAP_Y);
    out.push(Band { node, sides, h });
    if let Some(n) = next {
        bands(n, fit, out);
    }
}

/// Column width, and the trunk's distance from the left edge in columns.
struct Columns {
    w: f32,
    left: i32,
}

impl Columns {
    fn x(&self, col: i32) -> f32 {
        (col + self.left) as f32 * (self.w + GAP_X)
    }
}

/// Place a side node and what hangs from it, further out, in the space
/// from `top` down.
fn place(node: Node, top: f32, col: i32, parent: usize, cols: &Columns, out: &mut Vec<SlotBox>) {
    let full = node.height();
    let rect = Rect::new(cols.x(col), top + (full - node.h) / 2.0, cols.w, node.h);
    let me = out.len();
    let mut y = top + (full - stack_height(&node.kids)) / 2.0;
    out.push(SlotBox { row: node.row, rect, col, parent: Some(parent), gear: node.gear });
    for kid in node.kids {
        let h = kid.height();
        place(kid, y, col + col.signum(), me, cols, out);
        y += h + GAP_Y;
    }
}

fn lay_out(body: &Body, rows: &[BodyRow], view: View, w: f32, fit: Fit) -> Picture {
    let mut all = Vec::new();
    // Every separate piece of the body gets its own trunk, one below the
    // other (there is only one unless something is very wrong).
    let mut starts = Vec::new();
    for root in nodes(body, rows, &mut 0, 0, view, fit) {
        starts.push(all.len());
        bands(root, fit, &mut all);
    }
    let out_to = |side: usize| all.iter().flat_map(|b| &b.sides[side]).map(|(_, n)| n.columns()).max().unwrap_or(0);
    let (left, right) = (out_to(0), out_to(1));
    let n = (left + right + 1) as f32;
    let cols = Columns { w: ((w - (n - 1.0) * GAP_X) / n).clamp(MIN_BOX_W, MAX_BOX_W).floor(), left };
    let mut boxes: Vec<SlotBox> = Vec::new();
    let mut y = 0.0;
    let mut above = None;
    for (i, band) in all.into_iter().enumerate() {
        if starts.contains(&i) {
            above = None;
        }
        let me = boxes.len();
        boxes.push(SlotBox {
            row: band.node.row,
            rect: Rect::new(cols.x(0), y, cols.w, band.h),
            col: 0,
            parent: above,
            gear: band.node.gear,
        });
        for (side, col) in band.sides.into_iter().zip([-1, 1]) {
            for (top, node) in side {
                place(node, y + top, col, me, &cols, &mut boxes);
            }
        }
        above = Some(me);
        y += band.h + GAP_TRUNK;
    }
    Picture { boxes, w: n * cols.w + (n - 1.0) * GAP_X, h: (y - GAP_TRUNK).max(0.0), compact: fit.compact }
}

/// The picture of `body` (whose `Body::rows` are `rows`) for a space `w` x
/// `h` px: the roomiest that fits its height, else the tightest.
pub(crate) fn picture(body: &Body, rows: &[BodyRow], view: View, w: f32, h: f32) -> Picture {
    let level = lay_out(body, rows, view, w, Fit { level: true, compact: false });
    if level.h <= h {
        return level;
    }
    let packed = lay_out(body, rows, view, w, Fit { level: false, compact: false });
    // Gear boxes have a line for each place already.
    if packed.h <= h || view == View::Gear {
        return packed;
    }
    lay_out(body, rows, view, w, Fit { level: false, compact: true })
}

/// An arrow key.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
pub(crate) enum Way {
    Up,
    Down,
    Left,
    Right,
}

impl Picture {
    /// The box of body row `row`.
    pub(crate) fn box_of(&self, row: usize) -> Option<usize> {
        self.boxes.iter().position(|b| b.row == row)
    }

    /// The row to select when `row` is selected: itself if it has a box
    /// (the gear picture leaves some out), else what it hangs from.
    pub(crate) fn shown_row(&self, rows: &[BodyRow], mut row: usize) -> usize {
        row = row.min(rows.len().saturating_sub(1));
        while self.box_of(row).is_none() {
            match rows[..row].iter().rposition(|r| r.depth() < rows[row].depth()) {
                Some(up) => row = up,
                None => return self.boxes.first().map_or(0, |b| b.row),
            }
        }
        row
    }

    /// The row selected by an arrow key from `row`. Up and down go through
    /// the boxes of a column and wrap around; left and right go to what
    /// the box hangs from or what hangs from it, else to the nearest box of
    /// the next column.
    pub(crate) fn step(&self, row: usize, way: Way) -> usize {
        let Some(at) = self.box_of(row) else { return row };
        let b = &self.boxes[at];
        let mid = |b: &SlotBox| b.rect.y + b.rect.h / 2.0;
        let dir = match way {
            Way::Up | Way::Down => {
                let mut col: Vec<&SlotBox> = self.boxes.iter().filter(|o| o.col == b.col).collect();
                col.sort_by(|a, b| a.rect.y.total_cmp(&b.rect.y));
                let i = col.iter().position(|o| o.row == row).unwrap_or(0);
                let n = col.len();
                return col[if way == Way::Up { (i + n - 1) % n } else { (i + 1) % n }].row;
            }
            Way::Left => -1,
            Way::Right => 1,
        };
        if b.col * dir < 0 {
            if let Some(p) = b.parent {
                return self.boxes[p].row;
            }
        }
        let near = |o: &&SlotBox| (mid(o) - mid(b)).abs();
        let next = || self.boxes.iter().filter(|o| o.col == b.col + dir);
        next()
            .filter(|o| o.parent == Some(at))
            .min_by(|a, b| near(a).total_cmp(&near(b)))
            .or_else(|| next().min_by(|a, b| near(a).total_cmp(&near(b))))
            .map_or(row, |o| o.row)
    }

    /// `pan` (how far the picture is scrolled) kept in range for a space
    /// `w` x `h` px.
    pub(crate) fn clamp_pan(&self, pan: (f32, f32), (w, h): (f32, f32)) -> (f32, f32) {
        (pan.0.min(self.w - w).max(0.0), pan.1.min(self.h - h).max(0.0))
    }

    /// The scroll that shows the box of `row`: `pan` moved as little as
    /// it takes, or with no `pan` yet, one with the box in the middle.
    pub(crate) fn pan_to(&self, row: usize, pan: Option<(f32, f32)>, (w, h): (f32, f32)) -> (f32, f32) {
        let Some(r) = self.box_of(row).map(|i| self.boxes[i].rect) else {
            return self.clamp_pan(pan.unwrap_or_default(), (w, h));
        };
        let axis = |pan: Option<f32>, at: f32, len: f32, space: f32| match pan {
            None => at + len / 2.0 - space / 2.0,
            // A box longer than the space shows its start.
            Some(p) => p.max(at + len - space).min(at),
        };
        let to = (axis(pan.map(|p| p.0), r.x, r.w, w), axis(pan.map(|p| p.1), r.y, r.h, h));
        self.clamp_pan(to, (w, h))
    }

    /// The box under a point of the space, and which of its gear places
    /// (index into `SlotBox::gear`), if it is on one.
    fn hit(&self, x: f32, y: f32) -> Option<(usize, Option<usize>)> {
        let (i, b) = self.boxes.iter().enumerate().find(|(_, b)| b.rect.contains(vec2(x, y)))?;
        let line = ((y - text_top(b)) / LINE_H).floor() as i32 - 1;
        Some((i, usize::try_from(line).ok().filter(|&l| l < b.gear.len())))
    }

    /// The body row under the mouse and the gear place it is on.
    pub(crate) fn under_mouse(&self, pan: (f32, f32)) -> Option<(usize, Option<usize>)> {
        let (x, y, w, h) = space();
        if !mouse_in(x, y, w, h) {
            return None;
        }
        let (ox, oy) = self.origin(pan);
        let (mx, my) = mouse_position();
        self.hit(mx - ox, my - oy).map(|(i, slot)| (self.boxes[i].row, slot))
    }

    /// Where the picture's top left goes on screen: scrolled by `pan`, or
    /// centred the ways it fits.
    fn origin(&self, pan: (f32, f32)) -> (f32, f32) {
        let (x, y, w, h) = space();
        let pan = self.clamp_pan(pan, (w, h));
        let at = |start: f32, space: f32, len: f32, pan: f32| (start + ((space - len) / 2.0).max(0.0) - pan).floor();
        (at(x, w, self.w, pan.0), at(y, h, self.h, pan.1))
    }
}

/// Top of a box's first line: its text is centred up and down.
fn text_top(b: &SlotBox) -> f32 {
    let lines = if b.gear.is_empty() { 0 } else { 1 + b.gear.len() };
    b.rect.y + (b.rect.h - lines as f32 * LINE_H) / 2.0
}

/// The space for a picture on screen: left, top, width, height.
pub(crate) fn space() -> (f32, f32, f32, f32) {
    let bottom = body_screen::stats_top() - 14.0 - tutorial_box::reserved();
    (LEFT_X, LIST_TOP + 4.0, LEFT_W - 12.0, (bottom - LIST_TOP - 4.0).max(LINE_H * 3.0))
}

// ---- The headings ----

const TAB_GAP: f32 = 8.0;

/// Each view's heading at the top of the left column.
fn tabs() -> [(View, Rect); 3] {
    let mut x = LEFT_X - 4.0;
    View::ALL.map(|v| {
        let r = Rect::new(x, 11.0, text_width(v.title()) + 16.0, 26.0);
        x += r.w + TAB_GAP;
        (v, r)
    })
}

/// The view whose heading is under the mouse.
pub(crate) fn tab_under_mouse() -> Option<View> {
    tabs().into_iter().find(|(_, r)| mouse_in(r.x, r.y, r.w, r.h)).map(|(v, _)| v)
}

/// Draw the headings with `view` marked; returns the x after them.
pub(crate) fn draw_tabs(view: View) -> f32 {
    let mut end = LEFT_X;
    for (v, r) in tabs() {
        if v == view {
            draw_rectangle(r.x, r.y, r.w, r.h, SELECT_BG);
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, HIGHLIGHT);
        } else {
            if mouse_in(r.x, r.y, r.w, r.h) {
                draw_rectangle(r.x, r.y, r.w, r.h, HOVER_COLOR);
            }
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, BORDER_FAINT);
        }
        body_screen::text_at(v.title(), r.x + 8.0, 30.0, if v == view { HIGHLIGHT } else { TEXT_COLOR });
        end = r.x + r.w;
    }
    end
}

// ---- Drawing ----

/// Outline of a slot by the kind of part it takes. GUESS.
fn kind_color(kind: Option<Category>) -> Color {
    match kind {
        Some(Category::Head) => Color::new(0.88, 0.74, 0.42, 1.0),
        Some(Category::Structural) => Color::new(0.80, 0.56, 0.46, 1.0),
        Some(Category::Limb) => Color::new(0.48, 0.68, 0.92, 1.0),
        Some(Category::Appendage) => Color::new(0.45, 0.78, 0.68, 1.0),
        Some(Category::Extra) => Color::new(0.78, 0.58, 0.86, 1.0),
        None => PANEL_BORDER,
    }
}

fn faint(c: Color, a: f32) -> Color {
    Color::new(c.r, c.g, c.b, a)
}

/// The line over a picture: how many slots there are and are filled.
pub(crate) fn caption(body: &Body, rows: &[BodyRow], view: View) -> String {
    let (what, total, filled) = if view == View::Gear {
        let slots: Vec<GearSlot> = body.parts.iter().flat_map(|p| gear_slots(body, p.id)).collect();
        ("gear slot", slots.len(), slots.iter().filter(|s| s.gear.is_some()).count())
    } else {
        ("slot", rows.len(), rows.iter().filter(|r| r.part_id().is_some()).count())
    };
    let s = if total == 1 { "" } else { "s" };
    format!("{total} {what}{s}: {filled} filled, {} empty", total - filled)
}

/// What the screen has picked, for `draw`.
pub(crate) struct Picked<'a> {
    pub row: usize,
    /// Which of the selected part's gear U and D act on.
    pub gear: usize,
    /// Rows to highlight: where the focused thing can go.
    pub targets: &'a [usize],
}

/// Outline of an empty slot: dashes.
fn dashed(r: Rect, color: Color) {
    const DASH: f32 = 5.0;
    let line = |x: f32, y: f32, len: f32, across: bool| {
        let mut at = 0.0;
        while at < len {
            let l = DASH.min(len - at);
            let (w, h) = if across { (l, 1.0) } else { (1.0, l) };
            draw_rectangle(if across { x + at } else { x }, if across { y } else { y + at }, w, h, color);
            at += 2.0 * DASH;
        }
    };
    line(r.x, r.y, r.w, true);
    line(r.x, r.y + r.h - 1.0, r.w, true);
    line(r.x, r.y, r.h, false);
    line(r.x + r.w - 1.0, r.y, r.h, false);
}

/// `text` cut to `w` px and centred in the box at baseline `y`.
fn centred(text: &str, r: Rect, y: f32, color: Color) {
    let text = clip_text(text, r.w - 2.0 * PAD, FONT);
    let w = measure_text(&text, None, FONT as u16, 1.0).width;
    draw_text(&text, (r.x + (r.w - w) / 2.0).floor(), y, FONT, color);
}

/// Draw the picture in the left column. Call it before the rest of the
/// screen: a picture that scrolls is trimmed by painting over its edges.
pub(crate) fn draw(body: &Body, rows: &[BodyRow], view: View, pic: &Picture, pan: (f32, f32), picked: &Picked) {
    let (sx, sy, sw, sh) = space();
    let pan = pic.clamp_pan(pan, (sw, sh));
    let (ox, oy) = pic.origin(pan);
    let on_screen = |r: Rect| Rect::new(r.x + ox, r.y + oy, r.w, r.h);
    let hover = pic.under_mouse(pan);

    for b in &pic.boxes {
        let Some(p) = b.parent.map(|p| &pic.boxes[p]) else { continue };
        let (r, pr) = (on_screen(b.rect), on_screen(p.rect));
        let y = (r.y + r.h / 2.0).floor();
        if b.col == 0 {
            draw_line(r.x + r.w / 2.0, pr.y + pr.h, r.x + r.w / 2.0, r.y, 2.0, PANEL_BORDER);
            continue;
        }
        let (from, to) = if b.col < 0 { (pr.x, r.x + r.w) } else { (pr.x + pr.w, r.x) };
        if p.col == 0 {
            // Trunk boxes are as tall as what hangs from them.
            draw_line(from, y, to, y, 2.0, PANEL_BORDER);
        } else {
            let (mid, py) = (((from + to) / 2.0).floor(), (pr.y + pr.h / 2.0).floor());
            draw_line(from, py, mid, py, 2.0, PANEL_BORDER);
            draw_line(mid, py, mid, y, 2.0, PANEL_BORDER);
            draw_line(mid, y, to, y, 2.0, PANEL_BORDER);
        }
    }

    for b in &pic.boxes {
        let r = on_screen(b.rect);
        if r.y > sy + sh || r.y + r.h < sy || r.x > sx + sw || r.x + r.w < sx {
            continue;
        }
        let row = &rows[b.row];
        let part = row.part_id().and_then(|id| body.part(id));
        let kind = match *row {
            BodyRow::EmptySlot { holder, slot, .. } => body.slot_kind(holder, slot),
            BodyRow::Part { .. } => part.map(|p| p.category()),
        };
        let selected = b.row == picked.row;
        let target = picked.targets.contains(&b.row);
        let color = kind_color(kind);
        draw_rectangle(r.x, r.y, r.w, r.h, if part.is_some() { faint(color, 0.10) } else { BLACK });
        if target {
            draw_rectangle(r.x, r.y, r.w, r.h, TARGET_BG);
        }
        if selected {
            draw_rectangle(r.x, r.y, r.w, r.h, SELECT_BG);
        } else if hover.is_some_and(|(row, _)| row == b.row) {
            draw_rectangle(r.x, r.y, r.w, r.h, HOVER_COLOR);
        }
        if selected {
            draw_rectangle_lines(r.x - 1.0, r.y - 1.0, r.w + 2.0, r.h + 2.0, 4.0, HIGHLIGHT);
        } else if target {
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 3.0, GOOD_COLOR);
        } else if part.is_some() {
            draw_rectangle_lines(r.x, r.y, r.w, r.h, 2.0, color);
        } else {
            dashed(r, faint(color, 0.8));
        }

        let kind_name = match (kind, part) {
            (_, Some(p)) if p.off_word().is_some() => p.off_word().unwrap_or_default().to_string(),
            (Some(Category::Limb), Some(p)) => format!("{} limb", p.pos.name()),
            (Some(k), _) => k.name().to_string(),
            (None, _) => String::new(),
        };
        let lines = if view == View::Gear { 1 + b.gear.len() } else { 2 - usize::from(pic.compact) };
        let base = |line: usize| (r.y + (r.h - lines as f32 * LINE_H) / 2.0 + (line as f32 + 0.75) * LINE_H).floor();
        let Some(part) = part else {
            if pic.compact {
                centred(&format!("({kind_name})"), r, base(0), faint(color, 0.8));
            } else {
                centred("empty", r, base(0), DIM_TEXT);
                centred(&kind_name, r, base(1), faint(color, 0.8));
            }
            continue;
        };
        // Red for a disabled part whatever its element: a compact box has
        // no room for the word.
        let name_color = match (selected, part.off_word().is_some()) {
            (false, true) => ENEMY_COLOR,
            (true, _) => part_color(part, HIGHLIGHT),
            (false, false) => part_color(part, TEXT_COLOR),
        };
        if view == View::Gear {
            centred(part.name(), r, base(0), part_color(part, if selected { HIGHLIGHT } else { DIM_TEXT }));
            for (i, slot) in b.gear.iter().enumerate() {
                let y = base(i + 1);
                let nothing = format!("no {}", slot.what);
                match &slot.gear {
                    Some((label, c)) => {
                        if selected && slot.pick == picked.gear {
                            draw_rectangle(r.x + 3.0, y - 0.75 * LINE_H, r.w - 6.0, LINE_H, faint(HIGHLIGHT, 0.18));
                        }
                        centred(label, r, y, *c);
                    }
                    None => centred(if slot.what == "hand" { "empty hand" } else { &nothing }, r, y, DIM_TEXT),
                }
            }
            continue;
        }
        centred(part.name(), r, base(0), name_color);
        if pic.compact {
            continue;
        }
        // "upper limb 12/12"; "upper 12/12" or just the HP when that is
        // too long.
        let hp = format!("{}/{}", part.hp, part.max_hp());
        let width = |s: &str| measure_text(s, None, FONT as u16, 1.0).width;
        let short = kind_name.split(' ').next().unwrap_or_default();
        let kind = [kind_name.as_str(), short].into_iter().find(|k| width(k) + 8.0 + width(&hp) <= r.w - 2.0 * PAD);
        let kind_w = kind.map_or(0.0, |k| width(k) + 8.0);
        let x = (r.x + (r.w - kind_w - width(&hp)) / 2.0).floor();
        if let Some(k) = kind {
            draw_text(k, x, base(1), FONT, color);
        }
        draw_text(&hp, (x + kind_w).floor(), base(1), FONT, hp_color(part));
    }

    // Trim what is scrolled past the edges, and show how far it goes.
    if pic.w <= sw && pic.h <= sh {
        return;
    }
    draw_rectangle(0.0, 0.0, screen_width(), sy - 2.0, PANEL_BG);
    draw_rectangle(0.0, sy + sh + 2.0, screen_width(), screen_height() - sy - sh - 2.0, PANEL_BG);
    draw_rectangle(0.0, 0.0, sx - 2.0, screen_height(), PANEL_BG);
    draw_rectangle(sx + sw + 2.0, 0.0, screen_width() - sx - sw - 2.0, screen_height(), PANEL_BG);
    draw_rectangle_lines(0.0, 0.0, screen_width(), screen_height(), 2.0, PANEL_BORDER);
    let bar = |across: bool, space: f32, len: f32, pan: f32| {
        if len <= space {
            return;
        }
        let (off, thumb) = scrollbar_thumb(pan as usize, len as usize, space as usize, space);
        if across {
            draw_rectangle(sx + off, sy + sh + 4.0, thumb, 4.0, PANEL_BORDER);
        } else {
            draw_rectangle(sx + sw + 4.0, sy + off, 4.0, thumb, PANEL_BORDER);
        }
    };
    bar(false, sh, pic.h, pan.1);
    bar(true, sw, pic.w, pan.0);
}

#[cfg(test)]
mod tests {
    use std::collections::HashSet;

    use super::*;
    use crate::body::{human, IdGen, HUMAN_ARM, HUMAN_HAND, HUMAN_LEG};
    use crate::game::{Game, Species};
    use crate::items::{ARROWS, GREATSWORD, HELMET, SHORTBOW};
    use crate::test_util::{all_of, heads};

    /// The left column at the default window size, near enough.
    const W: f32 = 728.0;
    const H: f32 = 430.0;

    /// Every body worth drawing: all species, random starting bodies, and
    /// starting bodies with many slots bought all over them.
    fn bodies() -> Vec<Body> {
        let mut out: Vec<Body> = Species::ALL.iter().map(|s| s.body(&mut IdGen::default())).collect();
        for seed in 0..60 {
            let mut body = Game::new(seed).player().body.clone();
            out.push(body.clone());
            let kinds = [Category::Limb, Category::Head, Category::Structural, Category::Appendage];
            for n in 0..30 {
                let id = body.parts[n * 7 % body.parts.len()].id;
                let _ = body.grow_slot(id, kinds[(n + seed as usize) % 4]);
            }
            out.push(body);
        }
        out
    }

    #[test]
    fn every_slot_has_one_box_and_none_overlap() {
        for body in bodies() {
            let rows = body.rows();
            for view in [View::Limbs, View::Gear] {
                let pic = picture(&body, &rows, view, W, H);
                let shown: HashSet<usize> = pic.boxes.iter().map(|b| b.row).collect();
                assert_eq!(shown.len(), pic.boxes.len(), "a row drawn twice");
                for (i, row) in rows.iter().enumerate() {
                    let wanted = match (view, row.part_id()) {
                        (View::Gear, None) => false,
                        (View::Gear, Some(id)) => !gear_slots(&body, id).is_empty(),
                        _ => true,
                    };
                    assert!(!wanted || shown.contains(&i), "{view:?}: row {i} is missing");
                }
                for (i, a) in pic.boxes.iter().enumerate() {
                    assert!(
                        a.rect.x >= 0.0
                            && a.rect.y >= 0.0
                            && a.rect.x + a.rect.w <= pic.w + 0.5
                            && a.rect.y + a.rect.h <= pic.h + 0.5
                    );
                    for b in &pic.boxes[..i] {
                        assert!(!a.rect.overlaps(&b.rect), "{view:?}: rows {} and {} overlap", a.row, b.row);
                    }
                }
            }
        }
    }

    #[test]
    fn the_arrow_keys_reach_every_box() {
        for body in bodies() {
            let rows = body.rows();
            for view in [View::Limbs, View::Gear] {
                let pic = picture(&body, &rows, view, W, H);
                let Some(first) = pic.boxes.first() else { continue };
                let mut seen = HashSet::from([first.row]);
                let mut todo = vec![first.row];
                while let Some(row) = todo.pop() {
                    for way in [Way::Up, Way::Down, Way::Left, Way::Right] {
                        let to = pic.step(row, way);
                        if seen.insert(to) {
                            todo.push(to);
                        }
                    }
                }
                assert_eq!(seen.len(), pic.boxes.len(), "{view:?}: {} parts", body.parts.len());
            }
        }
    }

    #[test]
    fn a_human_stands_upright_and_fits() {
        let body = human(&mut IdGen::default());
        let rows = body.rows();
        let pic = picture(&body, &rows, View::Limbs, W, H);
        assert!(pic.w <= W && pic.h <= H && !pic.compact);
        let at = |id: PartId| pic.boxes.iter().find(|b| rows[b.row].part_id() == Some(id)).unwrap();
        let head = at(heads(&body)[0]);
        assert_eq!((head.col, head.rect.y), (0, 0.0));
        let (arms, legs, hands) = (all_of(&body, &HUMAN_ARM), all_of(&body, &HUMAN_LEG), all_of(&body, &HUMAN_HAND));
        for pair in [&arms, &legs, &hands] {
            let (a, b) = (at(pair[0]), at(pair[1]));
            assert_eq!((a.col, a.rect.y), (-b.col, b.rect.y), "one each side, level");
        }
        assert!(at(arms[0]).rect.y < at(legs[0]).rect.y);
        assert_eq!(at(hands[0]).col.abs(), 2);
        // Right from the left hand: arm, torso, and out to the other side.
        let hand = pic.boxes.iter().find(|b| b.col == -2).unwrap().row;
        let cols: Vec<i32> = (0..4)
            .scan(hand, |row, _| {
                *row = pic.step(*row, Way::Right);
                Some(pic.boxes[pic.box_of(*row).unwrap()].col)
            })
            .collect();
        assert_eq!(cols, [-1, 0, 1, 2]);
    }

    #[test]
    fn gear_slots_follow_the_body() {
        let mut ids = IdGen::default();
        let mut body = human(&mut ids);
        let (head, hands) = (heads(&body)[0], body.hands());
        let places = |body: &Body, id| {
            gear_slots(body, id).into_iter().map(|s| (s.what, s.gear.map(|g| g.0))).collect::<Vec<_>>()
        };
        assert_eq!(places(&body, head), [("armour", None)]);
        assert_eq!(places(&body, hands[0]), [("hand", None), ("armour", None), ("ring", None)]);
        let foot =
            body.parts.iter().find(|p| p.category() == Category::Appendage && !hands.contains(&p.id)).unwrap().id;
        assert_eq!(places(&body, foot), [("armour", None), ("ring", None)]);

        body.wear(head, Gear::new(ids.next(), &HELMET)).unwrap();
        body.hold(hands[0], Gear::new(ids.next(), &GREATSWORD)).unwrap();
        assert_eq!(places(&body, head), [("armour", Some("helmet".to_string()))]);
        assert_eq!(places(&body, hands[0])[0], ("hand", Some("greatsword".to_string())));
        assert_eq!(places(&body, hands[1])[0], ("hand", Some("+ greatsword".to_string())));

        // A launcher has a place for ammo, on its main hand.
        let mut bow = Gear::new(ids.next(), &SHORTBOW);
        bow.loaded = Some(Box::new(Gear::new(ids.next(), &ARROWS)));
        body.hold(hands[0], bow).unwrap();
        assert_eq!(places(&body, hands[0])[1], ("ammo", Some("8 arrows".to_string())));
        assert!(places(&body, hands[1]).iter().all(|p| p.0 != "ammo"));
    }

    #[test]
    fn a_gear_place_takes_exactly_what_fits_the_part() {
        // Every worn piece of gear that fits a part has a place on it.
        for body in bodies() {
            for p in &body.parts {
                let places: Vec<&str> = gear_slots(&body, p.id).iter().map(|s| s.what).collect();
                for (what, ring) in [("armour", false), ("ring", true)] {
                    let fits = ALL_GEAR
                        .iter()
                        .filter(|d| d.armour.is_some_and(|a| a.ring == ring))
                        .any(|d| body.wear_check(p.id, &Gear::new(1, d)).is_ok());
                    assert_eq!(places.contains(&what), fits, "{what} on {}", p.name());
                }
            }
        }
    }

    #[test]
    fn a_row_left_out_of_the_gear_picture_selects_what_it_hangs_from() {
        let mut body = human(&mut IdGen::default());
        let torso = body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
        body.grow_slot(torso, Category::Limb).unwrap();
        let rows = body.rows();
        let empty = rows
            .iter()
            .position(|r| matches!(r, BodyRow::EmptySlot { holder, .. } if *holder == torso))
            .expect("the slot just grown");
        let pic = picture(&body, &rows, View::Gear, W, H);
        assert_eq!(rows[pic.shown_row(&rows, empty)].part_id(), Some(torso));
        let pic = picture(&body, &rows, View::Limbs, W, H);
        assert_eq!(pic.shown_row(&rows, empty), empty);
    }

    #[test]
    fn scrolling_shows_the_selected_box() {
        let body = human(&mut IdGen::default());
        let rows = body.rows();
        let small = (150.0, 60.0);
        let pic = picture(&body, &rows, View::Limbs, small.0, small.1);
        let mut pan = None;
        for b in &pic.boxes {
            let p = pic.pan_to(b.row, pan, small);
            assert_eq!(p, pic.clamp_pan(p, small));
            assert!(b.rect.x >= p.0 && b.rect.x + b.rect.w <= p.0 + small.0);
            assert!(b.rect.y >= p.1 && (b.rect.h > small.1 || b.rect.y + b.rect.h <= p.1 + small.1));
            pan = Some(p);
        }
        // All of it fits: no scrolling.
        assert_eq!(pic.pan_to(0, Some((9.0, 9.0)), (5000.0, 5000.0)), (0.0, 0.0));
    }

    #[test]
    fn a_click_finds_the_gear_place() {
        let body = human(&mut IdGen::default());
        let pic = picture(&body, &body.rows(), View::Gear, W, H);
        let (i, b) = pic.boxes.iter().enumerate().find(|(_, b)| b.gear.len() == 3).expect("a hand");
        let hit = |line: f32| pic.hit(b.rect.x + 5.0, text_top(b) + line * LINE_H);
        assert_eq!(hit(0.5), Some((i, None)), "the part's name");
        assert_eq!(hit(1.5), Some((i, Some(0))));
        assert_eq!(hit(3.5), Some((i, Some(2))));
        assert_eq!(pic.hit(-5.0, 0.0), None);
    }

    #[test]
    fn the_views_go_round() {
        assert_eq!(View::ALL.map(View::next), [View::Limbs, View::Gear, View::List]);
    }
}
