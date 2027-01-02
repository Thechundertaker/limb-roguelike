//! The sidebar to the right of the map: run stats, your body at a glance,
//! your gear, and what is under the mouse or in view.
//!
//! It is a list of sections (`prefs::Section`) that the player can put in
//! any order or hide ("Customise UI" in the main menu). Four of them are
//! lists that share whatever height the rest leaves (`Rows::share`), each
//! cut to fit; the parts list drops healthy parts first. The keys line
//! sits at the bottom when it is the last section.

mod creature_lines;
pub(in crate::ui) use creature_lines::*;

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text};

use super::prefs::{Prefs, Section};
use super::*;
use crate::body::{Body, BodyRow, Category};
use crate::consumables::Consumable;
use crate::game::feeding::fed_text;
use crate::game::floor_ui::StairsState;
use crate::game::special_rooms::Prize;
use crate::game::statues::WAKE_REACH;
use crate::game::{fmt_points, Actor, Game, RangedInfo, Temperament};
use crate::map::{distance, Tile};
use crate::mutate::Role;
use crate::theme::Home;

const PAD: f32 = 10.0;
const FONT: f32 = 18.0;
const LINE_H: f32 = 18.0;
const HEADING_FONT: f32 = 20.0;
const INDENT: f32 = 10.0;
/// "Floor 3: Flooded"; the arena has no theme to name.
fn floor_title(game: &Game) -> String {
    match game.arena {
        true => format!("Floor {}", game.depth),
        false if game.alien_fights.now.is_some() => format!("Past floor {}: {}", game.depth, game.theme.name()),
        false => format!("Floor {}: {}", game.depth, game.theme.name()),
    }
}

/// Gap between sections.
const GAP: f32 = 8.0;
/// Where the first row starts.
const TOP: f32 = 2.0;
/// Rows the parts list keeps even when the hover panel is large.
const MIN_PART_ROWS: usize = 4;
/// Rows the hover panel gets first when there is too little room for
/// everything, so pointing at a creature always shows its name and the V
/// key. GUESS.
const MIN_HOVER_ROWS: usize = 3;
const MAX_FLOOR_ITEMS: usize = 4;
/// Most rows the gear section takes before the parts list and hover panel
/// share the rest. GUESS: two hands' weapons, a couple of armour pieces and
/// a line of ranged options.
const MAX_GEAR_ROWS: usize = 6;
/// Most rows the "In range of you" section takes. GUESS.
const MAX_THREAT_ROWS: usize = 4;
/// Most mutation changes named for a hovered creature before "+N more",
/// and the most rows they take. GUESS: the biggest changes come first
/// and the hover panel is short of rows.
const MAX_CHANGES: usize = 3;
const MAX_CHANGE_ROWS: usize = 2;

/// Most heads given a health bar of their own; the most hurt come first.
/// GUESS: a hydra's would fill the sidebar.
const MAX_HEAD_BARS: usize = 4;

const WARN_COLOR: Color = Color::new(0.95, 0.8, 0.3, 1.0);

/// One line of sidebar text: coloured segments drawn left to right.
struct Line {
    indent: f32,
    segs: Vec<(String, Color)>,
    /// Drawn right-aligned at the end of the line.
    right: Option<(String, Color)>,
    /// A health bar this full between the text and `right`.
    bar: Option<f32>,
}

impl Line {
    fn new(text: impl Into<String>, color: Color) -> Line {
        Line { indent: 0.0, segs: vec![(text.into(), color)], right: None, bar: None }
    }

    fn segs(segs: Vec<(String, Color)>) -> Line {
        Line { indent: 0.0, segs, right: None, bar: None }
    }

    fn indented(mut self, depth: usize) -> Line {
        self.indent = depth as f32 * INDENT;
        self
    }

    fn with_right(mut self, text: impl Into<String>, color: Color) -> Line {
        self.right = Some((text.into(), color));
        self
    }
}

fn text_w(s: &str) -> f32 {
    measure_text(s, None, FONT as u16, 1.0).width
}

/// Green, yellow or red for a 0..=1 ratio where high is good.
fn ratio_color(r: f32) -> Color {
    if r > 0.66 {
        GOOD_COLOR
    } else if r > 0.33 {
        WARN_COLOR
    } else {
        ENEMY_COLOR
    }
}

fn hp_color(hp: i32, max: i32) -> Color {
    ratio_color(if max > 0 { hp as f32 / max as f32 } else { 0.0 })
}

fn hp_text(hp: i32, max: i32) -> String {
    format!("{hp}/{max}")
}

/// A section's heading, with what is said at the right edge of its row, so
/// that it costs no row of its own: the first of `notes` that fits beside the
/// heading (give them longest first).
struct Heading {
    text: String,
    notes: Vec<String>,
    color: Color,
}

impl Heading {
    fn new(text: impl Into<String>) -> Heading {
        Heading::with_notes(text, Vec::new(), DIM_TEXT)
    }

    fn with_notes(text: impl Into<String>, notes: Vec<String>, color: Color) -> Heading {
        Heading { text: text.into(), notes, color }
    }
}

/// One row of the sidebar.
enum Row {
    Heading(Heading),
    Line(Line),
    /// The keys line; `ruled` off from what is above it.
    Keys {
        ruled: bool,
    },
}

/// A section as it is drawn.
struct Block {
    /// Leave a gap above it.
    gap: bool,
    rows: Vec<Row>,
}

/// Where each row goes, by its bottom edge, from the top of the sidebar down
/// to `end`. What there is no room for in a small window is left out: from
/// the first row that doesn't fit, nothing more is placed.
fn place(blocks: Vec<Block>, end: f32) -> Vec<(f32, Row)> {
    let mut placed = Vec::new();
    let mut y = TOP;
    for block in blocks {
        if block.gap {
            y += GAP;
        }
        for row in block.rows {
            y += LINE_H;
            if y > end {
                return placed;
            }
            placed.push((y, row));
        }
    }
    placed
}

/// The column the sidebar's rows are drawn in.
struct Column {
    x0: f32,
    width: f32,
}

impl Column {
    /// Draw a row whose bottom edge is at `y`.
    fn draw(&self, y: f32, row: &Row) {
        match row {
            Row::Heading(heading) => self.heading(y, heading),
            Row::Line(line) => self.line(y, line),
            Row::Keys { ruled } => {
                if *ruled {
                    let top = y - LINE_H - 3.0;
                    draw_line(self.x0, top, self.x0 + self.width, top, 1.0, PANEL_BORDER);
                }
                self.keys(y);
            }
        }
    }

    fn heading(&self, y: f32, heading: &Heading) {
        let Heading { text, notes, color } = heading;
        draw_text(text, self.x0, y - 4.0, HEADING_FONT, HIGHLIGHT);
        let used = measure_text(text, None, HEADING_FONT as u16, 1.0).width + 12.0;
        if let Some(note) = notes.iter().find(|n| used + text_w(n) <= self.width) {
            draw_text(note, self.x0 + self.width - text_w(note), y - 4.0, FONT, *color);
        }
    }

    fn line(&self, bottom: f32, line: &Line) {
        let base = bottom - 4.0;
        let right_edge = self.x0 + self.width;
        let mut limit = right_edge;
        if let Some((text, color)) = &line.right {
            let w = text_w(text);
            limit = right_edge - w - 6.0;
            super::keywords::draw_kw(text, right_edge - w, base, FONT, *color);
        }
        let mut x = self.x0 + line.indent;
        for (text, color) in &line.segs {
            let text = clip_text(text, limit - x, FONT);
            x += super::keywords::draw_kw(&text, x, base, FONT, *color);
        }
        if let Some(full) = line.bar {
            // Bars start in one column where the names allow it.
            let from = (x + 8.0).max(self.x0 + self.width * 0.34).floor();
            let w = limit - 4.0 - from;
            if w >= 12.0 {
                let y = bottom - LINE_H + 5.0;
                draw_rectangle(from, y, w, LINE_H - 7.0, Color::new(0.2, 0.05, 0.05, 1.0));
                draw_rectangle(from, y, (w * full.clamp(0.0, 1.0)).ceil(), LINE_H - 7.0, ratio_color(full));
            }
        }
    }

    /// "? all keys  Tab body  Esc menu". Drawn without keyword tooltips.
    fn keys(&self, y: f32) {
        let mut x = self.x0;
        for (key, what) in [("?", "all keys"), ("Tab", "body"), ("Esc", "menu")] {
            x += draw_text(key, x, y - 4.0, FONT, HIGHLIGHT).width + 6.0;
            x += draw_text(what, x, y - 4.0, FONT, DIM_TEXT).width + 16.0;
        }
    }
}

/// Up to `budget` of the lines; if they don't all fit, the last one is
/// replaced by `more(hidden_count)`.
fn cut_to(mut lines: Vec<Line>, budget: usize, more: impl Fn(usize) -> Line) -> Vec<Line> {
    if lines.len() > budget {
        let hidden = lines.len() - budget.saturating_sub(1);
        lines.truncate(budget.saturating_sub(1));
        lines.extend((budget > 0).then(|| more(hidden)));
    }
    lines
}

/// One line per string, all in the warning colour.
fn warn_lines(texts: Vec<String>) -> impl Iterator<Item = Line> {
    texts.into_iter().map(|s| Line::new(s, WARN_COLOR))
}

/// `text` wrapped at spaces to `width` pixels, the rows after the first
/// indented a step; at most `max_rows` rows (`cap_rows`).
fn wrapped_lines(text: &str, width: f32, color: Color, max_rows: usize) -> impl Iterator<Item = Line> {
    cap_rows(wrap_words(text, width - INDENT, text_w), max_rows)
        .into_iter()
        .enumerate()
        .map(move |(i, s)| Line::new(s, color).indented(usize::from(i > 0)))
}

/// Lay out coloured items separated by ", ", wrapping at `width` pixels.
fn wrap_items(items: &[(String, Color)], width: f32, indent: usize) -> Vec<Line> {
    wrap_pieces(items.iter().map(|i| vec![i.clone()]).collect(), width, indent)
}

/// `wrap_items` for items of more than one colour: an item never breaks
/// across lines.
fn wrap_pieces(items: Vec<Vec<(String, Color)>>, width: f32, indent: usize) -> Vec<Line> {
    let avail = width - indent as f32 * INDENT;
    let mut lines = Vec::new();
    let mut cur: Vec<(String, Color)> = Vec::new();
    let mut cur_w = 0.0;
    let last = items.len().saturating_sub(1);
    for (i, mut item) in items.into_iter().enumerate() {
        if let Some((text, _)) = item.last_mut().filter(|_| i < last) {
            text.push_str(", ");
        }
        let w: f32 = item.iter().map(|(text, _)| text_w(text)).sum();
        if !cur.is_empty() && cur_w + w > avail {
            lines.push(Line::segs(std::mem::take(&mut cur)).indented(indent));
            cur_w = 0.0;
        }
        cur.extend(item);
        cur_w += w;
    }
    if !cur.is_empty() {
        lines.push(Line::segs(cur).indented(indent));
    }
    lines
}

/// The body's parts (no empty slots) in tree order, with depth.
fn parts_in_order(body: &Body) -> Vec<(&crate::body::Part, usize)> {
    body.rows()
        .into_iter()
        .filter_map(|row| match row {
            BodyRow::Part { id, depth } => body.part(id).map(|p| (p, depth)),
            BodyRow::EmptySlot { .. } => None,
        })
        .collect()
}

/// How much a part needs watching: 2 disabled or numb, 1 hurt, 0 whole.
fn hurt(p: &crate::body::Part) -> u8 {
    if p.off_word().is_some() {
        2
    } else {
        u8::from(p.hp < p.max_hp())
    }
}

/// Which of the parts to list in `budget` rows, by index: all if they fit,
/// else the worst off, in body order, leaving a row to say how many more
/// there are.
fn shown_parts(hurt: &[u8], budget: usize) -> Vec<usize> {
    if hurt.len() <= budget {
        return (0..hurt.len()).collect();
    }
    let mut order: Vec<usize> = (0..hurt.len()).collect();
    order.sort_by_key(|i| std::cmp::Reverse(hurt[*i]));
    order.truncate(budget.saturating_sub(1));
    order.sort_unstable();
    order
}

/// The parts for the list, with depth: without the heads when each has a
/// health bar of its own (`bars`), a step less indented.
fn listed_parts(body: &Body, bars: bool) -> Vec<(&crate::body::Part, usize)> {
    let head = |p: &crate::body::Part| p.category() == Category::Head;
    let mut parts = parts_in_order(body);
    if bars && parts.iter().filter(|(p, _)| head(p)).count() <= MAX_HEAD_BARS {
        parts.retain(|(p, _)| !head(p));
        let least = parts.iter().map(|(_, d)| *d).min().unwrap_or(0);
        parts.iter_mut().for_each(|(_, d)| *d -= least);
    }
    parts
}

/// Those parts in `budget` rows, one per line, indented by depth.
fn part_lines(parts: &[(&crate::body::Part, usize)], budget: usize) -> Vec<Line> {
    let hurts: Vec<u8> = parts.iter().map(|(p, _)| hurt(p)).collect();
    let shown = shown_parts(&hurts, budget);
    let mut out: Vec<Line> = shown
        .iter()
        .map(|i| {
            let (p, depth) = parts[*i];
            let mut segs =
                vec![(p.name().to_string(), part_color(p, if p.off_word().is_some() { DIM_TEXT } else { TEXT_COLOR }))];
            segs.extend(p.off_word().map(|w| (format!(" {w}"), ENEMY_COLOR)));
            Line::segs(segs).indented(depth + 1).with_right(hp_text(p.hp, p.max_hp()), hp_color(p.hp, p.max_hp()))
        })
        .collect();
    if shown.len() < parts.len() && budget > 0 {
        let left: Vec<u8> = (0..parts.len()).filter(|i| !shown.contains(i)).map(|i| hurts[i]).collect();
        let kind = if left.iter().all(|h| *h == 0) { "unhurt" } else { "more" };
        out.push(Line::new(format!("... {} {kind} (Tab)", left.len()), DIM_TEXT).indented(1));
    }
    out
}

/// "2 disabled" beside the parts' heading; empty when none are.
fn disabled_note(body: &Body) -> Vec<String> {
    let n = body.parts.iter().filter(|p| p.off_word().is_some()).count();
    (n > 0).then(|| format!("{n} disabled")).into_iter().collect()
}

/// A health bar for each head, the most hurt first if there are too many.
fn head_lines(body: &Body) -> Vec<Line> {
    let mut heads: Vec<&crate::body::Part> = body.parts.iter().filter(|p| p.category() == Category::Head).collect();
    let n = heads.len();
    if n > MAX_HEAD_BARS {
        heads.sort_by_key(|p| p.hp);
        heads.truncate(MAX_HEAD_BARS - 1);
    }
    let mut out: Vec<Line> = heads
        .iter()
        .map(|p| {
            let name = if n == 1 { "Head" } else { p.name() };
            let mut line = Line::new(name, part_color(p, HIGHLIGHT))
                .with_right(hp_text(p.hp, p.max_hp()), hp_color(p.hp, p.max_hp()));
            line.bar = Some(p.hp.max(0) as f32 / p.max_hp().max(1) as f32);
            line
        })
        .collect();
    if n > heads.len() {
        out.push(Line::new(format!("... {} more heads", n - heads.len()), DIM_TEXT));
    }
    out
}

/// The creatures the map shows, nearest first: letter, name, threat and
/// how far off.
fn in_view_lines(game: &Game) -> Vec<Line> {
    let me = game.player().pos;
    let mut seen: Vec<&Actor> = game
        .actors
        .iter()
        .filter(|a| !a.is_player() && !a.swallowed())
        .filter(|a| game.seen_actor_at(a.pos).is_some_and(|s| s.id == a.id))
        .collect();
    seen.sort_by_key(|a| distance(me, a.pos));
    if seen.is_empty() {
        return vec![Line::new("No creatures.", DIM_TEXT).indented(1)];
    }
    seen.into_iter()
        .map(|a| {
            let (color, word) = match (a.allied(), a.at_ease()) {
                (true, _) => (super::world::ALLY_COLOR, "ally"),
                (_, true) => (super::world::ALLY_COLOR, "waiting"),
                _ => {
                    let threat = game.shown_threat(a);
                    (super::world::threat_color(threat), super::world::threat_word(threat))
                }
            };
            let away = match distance(me, a.pos) {
                1 => "next to you".to_string(),
                n => format!("{n} away"),
            };
            Line::segs(vec![
                (format!("{} ", a.glyph()), color),
                (a.name().to_string(), TEXT_COLOR),
                (format!(" {word}"), color),
            ])
            .indented(1)
            .with_right(away, DIM_TEXT)
        })
        .collect()
}

/// Rows for each of the sidebar's lists: how many it wants, or gets.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
struct Rows {
    threats: usize,
    gear: usize,
    parts: usize,
    hover: usize,
}

impl Rows {
    /// What each list that wants `self` rows gets when `free` rows are left
    /// for all of them. The hover panel is cut last: while it is short, the
    /// gear list goes down to a row and the parts list to a few.
    fn share(self, free: usize) -> Rows {
        let threats = self.threats.min(MAX_THREAT_ROWS).min(free);
        let all = free - threats;
        let hover_min = self.hover.min(MIN_HOVER_ROWS).min(all);
        let parts_min = self.parts.min(MIN_PART_ROWS);
        let gear_most = self.gear.min(MAX_GEAR_ROWS);
        // Everyone's fair share first, then the hover panel takes the
        // gear's rows if it is still short.
        let hover = self.hover.min(all.saturating_sub(gear_most + parts_min).max(hover_min));
        let hover = if hover < self.hover {
            self.hover.min(all.saturating_sub(gear_most.min(1) + parts_min).max(hover_min))
        } else {
            hover
        };
        let rest = all - hover;
        let gear = gear_most.min(rest.saturating_sub(parts_min).max(gear_most.min(1)).min(rest));
        let parts = self.parts.min(rest - gear);
        // What the parts don't need lets a long gear list run on.
        let gear = self.gear.min(rest - parts);
        Rows { threats, gear, parts, hover }
    }
}

/// Whether a section stands under the "Your body" heading.
fn of_body(section: Section) -> bool {
    matches!(section, Section::Stats | Section::Elements | Section::Statuses | Section::Carrying | Section::Abilities)
}

/// Who lives on the floor, when it is a certain kind, and how far it is fed.
fn floor_notes(game: &Game, width: f32) -> Vec<Line> {
    let mut out = match (game.theme.home(), game.arena || game.tutorial.is_some()) {
        (Home::Only(_) | Home::Kin(..), false) => vec![Line::new(game.theme.dwellers(), DIM_TEXT)],
        _ => Vec::new(),
    };
    if let Some((e, text)) = game.room_element_note() {
        out.extend(wrapped_lines(&text, width, super::element_color(e), 2));
    }
    // Aliens don't mind it, so it says nothing about a fight with them.
    if game.fed > 0 && game.alien_fights.now.is_none() {
        let text = format!("Fed to level {}: {}", game.fed, fed_text(game.fed));
        out.extend(wrapped_lines(&text, width, ENEMY_COLOR, 2));
    }
    let least = game.least_damage();
    if least > 0 {
        let text = format!("Red mist: every hit does at least {least}, armour or not");
        out.extend(wrapped_lines(&text, width, ENEMY_COLOR, 2));
    }
    out
}

/// The lines of a section that takes the room it needs. The four lists
/// that share what is left, and the keys line, give None.
fn fixed_lines(game: &Game, section: Section, width: f32) -> Option<Vec<Line>> {
    let p = game.player();
    let body = &p.body;
    Some(match section {
        // The floor's name is its heading; only the notes under it are here.
        Section::Floor => floor_notes(game, width),
        Section::Score => vec![Line::segs(vec![
            (format!("Score {}  ", fmt_points(game.score)), TEXT_COLOR),
            (format!("Mulch {}  ", game.mulch), MULCH_COLOR),
            (format!("Kills {}", game.kills), TEXT_COLOR),
        ])],
        Section::Turn => vec![Line::new(format!("Turn {}  seed {}", game.player_turns, game.seed), DIM_TEXT)],
        Section::Stats => vec![
            Line::new(
                format!("Speed {}  Evasion {}  Size {}", game.actor_speed(p), body.evasion(), body.size_class()),
                TEXT_COLOR,
            ),
            Line::new(
                format!("Accuracy {}  Vision {}", body.head_accuracy().round() as i32, game.actor_vision(p)),
                TEXT_COLOR,
            ),
        ],
        Section::Elements => element_lines(body, width),
        // Statuses; then what you hold or swallowed, an automatic cocoon
        // (player abilities); leap and charge; reactive extras that are on
        // right now; an ash heart; player stealth.
        Section::Statuses => status_lines(game, p)
            .into_iter()
            .chain(warn_lines(game.combat_warning_lines()))
            .chain(warn_lines(game.motion_status(p)))
            .chain(warn_lines(p.reactive_statuses()))
            .chain(warn_lines(p.d3_lines()))
            .chain(warn_lines(game.stealth_status_lines()))
            .collect(),
        Section::Carrying => {
            let carry = body.can_carry();
            vec![Line::segs(vec![
                ("Can carry: ".into(), TEXT_COLOR),
                (if carry { "yes" } else { "no" }.into(), if carry { GOOD_COLOR } else { ENEMY_COLOR }),
            ])
            .with_right(format!("Carried {}/{}", game.carried(), game.capacity()), TEXT_COLOR)]
        }
        // "Abilities: 1 leap 2 shot(4) A:grab".
        Section::Abilities => wrapped_lines(&game.abilities_line(), width, TEXT_COLOR, 2).collect(),
        Section::Heads => head_lines(body),
        Section::Threats | Section::Parts | Section::Gear | Section::Mouse | Section::Keys => return None,
    })
}

/// Draw the sidebar in its (resizable) column right of the map, from the
/// top of the window down to the message log. `border_hot` highlights its
/// left edge, which can be dragged. `can_look`: V opens the close-up now.
pub fn draw_sidebar(game: &Game, lay: &Layout, hover: Option<(i32, i32)>, border_hot: bool, can_look: bool) {
    let left = lay.sidebar_x;
    let bottom = lay.log_y;
    // Covers any zoomed-in map overhang.
    draw_rectangle(left, 0.0, lay.sidebar_w, bottom, BLACK);
    if border_hot {
        draw_rectangle(left - 1.0, 0.0, 3.0, bottom, HIGHLIGHT);
    } else {
        draw_line(left + 1.0, 0.0, left + 1.0, bottom, 1.0, PANEL_BORDER);
    }
    let column = Column { x0: left + PAD, width: lay.sidebar_w - 2.0 * PAD };
    for (y, row) in rows(game, column.width, bottom, hover, can_look) {
        column.draw(y, &row);
    }
}

/// Enemies that can hit you at range right now, or soon will.
fn threat_lines(game: &Game, width: f32) -> Vec<Line> {
    let line = |(text, wait): (String, Option<String>)| match wait {
        None => Line::new(text, ENEMY_COLOR).indented(1),
        Some(wait) => {
            // "ready in 4", or just "in 4" when the name would be cut.
            let fits = INDENT + text_w(&text) + 6.0 + text_w(&wait) <= width;
            let wait = if fits { wait } else { wait.trim_start_matches("ready ").to_string() };
            Line::new(text, DIM_TEXT).indented(1).with_right(wait, DIM_TEXT)
        }
    };
    threat_entries(game).into_iter().map(line).collect()
}

/// A section on show.
struct Shown {
    section: Section,
    /// The lines of one that takes the room it needs.
    fixed: Vec<Line>,
    /// A heading comes first.
    heading: bool,
    /// A gap comes before that.
    gap: bool,
}

impl Shown {
    /// How high it is without the lines of a list.
    fn height(&self) -> f32 {
        let rows = self.fixed.len() + usize::from(self.heading) + usize::from(self.section == Section::Keys);
        rows as f32 * LINE_H + if self.gap { GAP } else { 0.0 }
    }
}

/// The sections on show, in order. Those with nothing to say are left out,
/// gap and all; the floor always has its name.
fn shown_sections(game: &Game, width: f32, prefs: &Prefs, threatened: bool) -> Vec<Shown> {
    // Sections run on without a gap where they read as one block.
    let run_on = |s: Section| matches!(s, Section::Floor | Section::Score | Section::Turn);
    let mut out: Vec<Shown> = Vec::new();
    for section in prefs.sections.into_iter().filter(|s| prefs.has(*s)) {
        let fixed = fixed_lines(game, section, width);
        let empty = match section {
            Section::Threats => !threatened,
            Section::Floor => false,
            _ => fixed.as_ref().is_some_and(Vec::is_empty),
        };
        if empty {
            continue;
        }
        let before = out.last().map(|s| s.section);
        let heading = match section {
            Section::Floor | Section::Threats | Section::Parts | Section::Gear | Section::Mouse => true,
            // "Your body" once over a run of them.
            _ => of_body(section) && !before.is_some_and(of_body),
        };
        let gap = before.is_some_and(|b| heading || !of_body(section) && !(run_on(section) && run_on(b)));
        out.push(Shown { section, fixed: fixed.unwrap_or_default(), heading, gap });
    }
    out
}

/// The heading of a section that has one.
fn heading_of(game: &Game, section: Section, no_gear: bool, pointing: bool) -> Heading {
    match section {
        Section::Floor => {
            // The stairs' state is beside the floor's name.
            let stairs = game.stairs_state();
            let floor = if game.tutorial.is_some() { "Tutorial".to_string() } else { floor_title(game) };
            Heading::with_notes(floor, stairs_notes(stairs, game.on_stairs()), stairs_color(stairs))
        }
        Section::Threats => Heading::new("In range of you"),
        Section::Gear => Heading::new(if no_gear { "Gear: none" } else { "Gear" }),
        Section::Parts => Heading::with_notes("Your parts", disabled_note(&game.player().body), ENEMY_COLOR),
        Section::Mouse => Heading::new(if pointing { "Under the mouse" } else { "In view" }),
        _ => Heading::new("Your body"),
    }
}

/// Every row of the sidebar, `width` wide, and where its bottom edge is, no
/// lower than `bottom`.
fn rows(game: &Game, width: f32, bottom: f32, hover: Option<(i32, i32)>, can_look: bool) -> Vec<(f32, Row)> {
    let prefs = prefs::get();
    let mut threats = if prefs.has(Section::Threats) { threat_lines(game, width) } else { Vec::new() };
    let mut gear = if prefs.has(Section::Gear) { gear_lines(game, width) } else { Vec::new() };
    let listed = listed_parts(&game.player().body, prefs.has(Section::Heads));
    // Pointing at a tile you know tells of it; else, who is in view.
    let hover = hover.filter(|p| game.in_view(*p) || game.has_explored(*p));
    let mut mouse = match (prefs.has(Section::Mouse), hover) {
        (false, _) => Vec::new(),
        (true, None) => in_view_lines(game),
        (true, Some(_)) => hover_lines(game, hover, width),
    };
    let mut shown = shown_sections(game, width, &prefs, !threats.is_empty());

    // The keys line at the end keeps to the bottom edge.
    let keys_top = bottom - LINE_H - 8.0;
    let keys_last = shown.pop_if(|s| s.section == Section::Keys).is_some();
    let end = if keys_last { keys_top } else { bottom - 4.0 };
    let fixed: f32 = shown.iter().map(Shown::height).sum();
    let free = ((end - TOP - fixed) / LINE_H).floor().max(0.0) as usize;
    let parts = if prefs.has(Section::Parts) { listed.len() } else { 0 };
    let budget = Rows { threats: threats.len(), gear: gear.len(), parts, hover: mouse.len() }.share(free);

    let more = |n: usize| Line::new(format!("... {n} more"), DIM_TEXT).indented(1);
    let mut blocks = Vec::new();
    for Shown { section, fixed, heading, gap } in shown {
        let heading = heading.then(|| Row::Heading(heading_of(game, section, gear.is_empty(), hover.is_some())));
        let lines = match section {
            Section::Threats => cut_to(std::mem::take(&mut threats), budget.threats, more),
            Section::Gear => cut_to(std::mem::take(&mut gear), budget.gear, |n| {
                Line::new(format!("... {n} more (Tab)"), DIM_TEXT).indented(1)
            }),
            Section::Parts => part_lines(&listed, budget.parts),
            Section::Mouse => {
                let look = can_look && super::inspect::open_target(game, hover).is_ok();
                cut_to(std::mem::take(&mut mouse), budget.hover, |n| match (hover, look) {
                    (Some(_), true) => Line::new("V: see everything", HIGHLIGHT),
                    (Some(_), false) => Line::new(format!("... {n} more lines"), DIM_TEXT),
                    (None, _) => more(n),
                })
            }
            _ => fixed,
        };
        let keys = (section == Section::Keys).then_some(Row::Keys { ruled: false });
        blocks.push(Block {
            gap,
            rows: heading.into_iter().chain(lines.into_iter().map(Row::Line)).chain(keys).collect(),
        });
    }
    let mut placed = place(blocks, end);
    if keys_last {
        placed.push((keys_top + 4.0 + LINE_H, Row::Keys { ruled: true }));
    }
    placed
}

#[cfg(test)]
mod tests;
