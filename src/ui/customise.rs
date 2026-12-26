//! The "Customise UI" screen of the main menu: put the sidebar's sections
//! in any order, hide what you don't want, and pick a text size. Everything
//! takes effect at once, on a sample fight drawn as the game would draw it.

use macroquad::prelude::*;

use super::scale::{screen_height, screen_width};

use super::body_screen::{text_at, text_width, MARGIN};
use super::encyclopedia::{draw_tab, tab_layout, TAB_H, TAB_TOP, TITLE_Y};
use super::hits::Hits;
use super::prefs::{Prefs, Section, Show, TEXT_SIZES};
use super::sidebar::wrap_words;
use super::*;
use crate::game::{Game, Hit, HitKind, Species};
use crate::input::{is_key_pressed, is_mouse_button_down, is_mouse_button_pressed};
use crate::settings::Settings;
use crate::touch::buttons::{self, Button};

const TABS: [&str; 5] = ["Sidebar", "Map", "Messages", "Body screen", "Text size"];
/// Width of the panel; the sample shows beside it.
const PANEL_W: f32 = 540.0;
/// The lowest the panel gets without covering the sample's messages.
const PANEL_H: f32 = 520.0;
const LIST_TOP: f32 = TAB_TOP + TAB_H + 14.0;
/// Height left under the list for the explanation and the keys.
const FOOT_H: f32 = 128.0;
const LINE_H: f32 = 21.0;
const HELP: &str = "Up/Down: select  Space or click: show or hide  Shift+Up/Down or drag: move  Left/Right: tab  R: reset all  Esc: done";
const HELP_SHOW: &str = "Up/Down: select  Space or click: show or hide  Left/Right: tab  R: reset all  Esc: done";
const HELP_SIZE: &str = "Up/Down: select  Space or click: choose  Left/Right: tab  R: reset all  Esc: done";

/// A row of a tab's list.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Item {
    Section(Section),
    Show(Show),
    Size(u32),
}

pub struct Customise {
    pub prefs: Prefs,
    settings: Settings,
    tab: usize,
    selected: usize,
    /// The section being dragged, and whether it has moved yet.
    drag: Option<(Section, bool)>,
    sample: Game,
}

/// Where the panel and its rows are.
struct Geo {
    w: f32,
    h: f32,
    row_h: f32,
}

impl Geo {
    fn new(rows: usize) -> Geo {
        // Over the messages too in a low window.
        let log_top = Customise::log_top();
        let h = if log_top >= PANEL_H { log_top } else { screen_height() };
        let row_h = ((h - LIST_TOP - FOOT_H) / rows.max(1) as f32).floor().clamp(16.0, 25.0);
        Geo { w: PANEL_W.min(screen_width()), h, row_h }
    }

    fn row_at(&self, rows: usize) -> Option<usize> {
        let (_, y) = scale::mouse_position();
        let i = ((y - LIST_TOP) / self.row_h).floor();
        (mouse_in(8.0, LIST_TOP, self.w - 16.0, rows as f32 * self.row_h) && i >= 0.0)
            .then_some((i as usize).min(rows - 1))
    }

    /// Left edges of a row's two arrows, up and down.
    fn arrows(&self) -> (f32, f32) {
        (self.w - 68.0, self.w - 40.0)
    }
}

const ARROW_W: f32 = 24.0;

/// A small fight with something of everything on show.
fn sample() -> Game {
    let mut game = Game::arena(5);
    game.log.clear();
    game.sample_fight(Species::Ape, Species::Rat);
    game
}

/// What the last blows of the sample did, for the map.
fn sample_hits(game: &Game) -> Vec<Hit> {
    let hit = |a: &crate::game::Actor, part: &str, kind| Hit { actor: a.id, pos: a.pos, part: part.to_string(), kind };
    let mut out = vec![hit(game.player(), "arm", HitKind::Hurt(2)), hit(game.player(), "", HitKind::Miss)];
    out.extend(game.actors.get(1).map(|a| hit(a, "torso", HitKind::Hurt(3))));
    out
}

impl Customise {
    pub fn new(settings: Settings) -> Customise {
        Customise { prefs: settings.ui, settings, tab: 0, selected: 0, drag: None, sample: sample() }
    }

    fn log_top() -> f32 {
        screen_height() - LOG_H
    }

    fn items(&self) -> Vec<Item> {
        use Show::*;
        match self.tab {
            0 => self.prefs.sections.into_iter().map(Item::Section).collect(),
            1 => [HealthBars, Hits, Outlines, SealMarks].map(Item::Show).to_vec(),
            2 => [TurnMarks, Repeats, HintLine].map(Item::Show).to_vec(),
            3 => [BodyAccept, BodyTraits, BodyStats, BodyAttacks, BodyMessage].map(Item::Show).to_vec(),
            _ => TEXT_SIZES.map(Item::Size).to_vec(),
        }
    }

    fn help(&self) -> &'static str {
        match self.tab {
            0 => HELP,
            1..=3 => HELP_SHOW,
            _ => HELP_SIZE,
        }
    }

    fn tab_rects() -> Vec<(f32, f32)> {
        let widths: Vec<f32> = TABS.iter().map(|t| text_width(t)).collect();
        tab_layout(&widths, PANEL_W.min(screen_width()) - 2.0 * MARGIN)
            .into_iter()
            .map(|(x, w)| (MARGIN + x, w))
            .collect()
    }

    fn on(&self, item: Item) -> bool {
        match item {
            Item::Section(s) => self.prefs.has(s),
            Item::Show(s) => self.prefs.shows(s),
            Item::Size(s) => self.prefs.text_size == s,
        }
    }

    fn choose(&mut self, item: Item) {
        match item {
            Item::Section(s) => self.prefs.toggle_section(s),
            Item::Show(s) => self.prefs.toggle(s),
            Item::Size(s) => self.prefs.text_size = s,
        }
    }

    /// Move the selected section a place up or down, the selection with it.
    fn move_selected(&mut self, up: bool) {
        let to = if up { self.selected.checked_sub(1) } else { Some(self.selected + 1) };
        if let Some(to) = to.filter(|t| *t < self.prefs.sections.len()) {
            self.prefs.move_section(self.selected, to);
            self.selected = to;
        }
    }

    fn set_tab(&mut self, tab: usize) {
        self.tab = tab;
        self.selected = 0;
        self.drag = None;
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot((self.tab, self.selected, self.prefs))
    }

    /// The buttons for fingers.
    pub fn touch_buttons(&self) -> Vec<Button> {
        let mut out = vec![buttons::esc("back"), buttons::tab("section")];
        out.push(buttons::enter("change"));
        out.push(Button::new(KeyCode::R, "R", "reset"));
        out.extend(buttons::up_down());
        out
    }

    /// Read this frame's input. Returns false when the screen should close.
    pub fn update(&mut self) -> bool {
        if is_key_pressed(KeyCode::Escape) {
            return false;
        }
        let hit = |keys: &[KeyCode]| keys.iter().any(|k| is_key_pressed(*k) || crate::key_repeat(*k));
        let back = is_key_pressed(KeyCode::Tab) && shift_down();
        if is_key_pressed(KeyCode::Left) || back {
            self.set_tab((self.tab + TABS.len() - 1) % TABS.len());
        } else if any_pressed(&[KeyCode::Right, KeyCode::Tab]) {
            self.set_tab((self.tab + 1) % TABS.len());
        } else if let Some(d) = digit_pressed().filter(|d| *d < TABS.len()) {
            self.set_tab(d);
        }
        if is_key_pressed(KeyCode::R) {
            self.prefs = Prefs::default();
        }
        let n = self.items().len();
        let (up, down) = (hit(&[KeyCode::Up, KeyCode::W]), hit(&[KeyCode::Down, KeyCode::X]));
        if up || down {
            if shift_down() {
                if self.tab == 0 {
                    self.move_selected(up);
                }
            } else {
                self.selected = if up { (self.selected + n - 1) % n } else { (self.selected + 1) % n };
            }
        }
        if any_pressed(&[KeyCode::Space, KeyCode::Enter, KeyCode::KpEnter]) {
            self.choose(self.items()[self.selected]);
        }
        self.mouse();
        true
    }

    /// A click shows or hides, unless it was on an arrow or a drag moved
    /// the section meanwhile.
    fn mouse(&mut self) {
        let items = self.items();
        let geo = Geo::new(items.len());
        let over = geo.row_at(items.len());
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(i) = Self::tab_rects().into_iter().position(|(x, w)| mouse_in(x, TAB_TOP, w, TAB_H)) {
                return self.set_tab(i);
            }
            let Some(i) = over else { return };
            self.selected = i;
            let (ax, _) = scale::mouse_position();
            let (a, b) = geo.arrows();
            match items[i] {
                Item::Section(_) if ax >= b => self.move_selected(false),
                Item::Section(_) if ax >= a - 2.0 => self.move_selected(true),
                Item::Section(s) => self.drag = Some((s, false)),
                other => self.choose(other),
            }
        }
        let Some((section, moved)) = self.drag else { return };
        let at = self.prefs.sections.iter().position(|s| *s == section).unwrap_or(0);
        if is_mouse_button_down(MouseButton::Left) {
            if let Some(to) = over.filter(|to| *to != at) {
                self.prefs.move_section(at, to);
                self.selected = to;
                self.drag = Some((section, true));
            }
        } else {
            if !moved && over == Some(at) {
                self.choose(Item::Section(section));
            }
            self.drag = None;
        }
    }

    /// The sample, laid out as the game would be, with the map's middle in
    /// what the panel leaves of it.
    fn draw_sample(&self, geo: &Geo) {
        let g = &self.sample;
        let me = g.player().pos;
        let settings = Settings { log_h: LOG_H, zoom: scale::current(), ..self.settings };
        let mut lay = Layout::new((screen_width(), screen_height()), &settings, (g.map.width, g.map.height), me);
        lay.origin = (
            (geo.w + (lay.map_area_w - geo.w) / 2.0 - (me.0 as f32 + 1.0) * lay.cell_w).floor(),
            (lay.map_area_h / 2.0 - (me.1 as f32 + 0.5) * lay.cell_h).floor(),
        );
        super::world::draw_world(g, &lay, None, None);
        if self.prefs.shows(Show::Hits) {
            Hits::draw_still(&sample_hits(g), g, &lay);
        }
        super::sidebar::draw_sidebar(g, &lay, None, false, false);
        super::message_log::draw_log(g, &lay, false);
        super::keywords::clear();
    }

    pub fn draw(&self) {
        let items = self.items();
        let geo = Geo::new(items.len());
        self.draw_sample(&geo);
        panel(0.0, 0.0, geo.w, geo.h);
        text_at("Customise UI", MARGIN, TITLE_Y, HIGHLIGHT);
        for (i, (rect, label)) in Self::tab_rects().into_iter().zip(TABS).enumerate() {
            draw_tab(rect, label, i == self.tab);
        }
        let over = geo.row_at(items.len());
        for (i, item) in items.iter().enumerate() {
            let y = LIST_TOP + i as f32 * geo.row_h;
            if i == self.selected {
                draw_rectangle(8.0, y, geo.w - 16.0, geo.row_h, SELECT_BG);
            } else if over == Some(i) {
                draw_rectangle(8.0, y, geo.w - 16.0, geo.row_h, HOVER_COLOR);
            }
            self.draw_item(*item, &geo, y, i);
        }
        self.draw_foot(&geo, items[self.selected.min(items.len() - 1)]);
    }

    fn draw_item(&self, item: Item, geo: &Geo, y: f32, i: usize) {
        let on = self.on(item);
        let mid = (y + geo.row_h / 2.0).floor();
        let (label, color) = match item {
            Item::Section(s) => (s.label().to_string(), if on { TEXT_COLOR } else { DIM_TEXT }),
            Item::Show(s) => (s.label().to_string(), if on { TEXT_COLOR } else { DIM_TEXT }),
            Item::Size(s) => (format!("{s}%"), if on { HIGHLIGHT } else { TEXT_COLOR }),
        };
        // The box: filled when shown (or picked).
        draw_rectangle_lines(MARGIN, mid - 6.0, 12.0, 12.0, 2.0, PANEL_BORDER);
        if on {
            draw_rectangle(MARGIN + 3.0, mid - 3.0, 6.0, 6.0, GOOD_COLOR);
        }
        text_at(&label, MARGIN + 24.0, mid + 6.0, color);
        match item {
            Item::Section(_) => {
                let (a, b) = geo.arrows();
                let arrow = |x: f32, up: bool, live: bool| {
                    let c = match live {
                        false => BORDER_FAINT,
                        true if mouse_in(x, y, ARROW_W, geo.row_h) => HIGHLIGHT,
                        true => TEXT_COLOR,
                    };
                    let (x, tip, base) =
                        (x + 5.0, if up { mid - 4.0 } else { mid + 4.0 }, if up { mid + 4.0 } else { mid - 4.0 });
                    draw_triangle(vec2(x, base), vec2(x + 12.0, base), vec2(x + 6.0, tip), c);
                };
                arrow(a, true, i > 0);
                arrow(b, false, i + 1 < self.prefs.sections.len());
            }
            Item::Size(s) => {
                let got = (scale::fitting(s, scale::window_size(), scale::Room::Map) * 100.0).round() as u32;
                if got < s {
                    let note = format!("this window has room for {got}%");
                    text_at(&note, geo.w - MARGIN - text_width(&note), mid + 6.0, DIM_TEXT);
                }
            }
            Item::Show(_) => {}
        }
    }

    /// What the selected row is, and the keys.
    fn draw_foot(&self, geo: &Geo, selected: Item) {
        let about = match selected {
            Item::Section(s) => s.about(),
            Item::Show(s) => s.about(),
            Item::Size(_) => {
                "The size of text, panels and menus. The body screen needs the most room, so it grows less."
            }
        };
        let width = geo.w - 2.0 * MARGIN;
        let mut y = geo.h - FOOT_H + 14.0;
        draw_line(MARGIN, y - 18.0, geo.w - MARGIN, y - 18.0, 1.0, BORDER_FAINT);
        for line in wrap_words(about, width, text_width) {
            text_at(&line, MARGIN, y, TEXT_COLOR);
            y += LINE_H;
        }
        y += 4.0;
        // Each "key: what it does" stays whole.
        let help = self.help().replace("  ", "\u{1}").replace(' ', "\u{2}").replace('\u{1}', " ");
        for line in wrap_words(&help, width, |s| text_width(&s.replace('\u{2}', " ")) + 20.0) {
            text_at(&line.replace(' ', "   ").replace('\u{2}', " "), MARGIN, y, DIM_TEXT);
            y += LINE_H;
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn every_choice_is_on_a_tab() {
        let mut c = Customise::new(Settings::default());
        let mut shows = Vec::new();
        for tab in 0..TABS.len() {
            c.set_tab(tab);
            shows.extend(c.items().into_iter().filter_map(|i| if let Item::Show(s) = i { Some(s) } else { None }));
        }
        for s in Show::ALL {
            assert_eq!(shows.iter().filter(|x| **x == s).count(), 1, "{s:?}");
        }
        c.set_tab(0);
        assert_eq!(c.items().len(), Section::ALL.len());
    }

    #[test]
    fn sections_move_with_the_selection_and_stop_at_the_ends() {
        let mut c = Customise::new(Settings::default());
        c.move_selected(true);
        assert_eq!((c.selected, c.prefs), (0, Prefs::default()));
        c.move_selected(false);
        assert_eq!((c.selected, c.prefs.sections[1]), (1, Section::Floor));
        c.selected = Section::ALL.len() - 1;
        c.move_selected(false);
        assert_eq!(c.selected, Section::ALL.len() - 1);
        c.choose(Item::Section(Section::Turn));
        assert!(!c.prefs.has(Section::Turn));
        c.choose(Item::Size(150));
        assert_eq!(c.prefs.text_size, 150);
    }

    #[test]
    fn the_sample_has_something_in_most_sections() {
        let g = sample();
        assert_eq!(g.actors.len(), 3);
        assert!(g.actors[1..].iter().all(|a| g.in_view(a.pos)));
        assert!(g.player().body.parts.iter().any(|p| p.disabled));
        assert!(!g.status_lines(g.player()).is_empty());
        assert!(g.log.len() >= 6);
    }
}
