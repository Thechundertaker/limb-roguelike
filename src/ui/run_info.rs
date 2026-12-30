//! The run screen (I on the map or the death screen): what this run has
//! taught you. Three tabs: the potion and organ kinds you know, every
//! creature type you have seen (pick one for its body, like the close-up),
//! and the run's numbers.
//!
//! It only looks: `update` gets the `Game` by shared reference, so nothing
//! here takes game time. The names of kinds not learned yet are never
//! shown, only how many there are.

use macroquad::prelude::*;

use super::scale::{mouse_position, screen_height, screen_width};

use super::body_screen::{draw_help, text_at, text_width, wrap_help, MARGIN, ROW_H, TEXT_SIZE};
use super::encyclopedia::{draw_tab, scroll_to, step, tab_layout, TAB_H, TAB_TOP, TITLE_Y};
use super::inspect::{change_fact, type_facts, Fact, InspectScreen};
use super::sidebar::wrap_words;
use super::world::threat_color;
use super::*;
use crate::consumables::{potency, trait_summary, Item, OrganKind, PotionKind};
use crate::game::journal::Sighting;
use crate::game::{fmt_points, Actor, Game, RunState};
use crate::input::{is_key_pressed, is_mouse_button_pressed, mouse_wheel};
use crate::mutate::Role;
use crate::touch::buttons::{self, Button};

const TABS: [&str; 3] = ["Potions and organs", "Creatures", "Summary"];
const CREATURES: usize = 1;
/// Baseline of the row under the tabs (the creature list's headings).
const HEADER_Y: f32 = TAB_TOP + TAB_H + 24.0;
/// Top of the first row.
const LIST_TOP: f32 = HEADER_Y + 8.0;
/// Rows a mouse-wheel notch scrolls.
const WHEEL_ROWS: i64 = 3;

// Column offsets of the potion list: its look, its name, what it does.
const COL_LOOK: f32 = 22.0;
const COL_KIND: f32 = 190.0;
const COL_EFFECT: f32 = 350.0;
// And of the creature list, after the letter.
const COL_NAME: f32 = 26.0;
const COL_FLOOR: f32 = 330.0;
const COL_KILLS: f32 = 400.0;
const COL_POINTS: f32 = 470.0;
const COL_NOTE: f32 = 550.0;

const HELP: &str = "1-3 Tab/Left/Right: section  Up/Down PgUp/PgDn wheel: scroll  Esc or I: close";
const HELP_CREATURES: &str =
    "1-3 Tab/Left/Right: section  Up/Down PgUp/PgDn: select  Enter or click: see its body  Esc or I: close";
const HELP_BODY: &str =
    "Up/Down W/X: select  Space Left/Right: fold  Click: select, fold on the arrow  Esc or V: back  I: close";

/// One row of text: pieces at x offsets from the left margin.
type Row = Vec<(f32, String, Color)>;

fn heading(text: String) -> Row {
    vec![(0.0, text, HIGHLIGHT)]
}

/// `row` with `text` in a last column at `x`, wrapped onto as many rows as
/// it needs in `width` px.
fn with_wrapped(mut row: Row, x: f32, text: &str, width: f32, measure: impl Fn(&str) -> f32) -> Vec<Row> {
    let mut lines = wrap_words(text, width - x, measure).into_iter();
    row.extend(lines.next().map(|l| (x, l, DIM_TEXT)));
    std::iter::once(row).chain(lines.map(|l| vec![(x, l, DIM_TEXT)])).collect()
}

/// The potions and organs tab.
fn known_rows(game: &Game, width: f32, measure: impl Fn(&str) -> f32 + Copy) -> Vec<Row> {
    let lore = &game.lore;
    let look = |k: PotionKind| {
        let (r, g, b) = lore.look(k).rgb();
        vec![(0.0, "!".to_string(), Color::from_rgba(r, g, b, 255)), (COL_LOOK, lore.look(k).name(), TEXT_COLOR)]
    };
    let carried =
        |kind: &dyn Fn(Item) -> bool| game.consumables.iter().filter(|c| kind(c.item)).map(|c| c.count).sum::<u32>();

    let all = PotionKind::all();
    let (known, unknown): (Vec<PotionKind>, Vec<PotionKind>) = all.iter().partition(|k| lore.knows_potion(**k));
    let mut out = vec![heading(format!("Potions known: {} of {}", known.len(), all.len()))];
    for k in known {
        let mut row = look(k);
        row.push((COL_KIND, k.name(), if k.good() { GOOD_COLOR } else { ENEMY_COLOR }));
        // As strong as the ones this floor has.
        out.extend(with_wrapped(row, COL_EFFECT, &k.describe(potency(game.depth)), width, measure));
    }
    let mut new: Vec<Row> = Vec::new();
    for k in unknown {
        let n = carried(&|i| i == Item::Potion(k));
        if n > 0 {
            let mut row = look(k);
            row.push((COL_KIND, format!("x{n}"), DIM_TEXT));
            new.push(row);
        }
    }
    // In the order of the looks' names: the kinds' own order would hint at
    // what they are.
    new.sort_by(|a, b| a[1].1.cmp(&b[1].1));
    if !new.is_empty() {
        out.push(vec![(0.0, "You have, not known yet".to_string(), DIM_TEXT)]);
        out.append(&mut new);
    }

    out.push(Row::new());
    let (known, unknown): (Vec<OrganKind>, Vec<OrganKind>) = OrganKind::ALL.iter().partition(|k| lore.knows_organ(**k));
    out.push(heading(format!("Organs known: {} of {}", known.len(), OrganKind::ALL.len())));
    let organ = |k: OrganKind| vec![(0.0, "%".to_string(), ITEM_COLOR), (COL_LOOK, k.name().to_string(), TEXT_COLOR)];
    for k in known {
        out.extend(with_wrapped(organ(k), COL_KIND, trait_summary(lore.organ_trait(k)), width, measure));
    }
    let mut first = true;
    for k in unknown {
        let n = carried(&|i| matches!(i, Item::Organ { kind, .. } if kind == k));
        if n > 0 {
            if std::mem::take(&mut first) {
                out.push(vec![(0.0, "You have, not known yet".to_string(), DIM_TEXT)]);
            }
            let mut row = organ(k);
            row.push((COL_KIND, format!("x{n}"), DIM_TEXT));
            out.push(row);
        }
    }
    out
}

/// The creatures in list order: the deepest floor first, and on a floor
/// the ones worth most first. GUESS.
fn creatures(game: &Game) -> Vec<&Sighting> {
    let mut list: Vec<&Sighting> = game.journal.seen.iter().collect();
    list.sort_by(|a, b| b.floor.cmp(&a.floor).then(b.points.total_cmp(&a.points)));
    list
}

/// "Guardian" or "Loner" for a floor's special types.
fn role_word(role: Option<Role>) -> Option<&'static str> {
    match role {
        Some(Role::Guardian) => Some("Guardian"),
        Some(Role::FloorBoss) => Some("Boss"),
        Some(Role::Loner) => Some("Loner"),
        Some(Role::Guard) => Some("Vault guard"),
        Some(Role::Prisoner) => Some("Prisoner"),
        _ => None,
    }
}

/// The last column of the creature list: "Guardian. dragon torso, +1 rat head".
fn note(s: &Sighting) -> String {
    let mut out: Vec<String> = role_word(s.role).map(|w| format!("{w}.")).into_iter().collect();
    if !s.changes.is_empty() {
        out.push(s.changes.join(", "));
    }
    out.join(" ")
}

/// What the body view's heading says about a listed type.
fn listed_facts(game: &Game, s: &Sighting, a: &Actor) -> Vec<Fact> {
    let killed = if s.kills == 0 { "You killed none.".to_string() } else { format!("You killed {}.", s.kills) };
    let role = role_word(s.role).map(|w| format!("{w} of floor {}. ", s.floor)).unwrap_or_default();
    let mut out = vec![("", format!("{role}First seen on floor {}. {killed}", s.floor), DIM_TEXT)];
    out.extend(type_facts(game, a));
    out.extend(change_fact(a));
    out
}

/// The summary tab.
fn summary_rows(game: &Game) -> Vec<Row> {
    let line = |label: &str, value: String| vec![(0.0, label.to_string(), DIM_TEXT), (120.0, value, TEXT_COLOR)];
    let mut out = Vec::new();
    if game.state != RunState::Playing {
        let color = if game.state == RunState::Won { GOOD_COLOR } else { ENEMY_COLOR };
        out.push(vec![(0.0, game.cause_of_death.clone().unwrap_or_else(|| "You died.".to_string()), color)]);
        out.push(Row::new());
    }
    let j = &game.journal;
    let best = j.best.as_ref().map_or("none yet".to_string(), |b| {
        format!("{}, {} points, on floor {}", b.name, fmt_points(b.points), b.floor)
    });
    // Which of the two high score lists it goes on, too.
    let typed = match (game.seeded, game.from_tutorial) {
        (true, _) => " (entered by you)",
        (_, true) => " (its floors, but your body is from the tutorial)",
        _ => "",
    };
    out.extend(game.subject_code().map(|code| line("Subject", code + typed)));
    out.extend([
        line("Floor", game.depth.to_string()),
        line("Score", fmt_points(game.score)),
        line("Turns", game.player_turns.to_string()),
        line("Kills", game.kills.to_string()),
        line("Mulch", game.mulch.to_string()),
        line("Best kill", best),
        Row::new(),
        heading("Kills on each floor".to_string()),
    ]);
    out.extend((1..=game.depth).map(|f| {
        let mut row = line(&format!("Floor {f}"), j.kills_on(f).to_string());
        // What the floor looked like, where the save kept it.
        let theme = game.themes_taken.iter().rev().find(|(d, _)| *d == f).map(|(_, t)| *t);
        let theme = theme.or((f == game.depth && !game.arena).then_some(game.theme));
        row.extend(theme.map(|t| (180.0, t.name().to_string(), DIM_TEXT)));
        row
    }));
    let counted: u32 = (1..=game.depth).map(|f| j.kills_on(f)).sum();
    if counted < game.kills {
        // A run saved before 0.4.12, which didn't keep them.
        out.push(line("Older", format!("{} from before the game kept this list", game.kills - counted)));
    }
    out
}

/// A listed type's body, over the list.
struct BodyView {
    /// Built once from the `Sighting`, for the shared close-up drawing.
    actor: Actor,
    facts: Vec<Fact>,
    tree: InspectScreen,
}

pub struct RunInfo {
    tab: usize,
    /// First row shown.
    top: usize,
    /// The selected creature, by its place in `creatures`.
    selected: usize,
    body: Option<Box<BodyView>>,
}

/// Rows that fit over a controls line `help_rows` rows high.
fn rows_in(screen_h: f32, help_rows: usize) -> usize {
    let bottom = screen_h - 10.0 - help_rows as f32 * ROW_H - 6.0;
    ((bottom - LIST_TOP) / ROW_H).floor().max(1.0) as usize
}

fn hit(keys: &[KeyCode]) -> bool {
    keys.iter().any(|k| is_key_pressed(*k) || crate::key_repeat(*k))
}

impl RunInfo {
    pub fn new() -> RunInfo {
        RunInfo { tab: 0, top: 0, selected: 0, body: None }
    }

    fn help(&self) -> &'static str {
        if self.tab == CREATURES {
            HELP_CREATURES
        } else {
            HELP
        }
    }

    fn visible(&self) -> usize {
        rows_in(screen_height(), wrap_help(self.help()).len())
    }

    fn width() -> f32 {
        screen_width() - 2.0 * MARGIN
    }

    /// The rows of a tab that is only text.
    fn text_rows(&self, game: &Game) -> Vec<Row> {
        match self.tab {
            // Room for "v more" at the end of the last row.
            0 => known_rows(game, Self::width() - text_width("v more") - 8.0, text_width),
            _ => summary_rows(game),
        }
    }

    fn set_tab(&mut self, tab: usize) {
        if tab != self.tab {
            (self.tab, self.top, self.selected) = (tab, 0, 0);
        }
    }

    /// Show the body of the creature in list place `i`.
    fn open(&mut self, game: &Game, i: usize) {
        if let Some(s) = creatures(game).get(i) {
            self.selected = i;
            let actor = game.sighting_actor(s);
            let facts = listed_facts(game, s, &actor);
            let tree = InspectScreen::new(actor.id);
            self.body = Some(Box::new(BodyView { actor, facts, tree }));
        }
    }

    fn tab_rects() -> Vec<(f32, f32)> {
        let widths: Vec<f32> = TABS.iter().map(|t| text_width(t)).collect();
        tab_layout(&widths, Self::width()).into_iter().map(|(x, w)| (MARGIN + x, w)).collect()
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot((self.tab, self.selected, self.body.as_ref().map(|b| b.tree.spot())))
    }

    /// The buttons for fingers.
    pub fn touch_buttons(&self) -> Vec<Button> {
        if self.body.is_some() {
            return buttons::part_tree(vec![buttons::esc("back")]);
        }
        let mut out = vec![buttons::esc("close"), buttons::tab("section")];
        if self.tab == CREATURES {
            out.push(buttons::enter("look"));
        }
        out.extend(buttons::up_down());
        out.extend(buttons::pages());
        out
    }

    /// One frame of input. Returns false when the screen should close.
    pub fn update(&mut self, game: &Game) -> bool {
        if is_key_pressed(KeyCode::I) {
            return false;
        }
        if let Some(view) = &mut self.body {
            if is_key_pressed(KeyCode::Escape) || is_key_pressed(KeyCode::V) {
                self.body = None;
            } else {
                view.tree.update_tree(&view.actor.body);
            }
            return true;
        }
        if is_key_pressed(KeyCode::Escape) {
            return false;
        }

        let n = TABS.len();
        let back = is_key_pressed(KeyCode::Left) || (is_key_pressed(KeyCode::Tab) && shift_down());
        if back {
            self.set_tab((self.tab + n - 1) % n);
        } else if is_key_pressed(KeyCode::Right) || is_key_pressed(KeyCode::Tab) {
            self.set_tab((self.tab + 1) % n);
        }
        if let Some(d) = digit_pressed().filter(|d| *d < n) {
            self.set_tab(d);
        }
        let click = is_mouse_button_pressed(MouseButton::Left);
        if click {
            if let Some(i) = Self::tab_rects().into_iter().position(|(x, w)| mouse_in(x, TAB_TOP, w, TAB_H)) {
                self.set_tab(i);
            }
        }

        let visible = self.visible();
        let len = if self.tab == CREATURES { game.journal.seen.len() } else { self.text_rows(game).len() };
        let page = visible as i64;
        let mut delta = 0;
        for (keys, by) in [
            (&[KeyCode::Up, KeyCode::W][..], -1),
            (&[KeyCode::Down, KeyCode::X], 1),
            (&[KeyCode::PageUp], -page),
            (&[KeyCode::PageDown], page),
            (&[KeyCode::Home], -(len as i64)),
            (&[KeyCode::End], len as i64),
        ] {
            if hit(keys) {
                delta += by;
            }
        }
        if self.tab == CREATURES {
            if delta != 0 {
                self.selected = step(self.selected, delta, len);
                self.top = scroll_to(self.top, self.selected, visible, len);
            }
        } else {
            self.top = (self.top as i64 + delta).max(0) as usize;
        }
        let wheel = mouse_wheel().1;
        if wheel != 0.0 {
            self.top = (self.top as i64 - wheel.signum() as i64 * WHEEL_ROWS).max(0) as usize;
        }
        self.top = self.top.min(len.saturating_sub(visible));

        if self.tab == CREATURES {
            if any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space, KeyCode::V]) {
                self.open(game, self.selected);
            } else if let Some(i) = self.row_under_mouse(visible, len).filter(|_| click) {
                self.open(game, i);
            }
        }
        true
    }

    /// The list row under the mouse, counted from the list's start.
    fn row_under_mouse(&self, visible: usize, len: usize) -> Option<usize> {
        let over = mouse_in(MARGIN - 4.0, LIST_TOP, Self::width() + 8.0, visible as f32 * ROW_H);
        let row = self.top + ((mouse_position().1 - LIST_TOP) / ROW_H).max(0.0) as usize;
        (over && row < len).then_some(row)
    }

    /// Draw the whole window.
    pub fn draw(&self, game: &Game) {
        if let Some(view) = &self.body {
            view.tree.draw_actor(game, &view.actor, view.facts.clone(), HELP_BODY);
            return;
        }
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), BLACK);
        panel(0.0, 0.0, screen_width(), screen_height());
        text_at("This run", MARGIN, TITLE_Y, HIGHLIGHT);
        for (i, (rect, label)) in Self::tab_rects().into_iter().zip(TABS).enumerate() {
            draw_tab(rect, label, i == self.tab);
        }
        let visible = self.visible();
        let len = if self.tab == CREATURES {
            self.draw_creatures(game, visible)
        } else {
            let rows = self.text_rows(game);
            for (i, row) in rows.iter().skip(self.top).take(visible).enumerate() {
                draw_row(row, i);
            }
            rows.len()
        };
        let right = screen_width() - MARGIN;
        if self.top > 0 {
            text_at("^ more", right - text_width("^ more"), HEADER_Y, DIM_TEXT);
        }
        if self.top + visible < len {
            text_at("v more", right - text_width("v more"), LIST_TOP + visible as f32 * ROW_H - ROW_H * 0.25, DIM_TEXT);
        }
        draw_help(self.help());
    }

    /// Draw the creature list; returns how many there are.
    fn draw_creatures(&self, game: &Game, visible: usize) -> usize {
        let list = creatures(game);
        if list.is_empty() {
            text_at("You have seen no creatures yet.", MARGIN, HEADER_Y, DIM_TEXT);
            return 0;
        }
        let types = format!("{} type{} seen", list.len(), if list.len() == 1 { "" } else { "s" });
        for (x, text) in [
            (0.0, types.as_str()),
            (COL_FLOOR, "Floor"),
            (COL_KILLS, "Killed"),
            (COL_POINTS, "Points"),
            (COL_NOTE, "Mutation"),
        ] {
            text_at(text, MARGIN + x, HEADER_Y, DIM_TEXT);
        }
        let hover = self.row_under_mouse(visible, list.len());
        for (i, s) in list.iter().enumerate().skip(self.top).take(visible) {
            let y = LIST_TOP + (i - self.top) as f32 * ROW_H;
            if i == self.selected {
                draw_rectangle(MARGIN - 4.0, y, Self::width() + 8.0, ROW_H, SELECT_BG);
            } else if hover == Some(i) {
                draw_rectangle(MARGIN - 4.0, y, Self::width() + 8.0, ROW_H, HOVER_COLOR);
            }
            let tc = threat_color(s.threat);
            if s.bold {
                text_at(&s.glyph.to_string(), MARGIN + 1.0, y + ROW_H * 0.75, tc);
            }
            let color = if i == self.selected { HIGHLIGHT } else { TEXT_COLOR };
            let row: Row = vec![
                (0.0, s.glyph.to_string(), tc),
                (COL_NAME, clip_text(s.name, COL_FLOOR - COL_NAME - 10.0, TEXT_SIZE), color),
                (COL_FLOOR, s.floor.to_string(), TEXT_COLOR),
                (COL_KILLS, s.kills.to_string(), if s.kills == 0 { DIM_TEXT } else { TEXT_COLOR }),
                (COL_POINTS, fmt_points(s.points), TEXT_COLOR),
                (
                    COL_NOTE,
                    clip_text(&note(s), Self::width() - COL_NOTE - text_width("v more") - 8.0, TEXT_SIZE),
                    ITEM_COLOR,
                ),
            ];
            draw_row(&row, i - self.top);
        }
        list.len()
    }
}

/// Draw a row in list place `i` of those on screen.
fn draw_row(row: &Row, i: usize) {
    let y = LIST_TOP + i as f32 * ROW_H + ROW_H * 0.75;
    for (x, text, color) in row {
        super::keywords::draw_kw(text, MARGIN + x, y, TEXT_SIZE, *color);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::consumables::Consumable;

    fn text(rows: &[Row]) -> String {
        rows.iter()
            .map(|r| r.iter().map(|(_, t, _)| t.as_str()).collect::<Vec<_>>().join(" "))
            .collect::<Vec<_>>()
            .join("\n")
    }

    fn known(g: &Game) -> String {
        text(&known_rows(g, 1000.0, |s| s.len() as f32 * 8.0))
    }

    #[test]
    fn unlearned_kinds_are_only_counted() {
        let mut g = Game::new(5);
        g.consumables.clear();
        let t = known(&g);
        assert!(t.contains("Potions known: 0 of 31") && t.contains("Organs known: 0 of 6"), "{t}");
        assert!(!t.contains("mending") && !t.contains("heart") && !t.contains("not known yet"), "{t}");

        let mut two = Consumable::potion(PotionKind::Mending, 1);
        two.count = 2;
        g.consumables.push(two);
        g.consumables.push(Consumable::organ(OrganKind::Heart, crate::game::Species::Rat, 1));
        let look = g.lore.look(PotionKind::Mending).name();
        let t = known(&g);
        assert!(t.contains("not known yet") && t.contains(&format!("{look} x2")) && t.contains("heart x1"), "{t}");
        assert!(!t.contains("mending"), "{t}");

        g.lore.learn_potion(PotionKind::Mending);
        g.lore.learn_organ(OrganKind::Heart);
        let t = known(&g);
        assert!(t.contains("Potions known: 1 of 31") && t.contains(&format!("{look} mending potion Heals")), "{t}");
        assert!(t.contains("Organs known: 1 of 6") && !t.contains("not known yet"), "{t}");
        assert!(t.contains(trait_summary(g.lore.organ_trait(OrganKind::Heart))), "{t}");
    }

    #[test]
    fn the_creature_list_is_deepest_first_then_by_points() {
        let mut g = Game::new(5);
        let kinds = g.kinds.clone();
        for (floor, k) in [(1, 0), (2, 1), (1, 5)] {
            let k = &kinds[k];
            g.depth = floor;
            let me = g.player().pos;
            g.spawn_kind(k, (me.0 + 1, me.1), None);
            g.note_sightings();
            g.actors.pop();
        }
        let list = creatures(&g);
        assert_eq!(list[0].floor, 2);
        assert!(list[1..].windows(2).all(|w| w[0].floor > w[1].floor || w[0].points >= w[1].points));
    }

    #[test]
    fn the_summary_accounts_for_every_kill() {
        let mut g = Game::new(5);
        g.kills = 4;
        g.depth = 2;
        let t = text(&summary_rows(&g));
        assert!(t.contains("Best kill none yet") && t.contains("Floor 2 0") && t.contains("Older 4"), "{t}");
        assert!(!t.contains("You died"));
        g.state = RunState::Dead;
        assert!(text(&summary_rows(&g)).contains("You died."));
    }

    #[test]
    fn the_smallest_window_still_shows_rows() {
        assert!(rows_in(480.0, 3) >= 10);
    }
}
