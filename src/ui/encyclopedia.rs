//! The encyclopedia (main menu): a read-only reference of every part that
//! can be grown or grafted (one tab per part category), every status and
//! every element, every floor theme and kind of terrain, and (item generation) every item base, material,
//! quality, affix, downside and unique.
//!
//! The left column lists the current tab's entries alphabetically; the
//! right shows the selected one. Parts reuse the body screen's stats
//! panel (`body_screen::part_stats_lines`) for a freshly grown loose part,
//! plus its abilities and the species whose starting bodies have it.
//! Statuses and elements get a short description written here from the
//! rules' doc comments (`status.rs`, `element.rs`).
//!
//! Typed letters, digits, space and '-' filter the current tab by name;
//! so letter keys never navigate. Tab / Shift+Tab or Left / Right change
//! tab, Up / Down (held to repeat), PageUp / PageDown and Home / End move
//! the selection, and Esc clears the search, then closes.

use std::collections::HashMap;

use macroquad::prelude::*;

use super::scale::{mouse_position, screen_height, screen_width};

use super::body_screen::gear_stats_lines;
use super::body_screen::{
    chunk, draw_help, draw_lines_at, labelled, part_stats_lines, text_at, text_width, with_ability_tags, wrap_help,
    Chunk, Line, MARGIN, ROW_H, TEXT_SIZE,
};
use super::item_ui::ItemEntry;
use super::keywords::status_text;
use super::*;
use crate::body::{Category, IdGen, Part, PartDef, ALL_PARTS};
use crate::creatures::mutation_extras::is_mutation_only;
use crate::element::{Element, LIGHTNING_DRAIN, SCORE_STEP, STATUS_FIRST_STEP, STATUS_MIN_STEP};
use crate::game::special_rooms::SpecialKind;
use crate::game::ELEMENT_STATUS_CHANCE;
use crate::game::{capitalised, part_abilities, Species};
use crate::input::{get_char_pressed, is_key_down, is_key_pressed, is_mouse_button_pressed, mouse_wheel};
use crate::map::Tile;
use crate::status::StatusKind;
use crate::theme::{AtHome, Home, Set, Theme};
use crate::touch::buttons::{self, Button};
use crate::touch::{self, Sheet};

/// Baseline of the title row.
pub(super) const TITLE_Y: f32 = 28.0;
/// Top of the tab row.
pub(super) const TAB_TOP: f32 = 40.0;
pub(super) const TAB_H: f32 = ROW_H + 4.0;
/// Most padding either side of a tab's label (less when the window is
/// narrow).
const TAB_PAD: f32 = 12.0;
const TAB_GAP: f32 = 6.0;
/// Baseline of the row under the tabs (entry count, "^ more").
const HEADER_Y: f32 = TAB_TOP + TAB_H + 22.0;
/// Top of the first list row.
const LIST_TOP: f32 = HEADER_Y + 6.0;
/// Rows a mouse-wheel notch scrolls the list.
const WHEEL_ROWS: i32 = 3;
/// Longest search string.
const MAX_SEARCH: usize = 32;
/// Held-key repeat: first repeat after this long, then every `REPEAT_EVERY`
/// (the map's repeat timing).
const REPEAT_DELAY: f64 = 0.3;
const REPEAT_EVERY: f64 = 0.08;

const HELP: &str =
    "Tab/Left/Right: section  Up/Down: select  PgUp/PgDn Home/End: jump  type: search  Backspace: delete  Esc: clear search / back";

const TAB_BG: Color = Color::new(0.14, 0.14, 0.18, 1.0);

/// One tab of the encyclopedia.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Tab {
    Parts(Category),
    Statuses,
    Elements,
    /// Floor themes, terrain and special rooms.
    Floors,
    /// Item generation: bases, materials, qualities, affixes, downsides
    /// and uniques.
    Items,
}

const TABS: [Tab; 9] = [
    Tab::Parts(Category::Head),
    Tab::Parts(Category::Structural),
    Tab::Parts(Category::Limb),
    Tab::Parts(Category::Appendage),
    Tab::Parts(Category::Extra),
    Tab::Statuses,
    Tab::Elements,
    Tab::Floors,
    Tab::Items,
];

impl Tab {
    fn label(self) -> String {
        match self {
            Tab::Parts(c) => capitalised(c.name()),
            Tab::Statuses => "Statuses".to_string(),
            Tab::Elements => "Elements".to_string(),
            Tab::Floors => "Floors".to_string(),
            Tab::Items => "Items".to_string(),
        }
    }
}

/// One thing the encyclopedia describes.
#[derive(Clone, Copy, Debug)]
enum Entry {
    Part(&'static PartDef),
    Status(StatusKind),
    Element(Element),
    Theme(Theme),
    Terrain(Tile),
    /// A vault, nest or shrine.
    Special(SpecialKind),
    Item(ItemEntry),
}

impl Entry {
    /// The name it is listed, sorted and searched by.
    fn name(self) -> &'static str {
        match self {
            Entry::Part(d) => d.name,
            Entry::Status(k) => k.adjective(),
            Entry::Element(e) => e.name(),
            Entry::Theme(t) => t.name(),
            Entry::Terrain(t) => t.name(),
            Entry::Special(k) => k.name(),
            Entry::Item(i) => i.name(),
        }
    }

    fn same(self, other: Entry) -> bool {
        match (self, other) {
            (Entry::Part(a), Entry::Part(b)) => std::ptr::eq(a, b),
            (Entry::Status(a), Entry::Status(b)) => a == b,
            (Entry::Element(a), Entry::Element(b)) => a == b,
            (Entry::Theme(a), Entry::Theme(b)) => a == b,
            (Entry::Terrain(a), Entry::Terrain(b)) => a == b,
            (Entry::Special(a), Entry::Special(b)) => a == b,
            (Entry::Item(a), Entry::Item(b)) => a.same(b),
            _ => false,
        }
    }

    /// The colour of its name in the list.
    fn color(self) -> Color {
        match self {
            Entry::Part(_) => ITEM_COLOR,
            Entry::Status(k) if k.harmful() => ENEMY_COLOR,
            Entry::Status(_) => BOON_COLOR,
            Entry::Element(e) => element_color(e),
            Entry::Theme(_) => HIGHLIGHT,
            Entry::Terrain(_) | Entry::Special(_) => TEXT_COLOR,
            Entry::Item(i) => i.color(),
        }
    }
}

/// A tab's entries, sorted by name (case-insensitive).
fn tab_entries(tab: Tab) -> Vec<Entry> {
    let mut v: Vec<Entry> = match tab {
        Tab::Parts(c) => ALL_PARTS.iter().filter(|d| d.category == c).map(|d| Entry::Part(d)).collect(),
        Tab::Statuses => StatusKind::ALL.into_iter().map(Entry::Status).collect(),
        Tab::Elements => Element::ALL.into_iter().map(Entry::Element).collect(),
        Tab::Floors => Theme::ALL
            .into_iter()
            .chain([Theme::Colosseum])
            .map(Entry::Theme)
            .chain(TERRAIN.map(|(t, _)| Entry::Terrain(t)))
            .chain(SpecialKind::ALL.map(Entry::Special))
            .collect(),
        Tab::Items => ItemEntry::all().into_iter().map(Entry::Item).collect(),
    };
    v.sort_by_key(|e| e.name().to_lowercase());
    v
}

/// The entries whose name contains `query` (case-insensitive), in order.
fn filter(entries: &[Entry], query: &str) -> Vec<Entry> {
    let q = query.to_lowercase();
    entries.iter().copied().filter(|e| e.name().to_lowercase().contains(&q)).collect()
}

/// Part name -> names of the species whose starting bodies have it,
/// sorted and without repeats.
fn species_by_part() -> HashMap<&'static str, Vec<&'static str>> {
    let mut map: HashMap<&'static str, Vec<&'static str>> = HashMap::new();
    let mut ids = IdGen::default();
    for sp in Species::ALL {
        for p in &sp.body(&mut ids).parts {
            let list = map.entry(p.def.name).or_default();
            if !list.contains(&sp.name()) {
                list.push(sp.name());
            }
        }
    }
    for list in map.values_mut() {
        list.sort_unstable();
    }
    map
}

/// The selection after a move of `delta` rows in a list of `len`, kept in
/// range (no wrapping, so a held key stops at the ends).
pub(super) fn step(selected: usize, delta: i64, len: usize) -> usize {
    if len == 0 {
        return 0;
    }
    (selected as i64 + delta).clamp(0, len as i64 - 1) as usize
}

/// The list's scroll offset moved just enough to show `selected`.
pub(super) fn scroll_to(top: usize, selected: usize, visible: usize, len: usize) -> usize {
    let visible = visible.max(1);
    let top = if selected < top {
        selected
    } else if selected >= top + visible {
        selected + 1 - visible
    } else {
        top
    };
    top.min(len.saturating_sub(visible))
}

/// Each tab's x offset and width, for labels `widths` px wide in `avail`
/// px. Padding shrinks to fit; if even the bare labels are too wide, the
/// tabs share the room equally (and their labels are clipped).
pub(super) fn tab_layout(widths: &[f32], avail: f32) -> Vec<(f32, f32)> {
    let n = widths.len();
    if n == 0 {
        return Vec::new();
    }
    let text: f32 = widths.iter().sum();
    let gaps = TAB_GAP * (n - 1) as f32;
    let pad = ((avail - text - gaps) / (2 * n) as f32).min(TAB_PAD);
    let ws: Vec<f32> = if pad >= 2.0 {
        widths.iter().map(|w| w + 2.0 * pad).collect()
    } else {
        vec![((avail - gaps) / n as f32).max(8.0); n]
    };
    let mut x = 0.0;
    ws.into_iter()
        .map(|w| {
            let r = (x, w);
            x += w + TAB_GAP;
            r
        })
        .collect()
}

/// Draw one tab, `(x, width)` wide, of the row at `TAB_TOP`.
pub(super) fn draw_tab((x, w): (f32, f32), label: &str, current: bool) {
    draw_rectangle(x, TAB_TOP, w, TAB_H, TAB_BG);
    if current {
        draw_rectangle(x, TAB_TOP, w, TAB_H, SELECT_BG);
    } else if mouse_in(x, TAB_TOP, w, TAB_H) {
        draw_rectangle(x, TAB_TOP, w, TAB_H, HOVER_COLOR);
    }
    draw_rectangle_lines(
        x,
        TAB_TOP,
        w,
        TAB_H,
        if current { 2.0 } else { 1.0 },
        if current { HIGHLIGHT } else { PANEL_BORDER },
    );
    let label = clip_text(label, w - 4.0, TEXT_SIZE);
    let lw = text_width(&label);
    text_at(&label, (x + (w - lw) / 2.0).floor(), TAB_TOP + TAB_H * 0.72, if current { HIGHLIGHT } else { TEXT_COLOR });
}

/// Where everything goes in a `screen_w` x `screen_h` window whose
/// controls line wraps onto `help_rows` rows.
#[derive(Clone, Copy, Debug, PartialEq)]
struct Geo {
    list_x: f32,
    list_w: f32,
    list_rows: usize,
    /// Baseline of the "v more" line under the list.
    more_y: f32,
    detail_x: f32,
    detail_w: f32,
    detail_top: f32,
    detail_rows: usize,
}

fn geo(screen_w: f32, screen_h: f32, help_rows: usize) -> Geo {
    let list_x = MARGIN;
    let list_w = (screen_w * 0.3).clamp(180.0, 320.0);
    // Top of the first controls row.
    let help_top = screen_h - 10.0 - help_rows.saturating_sub(1) as f32 * ROW_H - ROW_H;
    let list_bottom = help_top - ROW_H - 4.0;
    let list_rows = ((list_bottom - LIST_TOP) / ROW_H).floor().max(1.0) as usize;
    let detail_x = list_x + list_w + 16.0;
    let detail_top = TAB_TOP + TAB_H + 6.0;
    Geo {
        list_x,
        list_w,
        list_rows,
        more_y: LIST_TOP + list_rows as f32 * ROW_H + ROW_H * 0.75,
        detail_x,
        detail_w: (screen_w - detail_x - MARGIN).max(60.0),
        detail_top,
        detail_rows: ((help_top - 4.0 - detail_top) / ROW_H).floor().max(1.0) as usize,
    }
}

/// Prose that wraps between words.
fn prose(text: &str, color: Color) -> Vec<Chunk> {
    text.split_inclusive(' ').map(|w| chunk(w, color)).collect()
}

fn para(text: &str) -> Line {
    prose(text, TEXT_COLOR)
}

/// The power the description's example uses.
fn example_power(k: StatusKind) -> i32 {
    match k {
        StatusKind::Slow => 20,
        StatusKind::Frightened => 25,
        StatusKind::Freezing => 1,
        _ => 2,
    }
}

/// What the Floors tab says of each kind of terrain (`game::terrain`).
const TERRAIN: [(Tile, &str); 31] = [
    (
        Tile::Shallow,
        "Anyone can wade through it, 20 slower unless they swim or fly. Stepping into water puts out Burning. It doesn't block sight or shots.",
    ),
    (
        Tile::Deep,
        "Only creatures that swim or fly cross it. Stepping into water puts out Burning. Nothing sinks: what is dropped over it lands on the nearest floor.",
    ),
    (
        Tile::Chasm,
        "Only creatures that fly cross it. Nobody falls in: a knockback stops at the edge, and what is dropped over it lands on the nearest floor. Leaps, sight and shots go across.",
    ),
    (Tile::Tomb, "Solid stone. It blocks the way, sight and shots, like a pillar."),
    (Tile::Tree, "A solid trunk. It blocks the way, sight and shots, like a pillar."),
    (Tile::Stem, "Grass, for someone the size of a beetle. It blocks the way, sight and shots, like a pillar."),
    (Tile::Heap, "The dead, piled up. It blocks the way, sight and shots, like a pillar."),
    (
        Tile::Spring,
        "Clear water. The first hurt one to step in, you or a creature, has its most hurt parts healed to full, as many as a mending potion of that floor would heal. Then it is shallow water like any other. Who isn't hurt leaves it as it is.",
    ),
    (
        Tile::Plants,
        "Anyone walks through them, but nobody sees or shoots past them. Whoever stands at the edge of a patch can be seen from outside, and sees out. Whoever stands deeper sees only the tiles next to them, and is seen only from there.",
    ),
    (
        Tile::Trampled,
        "Someone of size 4 or 5 walked here. Sight and shots pass, and anyone can walk on them. They stand up again, as tall plants, 20 turns after the last one that big has left.",
    ),
    (
        Tile::Embers,
        "Anyone can step on them. Each step onto them, and each turn spent on them, has an even chance to set the walker Burning. Standing still there doesn't put it out. Fliers are safe. Creatures without fire affinity go round, unless embers are the only way to you.",
    ),
    (
        Tile::Bars,
        "Nobody gets through, not even by a leap or a knockback. Sight, shots, spells and long weapons do, both ways. A creature that sees you through them has to walk round.",
    ),
    (
        Tile::Tar,
        "Anyone can wade through it, 40 slower. Swimming doesn't help, only flying does. It neither burns nor puts out fire, and creatures don't go round it.",
    ),
    (
        Tile::Web,
        "Strung between two pillars. It holds whoever steps in, you or a creature, flying or not: they can fight but not leave, with a 40% chance at the end of each turn to tear free, and then the web is gone. It doesn't hold a body with two or more working arthropod legs, or anyone Burning, who burns it away. Sight and shots pass. There is always a way round.",
    ),
    (
        Tile::Tunnel,
        "A hole low in the earth between two rooms. Only bodies of size 1 and 2 fit, you too. Nobody sees or shoots through it, and whoever is in it sees only the tiles next to them. Who grows too big inside can only go back to open ground. What is dropped in one lands on the nearest floor.",
    ),
    (
        Tile::Cloud,
        "It hides what is in it as tall plants do: anyone walks through, but nobody sees or shoots past, and whoever stands deep in one sees only the tiles next to them. It drifts a tile every 2 turns, so whoever stands still comes out of it. You don't remember where clouds were.",
    ),
    (Tile::Hedge, "The walls of a Bramble Maze. They block the way, sight and shots."),
    (
        Tile::Coil,
        "The walls of the Coils. They block the way, sight and shots, and every 40 turns some of them move: ways close and others open.",
    ),
    (
        Tile::HighAltar,
        "A block of stone with candles on it. It blocks the way, sight and shots, like a pillar. It takes no offerings: only a shrine's altar does.",
    ),
    (Tile::Bone, "A rib of something huge. It blocks the way, sight and shots, like a pillar."),
    (Tile::Bed, "Someone sleeps here. It blocks the way, sight and shots, like a pillar."),
    (Tile::Rack, "It marks a Stronghold's armoury. It blocks the way, sight and shots, like a pillar."),
    (Tile::Bench, "Heavy, and bolted down. It blocks the way, sight and shots, like a pillar."),
    (
        Tile::Gate,
        "The way into a boss's arena. Nobody sees past it. Step onto it and you are through, allies next to you too, and it shuts behind you until the boss is dead.",
    ),
    (Tile::CellDoor, "The way into a cell. It stands open, and anyone can walk, see and shoot through."),
    (Tile::Glass, "Floor with something broken on it. It does nothing."),
    (Tile::Flowers, "Floor with flowers on it. They do nothing."),
    (
        Tile::Egg,
        "Eggs ring the arena of an arthropod boss. One hatches every few turns while the boss lives. Walk into one to smash it, which takes a turn. It blocks the way, sight and shots, like a pillar.",
    ),
    (
        Tile::StockedRack,
        "It holds a weapon in a humanoid boss's arena. The boss changes its own for it. Walk into it to take what it holds, which takes a turn. It blocks the way, sight and shots.",
    ),
    (
        Tile::Plate,
        "One of six in an oddity boss's arena, each with an element. The boss turns to the element of the lit one every few turns. Otherwise it is floor.",
    ),
    (Tile::Pillar, "It blocks the way, sight and shots. A dinosaur boss that charges into one smashes it."),
];

fn terrain_lines(t: Tile) -> Vec<Line> {
    let text = TERRAIN.iter().find(|(tile, _)| *tile == t).map_or("", |(_, text)| text);
    vec![vec![chunk(t.name(), HIGHLIGHT), chunk(format!("  {}", t.glyph()), DIM_TEXT)], Vec::new(), para(text)]
}

fn special_lines(k: SpecialKind) -> Vec<Line> {
    vec![
        vec![chunk(k.name(), HIGHLIGHT), chunk("  special room", DIM_TEXT)],
        Vec::new(),
        para(k.describe()),
        Vec::new(),
        prose("Floor 1 has one special room, every later floor one or two of different kinds. They are dead ends, never on the way to the stairs.", DIM_TEXT),
    ]
}

fn theme_lines(t: Theme) -> Vec<Line> {
    let mut lines =
        vec![vec![chunk(t.name(), HIGHLIGHT), chunk("  floor", DIM_TEXT)], Vec::new(), para(t.arrival()), Vec::new()];
    lines.push(match t.home() {
        _ if t.set() == Set::Boss => para("Every fifth floor is one of these, and the stairs above offer two bosses to choose from. Any creature can be the boss."),
        Home::Anyone => para("Any creature can live here. Floor 1 is always Halls."),
        Home::Half([a, b], _) => {
            para(&format!("About half of its creatures come from two groups: {}; {}.", a.name(), b.name()))
        }
        Home::Only(_) => para(t.dwellers()),
        Home::Kin(_, group) => para(&format!(
            "{} Where none of them is of the right strength, one of their wider group fills in: {}.",
            t.dwellers(),
            group.name()
        )),
    });
    if let Home::Half(_, Some(who)) = t.home() {
        let who = match who {
            AtHome::Swimmers => "Swimmers",
            AtHome::Fliers => "Fliers",
            AtHome::Fiery => "Creatures with fire affinity",
        };
        lines.push(para(&format!("{who} are the likeliest of them.")));
    }
    lines.extend(t.special_rule().map(para));
    if t.first_floor() > 2 && t.set() != Set::Boss {
        lines.push(para(&format!(
            "It can turn up from floor {} on{}.",
            t.first_floor(),
            if t.set() == Set::Subtype { ", once a run" } else { "" }
        )));
    }
    lines.push(Vec::new());
    lines.push(prose("The stairs lead to two floors with different looks, and you pick one. Neither is ever the look of the floor you are on.", DIM_TEXT));
    lines
}

fn status_lines(k: StatusKind) -> Vec<Line> {
    let mut lines = Vec::new();
    let (kind, kind_color) = if k.harmful() { ("harmful", ENEMY_COLOR) } else { ("good", BOON_COLOR) };
    lines.push(vec![chunk(capitalised(k.adjective()), HIGHLIGHT), chunk(format!("  {kind} status"), kind_color)]);
    match (k.element(), k.good_element()) {
        (Some(e), _) => lines.push(vec![chunk("Element: ", DIM_TEXT), chunk(e.name(), element_color(e))]),
        (None, Some(e)) => lines.push(vec![chunk("Element: ", DIM_TEXT), chunk(e.name(), element_color(e))]),
        (None, None) => lines.push(vec![chunk("Element: ", DIM_TEXT), chunk("none", DIM_TEXT)]),
    }
    lines.push(Vec::new());
    lines.push(para(&status_text(k)));
    let p = example_power(k);
    if let Some(d) = k.detail(p) {
        let mut l = vec![chunk(format!("At power {p}: "), DIM_TEXT)];
        l.extend(prose(&d, kind_color));
        lines.push(l);
    }
    lines.push(Vec::new());
    if let Some(e) = k.element() {
        let mut s = format!(
            "The {} status: only {} sources inflict it, and the owner's {} affinity scales it.",
            e.name(),
            e.name(),
            e.name()
        );
        if let Some(b) = e.beaten_by() {
            s.push_str(&format!(" {} beats {}, so {} clears it.", capitalised(b.name()), e.name(), b.name()));
        }
        lines.push(prose(&s, DIM_TEXT));
    }
    if let Some(e) = k.good_element() {
        let s = format!(
            "The good status of {}: the holder's {} affinity scales it. Clarity doesn't clear it.",
            e.name(),
            e.name()
        );
        lines.push(prose(&s, DIM_TEXT));
    }
    if k == StatusKind::Poison {
        lines.push(prose("A poison may carry an element of its own.", DIM_TEXT));
    }
    let stacking = if k == StatusKind::Numbed {
        "Another dose refreshes the duration (the longer of the two) and moves to the newly struck part."
    } else if k == StatusKind::Freezing {
        "Another dose refreshes the duration (the longer of the two) and adds its power."
    } else {
        "Another dose refreshes the duration (the longer of the two) and keeps the stronger power."
    };
    lines.push(prose(&format!("{stacking} Statuses tick on their owner's turn."), DIM_TEXT));
    lines
}

fn element_lines(e: Element) -> Vec<Line> {
    let mut lines = Vec::new();
    lines.push(vec![chunk(capitalised(e.name()), element_color(e)), chunk("  element", DIM_TEXT)]);
    let named = |label: &str, x: Option<Element>| match x {
        Some(x) => vec![chunk(label, DIM_TEXT), chunk(x.name(), element_color(x))],
        None => vec![chunk(label, DIM_TEXT), chunk("none", DIM_TEXT)],
    };
    let fed_by = Element::FIVE.into_iter().find(|x| x.feeds() == Some(e));
    let status = |label: &str, s: StatusKind, color: Color| vec![chunk(label, DIM_TEXT), chunk(s.adjective(), color)];
    if e == Element::Lightning {
        lines.push(para("Rare, strong against everything and weak to everything. It is outside both cycles."));
        lines.push(status("Bad status: ", StatusKind::bad_of(e), ENEMY_COLOR));
        lines.push(status("Good status: ", StatusKind::good_of(e), BOON_COLOR));
        lines.push(Vec::new());
        let s = format!(
            "A lightning hit does {:.0}% more damage per point of affinity the target has for the other five \
             elements, and has a {ELEMENT_STATUS_CHANCE}% chance to numb the part it strikes. Each point of lightning \
             affinity takes {LIGHTNING_DRAIN} off the body's affinity for each of the other five, makes numbness \
             less likely and shorter, and a static charge stronger.",
            SCORE_STEP * 100.0
        );
        lines.push(prose(&s, DIM_TEXT));
    } else {
        lines.push(named("Beats: ", e.beats()));
        lines.push(named("Beaten by: ", e.beaten_by()));
        lines.push(named("Feeds: ", e.feeds()));
        lines.push(named("Fed by: ", fed_by));
        lines.push(status("Bad status: ", StatusKind::bad_of(e), ENEMY_COLOR));
        lines.push(status("Good status: ", StatusKind::good_of(e), BOON_COLOR));
        lines.push(Vec::new());
        let name = |x: Option<Element>| x.map_or("", Element::name);
        let s = format!(
            "A part of this element gives its body {n} affinity equal to its size. A body with {n} affinity takes \
             less damage from {} and {} hits and more from {} and {} hits ({:.0}% a point). Lightning hits hurt it \
             more. A {n} hit has a {ELEMENT_STATUS_CHANCE}% chance to put on {}; affinity scales that chance and \
             every status's power and turns by less with each point ({:.0}% for the first, down to {:.0}% a point).",
            name(e.beats()),
            name(fed_by),
            name(e.beaten_by()),
            name(e.feeds()),
            SCORE_STEP * 100.0,
            StatusKind::bad_of(e).adjective(),
            STATUS_FIRST_STEP * 100.0,
            STATUS_MIN_STEP * 100.0,
            n = e.name(),
        );
        lines.push(prose(&s, DIM_TEXT));
    }
    let mut parts: Vec<&str> = ALL_PARTS.iter().filter(|d| d.element == Some(e)).map(|d| d.name).collect();
    parts.sort_unstable();
    parts.dedup();
    lines.push(Vec::new());
    if parts.is_empty() {
        lines.push(vec![chunk("Parts: ", DIM_TEXT), chunk("none", DIM_TEXT)]);
    } else {
        lines.push(labelled(&format!("Parts ({}): ", parts.len()), &parts.join(", "), ITEM_COLOR));
    }
    lines
}

/// The read-only encyclopedia screen.
pub struct Encyclopedia {
    /// Index into `TABS`.
    tab: usize,
    /// Each tab's entries, sorted.
    entries: Vec<Vec<Entry>>,
    /// Part name -> species whose starting bodies have it.
    found_on: HashMap<&'static str, Vec<&'static str>>,
    search: String,
    /// Index into the filtered list.
    selected: usize,
    /// First list row shown.
    top: usize,
    /// Keys held down for repeat, with the time of their next repeat.
    held: Vec<(KeyCode, f64)>,
    /// The first update hasn't run: characters typed to open the screen
    /// are thrown away rather than searched for.
    fresh: bool,
}

impl Default for Encyclopedia {
    fn default() -> Self {
        Encyclopedia::new()
    }
}

impl Encyclopedia {
    pub fn new() -> Encyclopedia {
        Encyclopedia {
            tab: 0,
            entries: TABS.iter().map(|t| tab_entries(*t)).collect(),
            found_on: species_by_part(),
            search: String::new(),
            selected: 0,
            top: 0,
            held: Vec::new(),
            fresh: true,
        }
    }

    /// The current tab's entries that match the search.
    fn shown(&self) -> Vec<Entry> {
        filter(&self.entries[self.tab], &self.search)
    }

    fn selected_entry(&self) -> Option<Entry> {
        self.shown().get(self.selected).copied()
    }

    /// The detail panel's lines for an entry.
    fn detail_lines(&self, entry: Entry) -> Vec<Line> {
        match entry {
            Entry::Part(def) => self.part_lines(def),
            Entry::Status(k) => status_lines(k),
            Entry::Element(e) => element_lines(e),
            Entry::Theme(t) => theme_lines(t),
            Entry::Terrain(t) => terrain_lines(t),
            Entry::Special(k) => special_lines(k),
            Entry::Item(i) => i.lines(|g| {
                // Where it goes on your body means nothing here.
                let mut lines = gear_stats_lines(g, &[]);
                lines.retain(|l| !l.first().and_then(|c| c.first()).is_some_and(|(t, _)| t.starts_with("Goes on")));
                lines
            }),
        }
    }

    fn part_lines(&self, def: &'static PartDef) -> Vec<Line> {
        let part = Part::grown(0, def);
        let mut lines = part_stats_lines(&part, &part.stats(), None);
        // A grown part's 0% acceptance says nothing about the kind of part.
        if let Some(header) = lines.first_mut() {
            header.retain(|c| !c.first().is_some_and(|(t, _)| t.trim_start().starts_with("accepted")));
        }
        let abilities: Vec<&str> = part_abilities(&part).into_iter().map(|(k, _)| k.name()).collect();
        let text = (!abilities.is_empty()).then(|| format!("Abilities: {}", abilities.join(", ")));
        let mut lines = with_ability_tags(lines, text);
        lines.push(Vec::new());
        match self.found_on.get(def.name) {
            Some(species) if !species.is_empty() => lines.push(labelled("Found on: ", &species.join(", "), TEXT_COLOR)),
            _ if is_mutation_only(def) => lines.push(vec![
                chunk("Found on: ", DIM_TEXT),
                chunk("no species; ", DIM_TEXT),
                chunk("mutation only", HIGHLIGHT),
                chunk(" (mutated creatures can grow it)", DIM_TEXT),
            ]),
            _ => {
                lines.push(vec![chunk("Found on: ", DIM_TEXT), chunk("not on any creature's starting body", DIM_TEXT)])
            }
        }
        lines
    }

    /// Change the search and keep the same entry selected if it still
    /// shows, else select the first.
    fn set_search(&mut self, search: String) {
        let before = self.selected_entry();
        self.search = search;
        let shown = self.shown();
        self.selected = before.and_then(|b| shown.iter().position(|e| e.same(b))).unwrap_or(0);
    }

    fn set_tab(&mut self, tab: usize) {
        if tab != self.tab {
            self.tab = tab;
            self.selected = 0;
            self.top = 0;
        }
    }

    /// Pressed this frame, or held long enough to repeat.
    fn repeat(&mut self, key: KeyCode) -> bool {
        let now = get_time();
        if is_key_pressed(key) {
            self.held.retain(|(k, _)| *k != key);
            self.held.push((key, now + REPEAT_DELAY));
            return true;
        }
        if !is_key_down(key) {
            self.held.retain(|(k, _)| *k != key);
            return false;
        }
        match self.held.iter_mut().find(|(k, _)| *k == key) {
            Some((_, next)) if now >= *next => {
                *next = now + REPEAT_EVERY;
                true
            }
            Some(_) => false,
            None => {
                self.held.push((key, now + REPEAT_DELAY));
                false
            }
        }
    }

    fn tab_rects() -> Vec<(f32, f32)> {
        let widths: Vec<f32> = TABS.iter().map(|t| text_width(&t.label())).collect();
        tab_layout(&widths, screen_width() - 2.0 * MARGIN).into_iter().map(|(x, w)| (MARGIN + x, w)).collect()
    }

    fn geo() -> Geo {
        geo(screen_width(), screen_height(), wrap_help(HELP).len())
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot((self.tab, self.selected))
    }

    /// The buttons for fingers: with letters to search by, once asked for.
    pub fn touch_sheet() -> Sheet {
        let mut right = vec![buttons::esc("back"), buttons::letters_toggle("search"), buttons::tab("section")];
        right.push(Button::shifted(KeyCode::Tab, "Sh+Tab", "section"));
        right.extend(buttons::up_down());
        right.extend(buttons::pages());
        let mut sheet = buttons::full(right);
        if touch::wants_letters() {
            sheet.letters = buttons::letters(|_| true);
            sheet.letters.extend([buttons::space(), buttons::backspace()]);
        }
        sheet
    }

    /// Read this frame's input. Returns false when the screen should close.
    pub fn update(&mut self) -> bool {
        // Typing filters the current tab.
        let mut search = self.search.clone();
        while let Some(c) = get_char_pressed() {
            if !self.fresh && (c.is_ascii_alphanumeric() || c == ' ' || c == '-') && search.len() < MAX_SEARCH {
                search.push(c.to_ascii_lowercase());
            }
        }
        self.fresh = false;
        if self.repeat(KeyCode::Backspace) {
            search.pop();
        }
        if is_key_pressed(KeyCode::Escape) {
            if search.is_empty() {
                return false;
            }
            search.clear();
        }
        let mut refocus = false;
        if search != self.search {
            self.set_search(search);
            refocus = true;
        }

        let n = TABS.len();
        let tab_before = self.tab;
        if is_key_pressed(KeyCode::Tab) {
            self.set_tab(if shift_down() { (self.tab + n - 1) % n } else { (self.tab + 1) % n });
        }
        if is_key_pressed(KeyCode::Left) {
            self.set_tab((self.tab + n - 1) % n);
        }
        if is_key_pressed(KeyCode::Right) {
            self.set_tab((self.tab + 1) % n);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            for (i, (x, w)) in Self::tab_rects().into_iter().enumerate() {
                if mouse_in(x, TAB_TOP, w, TAB_H) {
                    self.set_tab(i);
                }
            }
        }

        refocus |= self.tab != tab_before;
        let g = Self::geo();
        let len = self.shown().len();
        self.selected = self.selected.min(len.saturating_sub(1));
        let page = g.list_rows.max(1) as i64;
        let mut go = |sel: &mut usize, delta: i64| {
            *sel = step(*sel, delta, len);
            refocus = true;
        };
        if self.repeat(KeyCode::Up) {
            go(&mut self.selected, -1);
        }
        if self.repeat(KeyCode::Down) {
            go(&mut self.selected, 1);
        }
        if self.repeat(KeyCode::PageUp) {
            go(&mut self.selected, -page);
        }
        if self.repeat(KeyCode::PageDown) {
            go(&mut self.selected, page);
        }
        if is_key_pressed(KeyCode::Home) {
            go(&mut self.selected, -(len as i64));
        }
        if is_key_pressed(KeyCode::End) {
            go(&mut self.selected, len as i64);
        }

        let list_h = g.list_rows as f32 * ROW_H;
        let over_list = mouse_in(g.list_x - 4.0, LIST_TOP, g.list_w + 4.0, list_h);
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && over_list {
            let max_top = len.saturating_sub(g.list_rows);
            let delta = -(wheel.signum() as i64) * WHEEL_ROWS as i64;
            self.top = (self.top as i64 + delta).clamp(0, max_top as i64) as usize;
        }
        if over_list && is_mouse_button_pressed(MouseButton::Left) {
            let row = ((mouse_position().1 - LIST_TOP) / ROW_H) as usize;
            if self.top + row < len {
                self.selected = self.top + row;
            }
        }
        // Keys, a new search and a new tab bring the selection into view;
        // the wheel scrolls freely.
        if refocus {
            self.top = scroll_to(self.top, self.selected, g.list_rows, len);
        }
        self.top = self.top.min(len.saturating_sub(g.list_rows));
        true
    }

    /// Draw the whole window (the caller clears it first).
    pub fn draw(&self) {
        let sw = screen_width();
        let g = Self::geo();

        // Title and search.
        let title_end = text_at("Encyclopedia", MARGIN, TITLE_Y, HIGHLIGHT);
        let sx = title_end + 24.0;
        let room = sw - MARGIN - sx;
        if room > 40.0 {
            if self.search.is_empty() {
                text_at(&clip_text("type to search", room, TEXT_SIZE), sx, TITLE_Y, DIM_TEXT);
            } else {
                let x = text_at("Search: ", sx, TITLE_Y, DIM_TEXT);
                text_at(&clip_text(&format!("{}_", self.search), sw - MARGIN - x, TEXT_SIZE), x, TITLE_Y, TEXT_COLOR);
            }
        }

        // Tabs.
        for (i, (rect, tab)) in Self::tab_rects().into_iter().zip(TABS).enumerate() {
            draw_tab(rect, &tab.label(), i == self.tab);
        }

        // The list.
        let shown = self.shown();
        let count = if self.search.is_empty() {
            format!("{} entries", shown.len())
        } else {
            format!("{} of {}", shown.len(), self.entries[self.tab].len())
        };
        let more_w = text_width("^ more");
        text_at(&clip_text(&count, g.list_w - more_w - 12.0, TEXT_SIZE), g.list_x, HEADER_Y, DIM_TEXT);
        if self.top > 0 {
            text_at("^ more", g.list_x + g.list_w - more_w - 4.0, HEADER_Y, DIM_TEXT);
        }
        if self.top + g.list_rows < shown.len() {
            text_at("v more", g.list_x + g.list_w - more_w - 4.0, g.more_y, DIM_TEXT);
        }
        if shown.is_empty() {
            text_at(&clip_text("nothing matches", g.list_w, TEXT_SIZE), g.list_x, LIST_TOP + ROW_H * 0.75, DIM_TEXT);
        }
        for (i, e) in shown.iter().enumerate().skip(self.top).take(g.list_rows) {
            let y = LIST_TOP + (i - self.top) as f32 * ROW_H;
            if i == self.selected {
                draw_rectangle(g.list_x - 4.0, y, g.list_w, ROW_H, SELECT_BG);
            } else if mouse_in(g.list_x - 4.0, y, g.list_w, ROW_H) {
                draw_rectangle(g.list_x - 4.0, y, g.list_w, ROW_H, HOVER_COLOR);
            }
            let color = if i == self.selected { HIGHLIGHT } else { e.color() };
            text_at(&clip_text(e.name(), g.list_w - 12.0, TEXT_SIZE), g.list_x, y + ROW_H * 0.75, color);
        }
        let sep_x = g.detail_x - 9.0;
        draw_line(sep_x, TAB_TOP + TAB_H + 6.0, sep_x, g.more_y, 1.0, BORDER_FAINT);

        // The detail panel.
        if let Some(e) = shown.get(self.selected) {
            draw_lines_at(&self.detail_lines(*e), g.detail_x, g.detail_top, g.detail_w, g.detail_rows);
        }

        draw_help(HELP);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::status::FREEZE_POWER;

    fn names(v: &[Entry]) -> Vec<&'static str> {
        v.iter().map(|e| e.name()).collect()
    }

    fn text(lines: &[Line]) -> String {
        lines
            .iter()
            .map(|l| l.iter().flatten().map(|(t, _)| t.as_str()).collect::<String>())
            .collect::<Vec<_>>()
            .join("\n")
    }

    #[test]
    fn tabs_cover_every_part_sorted() {
        let mut total = 0;
        for tab in TABS {
            let v = tab_entries(tab);
            let n = names(&v);
            let mut sorted = n.clone();
            sorted.sort_by_key(|s| s.to_lowercase());
            assert_eq!(n, sorted, "{tab:?} is sorted");
            if let Tab::Parts(c) = tab {
                assert!(v.iter().all(|e| matches!(e, Entry::Part(d) if d.category == c)));
                total += v.len();
            }
        }
        assert_eq!(total, ALL_PARTS.len());
        assert_eq!(tab_entries(Tab::Statuses).len(), StatusKind::ALL.len());
        assert_eq!(tab_entries(Tab::Elements).len(), Element::ALL.len());
        assert_eq!(tab_entries(Tab::Floors).len(), Theme::ALL.len() + 1 + TERRAIN.len() + SpecialKind::ALL.len());
    }

    #[test]
    fn search_filters_by_substring_ignoring_case() {
        let v = tab_entries(Tab::Statuses);
        assert_eq!(names(&filter(&v, "BLE")), ["bleeding"]);
        assert_eq!(names(&filter(&v, "ing")).len(), names(&v).iter().filter(|n| n.contains("ing")).count());
        assert!(filter(&v, "zzzz").is_empty());
        assert_eq!(filter(&v, "").len(), v.len());
    }

    #[test]
    fn search_keeps_the_selection_when_it_still_shows() {
        let mut e = Encyclopedia::new();
        e.set_tab(TABS.iter().position(|t| *t == Tab::Statuses).unwrap());
        let i = e.shown().iter().position(|x| x.name() == "frightened").unwrap();
        e.selected = i;
        e.set_search("fri".into());
        assert_eq!(e.selected_entry().unwrap().name(), "frightened");
        e.set_search("zzzz".into());
        assert_eq!((e.selected, e.selected_entry().is_none()), (0, true));
    }

    #[test]
    fn species_cache_names_where_parts_are_found() {
        let map = species_by_part();
        let rat = map.get(crate::body::RAT_HEAD.name).expect("rat head is on the rat");
        assert!(rat.contains(&"rat"));
        for list in map.values() {
            let mut s = list.clone();
            s.sort_unstable();
            s.dedup();
            assert_eq!(&s, list);
        }
        // Mutation-only extras are on no species.
        for d in crate::creatures::mutation_extras::MUTATION_ONLY_EXTRAS {
            assert!(!map.contains_key(d.name), "{} is mutation only", d.name);
        }
    }

    #[test]
    fn every_entry_has_details() {
        let e = Encyclopedia::new();
        for tab in TABS {
            for entry in tab_entries(tab) {
                let t = text(&e.detail_lines(entry));
                assert!(t.contains(&capitalised(entry.name())) || t.contains(entry.name()), "{t}");
                if let Entry::Part(_) = entry {
                    assert!(t.contains("Found on: "), "{t}");
                    assert!(!t.contains("accepted"), "{t}");
                }
            }
        }
        let freezing = text(&status_lines(StatusKind::Freezing));
        assert!(freezing.contains(&format!("at {FREEZE_POWER} the owner is frozen")), "{freezing}");
        let fire = text(&element_lines(Element::Fire));
        assert!(
            fire.contains("Beats: metal") && fire.contains("Beaten by: water") && fire.contains("Bad status: burning"),
            "{fire}"
        );
    }

    #[test]
    fn selection_steps_and_scrolls() {
        assert_eq!(step(0, -1, 10), 0);
        assert_eq!(step(9, 1, 10), 9);
        assert_eq!(step(3, 20, 10), 9);
        assert_eq!(step(0, 1, 0), 0);
        assert_eq!(scroll_to(0, 12, 5, 20), 8);
        assert_eq!(scroll_to(8, 3, 5, 20), 3);
        assert_eq!(scroll_to(4, 6, 5, 20), 4);
        assert_eq!(scroll_to(18, 19, 5, 20), 15);
    }

    #[test]
    fn tabs_fit_the_window() {
        let widths = [40.0, 85.0, 38.0, 95.0, 42.0, 72.0, 75.0];
        for avail in [1200.0, 608.0, 300.0] {
            let r = tab_layout(&widths, avail);
            let (x, w) = *r.last().unwrap();
            assert!(x + w <= avail + 0.01, "{avail}: {r:?}");
            assert!(r.windows(2).all(|p| p[0].0 + p[0].1 < p[1].0));
        }
        // Room to spare: full padding.
        assert_eq!(tab_layout(&widths, 1200.0)[0].1, 40.0 + 2.0 * TAB_PAD);
    }

    #[test]
    fn layout_fits_the_smallest_window() {
        let g = geo(640.0, 480.0, 2);
        assert!(g.list_rows >= 8, "{g:?}");
        assert!(g.detail_rows >= 10, "{g:?}");
        assert!(g.detail_x + g.detail_w <= 640.0 - MARGIN + 0.01);
        assert!(g.detail_w >= 300.0, "{g:?}");
        // The "v more" line stays above the controls.
        let help_top = 480.0 - 10.0 - ROW_H - ROW_H;
        assert!(g.more_y <= help_top, "{g:?}");
    }
}
