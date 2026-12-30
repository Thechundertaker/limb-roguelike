//! The main menu: shown when the game starts (Start, Encyclopedia, High
//! scores, Elemental chart, Quit; Continue and New run instead of Start if
//! there is a saved run) and over a paused run when Esc is pressed on the
//! map (Resume and New run instead of Start; Leave tutorial instead of New
//! run over the tutorial, or Skip tutorial, which asks first, in a player's
//! first run). At the end of that tutorial it asks whether to keep the
//! contextual hints (`Prompt::KeepHints`). The "Hints" toggle in the bottom right corner turns contextual hints on and off, and
//! "Customise UI" and "Sound" open `ui::customise` and `ui::sound_screen`. Nothing is generated until
//! Start is chosen, so a run's seed (when not given with `--seed`) comes
//! from the moment it starts. The menu only asks; `main.rs` does the
//! saving and loading.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::code_screen::{CodeScreen, Entry};
use super::customise::Customise;
use super::encyclopedia::Encyclopedia;
use super::prefs::Prefs;
use super::scores_screen::ScoresScreen;
use super::sound_screen::SoundScreen;
use super::*;
use crate::audio::Volumes;
use crate::input::{is_key_pressed, is_mouse_button_pressed};
use crate::save::{Header, Saved, VERSION};
use crate::scores::Score;
use crate::settings::Settings;
use crate::touch::{self, buttons};

const TITLE_SIZE: f32 = 72.0;
const TEXT_SIZE: f32 = 24.0;
const BUTTON_W: f32 = 240.0;
const BUTTON_H: f32 = 40.0;
const BUTTON_GAP: f32 = 10.0;
const LOW_GAP: f32 = 3.0;
/// The highest the first button goes, leaving room for the title.
const MENU_TOP: f32 = 110.0;
/// Width the title and buttons need beside the chart.
const COLUMN_W: f32 = 320.0;
/// Space left free on each side of the title.
const TITLE_MARGIN: f32 = 16.0;
/// Space between the Wu Xing chart and the window's right edge.
const CHART_GAP: f32 = 40.0;
pub(super) const BUTTON_COLOR: Color = Color::new(0.14, 0.14, 0.18, 1.0);

/// What the player picked on the main menu, for the main loop to carry
/// out. The encyclopedia and the chart are handled inside the menu.
#[derive(Clone, Copy, PartialEq, Eq, Debug)]
pub enum Choice {
    /// Back to the paused run.
    Resume,
    /// Load the saved run.
    Continue,
    /// Start a new run (ending the paused or saved one, if any), with the
    /// seed of the code typed in for it, if one was.
    NewRun(Option<u64>),
    /// Delete the saved run and stay in the menu.
    DeleteSave,
    /// Save the paused run, if any, and quit.
    Quit,
    /// Quit though the paused run couldn't be saved.
    QuitUnsaved,
    /// Start the tutorial (saving the paused run first, if any).
    Tutorial,
    /// Leave the tutorial for the main menu.
    LeaveTutorial,
    /// Go on to floor 1 from the tutorial, with contextual hints on or off.
    FirstFloor { hints: bool },
    /// Turn contextual hints on or off and stay in the menu.
    SetHints(bool),
    /// Keep what was picked on the "Customise UI" screen, which stays open.
    SetUi(Prefs),
    /// Keep what was picked on the "Sound" screen, which stays open.
    SetVolumes(Volumes),
}

/// A question that takes the menu's place until it is answered.
#[derive(Clone, PartialEq, Eq, Debug)]
pub enum Prompt {
    /// A new run would end the saved or paused one. With the seed of the code
    /// typed in for it, if one was.
    Abandon(Option<u64>),
    /// The save is from this other version.
    OtherVersion(String),
    /// The save couldn't be loaded, and why.
    LoadFailed(String),
    /// The run couldn't be saved on the way out, and why.
    SaveFailed(String),
    /// Skip the tutorial that starts the first run.
    SkipTutorial,
    /// The first run comes out of the tutorial: keep the hints?
    KeepHints,
    /// The tutorial was played to its end.
    TutorialComplete,
}

impl Prompt {
    /// Whether there is no going back from it.
    fn must_answer(&self) -> bool {
        *self == Prompt::KeepHints
    }

    fn lines(&self, paused: bool) -> Vec<String> {
        match self {
            Prompt::Abandon(_) if paused => vec!["Abandon your run?".to_string()],
            Prompt::Abandon(_) => vec!["Abandon your saved run?".to_string()],
            Prompt::OtherVersion(from) => {
                vec![
                    format!("This save is from {from} and you're on {VERSION}."),
                    "It may not load correctly.".to_string(),
                ]
            }
            Prompt::LoadFailed(why) => vec!["The save couldn't be loaded.".to_string(), format!("({why})")],
            Prompt::SaveFailed(why) => vec!["Your run couldn't be saved.".to_string(), format!("({why})")],
            Prompt::SkipTutorial => vec![
                "Skip the tutorial?".to_string(),
                "It takes a few minutes and shows how to stay alive.".to_string(),
            ],
            Prompt::KeepHints => vec![
                "Tutorial complete. From here on, death is final.".to_string(),
                "Keep getting tips when something new happens?".to_string(),
            ],
            Prompt::TutorialComplete => {
                vec!["Tutorial complete".to_string(), "The rest you will learn by dying.".to_string()]
            }
        }
    }

    /// The answers, each with what it does (None: back).
    pub fn answers(&self) -> Vec<(&'static str, Option<Choice>)> {
        match self {
            Prompt::Abandon(code) => vec![("No, keep it", None), ("Yes, abandon it", Some(Choice::NewRun(*code)))],
            Prompt::OtherVersion(_) => {
                vec![("Load anyway", Some(Choice::Continue)), ("Delete save", Some(Choice::DeleteSave)), ("Back", None)]
            }
            Prompt::LoadFailed(_) => vec![("Back", None), ("Delete save", Some(Choice::DeleteSave))],
            Prompt::SaveFailed(_) => vec![("Back", None), ("Quit anyway", Some(Choice::QuitUnsaved))],
            Prompt::SkipTutorial => vec![("No, keep playing it", None), ("Yes, skip it", Some(Choice::LeaveTutorial))],
            Prompt::KeepHints => vec![
                ("Yes, keep hints on", Some(Choice::FirstFloor { hints: true })),
                ("No, turn hints off", Some(Choice::FirstFloor { hints: false })),
            ],
            Prompt::TutorialComplete => vec![("Main menu", None)],
        }
    }
}

/// What the menu needs to know about the run and the files on disk.
#[derive(Clone, Default)]
pub struct MenuInfo {
    /// A run is paused under the menu: offer Resume, and Esc resumes.
    pub paused: bool,
    /// That run is saved on quitting (not a `--arena` fight).
    pub keeps_run: bool,
    /// The paused run is the tutorial.
    pub tutorial: bool,
    /// The tutorial that starts the player's first run is still to be played
    /// or skipped.
    pub first_run: bool,
    /// Contextual hints are on.
    pub hints: bool,
    /// For the "Customise UI" and "Sound" screens.
    pub settings: Settings,
    /// The saved run, when no run is paused.
    pub saved: Option<Saved>,
    /// Both lists, in `ScoreList::ALL`'s order.
    pub scores: [Vec<Score>; 2],
}

#[derive(Clone, Copy, PartialEq, Eq, Debug)]
enum Button {
    Resume,
    Continue,
    NewRun,
    EnterCode,
    Tutorial,
    LeaveTutorial,
    Encyclopedia,
    Scores,
    Chart,
    Customise,
    Sound,
    Quit,
}

enum View {
    Buttons,
    /// A question, with the selected answer.
    Prompt(Prompt, usize),
    Scores(ScoresScreen),
    Code(CodeScreen),
    Encyclopedia(Box<Encyclopedia>),
    Customise(Box<Customise>),
    Sound(SoundScreen),
    Chart,
}

pub struct MainMenu {
    info: MenuInfo,
    /// Opened from the map straight to a question: going back from it
    /// resumes the run instead of showing the menu.
    straight_to_prompt: bool,
    selected: usize,
    view: View,
    /// Mouse position last frame: hovering selects a button only when the
    /// mouse moves, so a mouse resting on a button doesn't fight the keys.
    last_mouse: Option<(f32, f32)>,
}

impl MainMenu {
    /// The menu, opened on `prompt` if there is one.
    pub fn new(info: MenuInfo, prompt: Option<Prompt>) -> MainMenu {
        let straight_to_prompt = info.paused && prompt.is_some();
        let view = prompt.map_or(View::Buttons, |p| View::Prompt(p, 0));
        MainMenu { info, straight_to_prompt, selected: 0, view, last_mouse: None }
    }

    /// Ask something in place of the menu.
    pub fn ask(&mut self, prompt: Prompt) {
        self.view = View::Prompt(prompt, 0);
    }

    /// The saved run is gone: back to the menu as it is without one.
    pub fn save_deleted(&mut self) {
        self.info.saved = None;
        self.selected = 0;
        self.view = View::Buttons;
    }

    /// Contextual hints were turned on or off.
    pub fn set_hints(&mut self, on: bool) {
        self.info.hints = on;
    }

    /// Whether it is asking if it may quit without saving.
    pub fn asks_to_quit_unsaved(&self) -> bool {
        matches!(self.view, View::Prompt(Prompt::SaveFailed(_), _))
    }

    /// Which view is open, and where its selection is (`ui::spot`).
    pub fn spot(&self) -> (u8, String) {
        match &self.view {
            View::Buttons => (0, spot(self.selected)),
            View::Prompt(_, selected) => (1, spot(selected)),
            View::Scores(s) => (2, s.spot()),
            View::Encyclopedia(e) => (3, e.spot()),
            View::Customise(c) => (4, c.spot()),
            View::Sound(s) => (5, s.spot()),
            View::Chart => (6, String::new()),
            View::Code(_) => (7, String::new()),
        }
    }

    fn buttons(&self) -> Vec<(&'static str, Button)> {
        let mut out = Vec::new();
        if self.info.tutorial {
            out.push(("Resume", Button::Resume));
            let leave = if self.info.first_run { "Skip tutorial" } else { "Leave tutorial" };
            out.push((leave, Button::LeaveTutorial));
        } else if self.info.paused {
            out.push(("Resume", Button::Resume));
            out.push(("New run", Button::NewRun));
        } else if self.info.saved.is_some() {
            out.push(("Continue", Button::Continue));
            out.push(("New run", Button::NewRun));
        } else {
            out.push(("Start", Button::NewRun));
        }
        if !self.info.tutorial {
            out.push(("Enter a subject code", Button::EnterCode));
            // Before that, Start leads there (Chig).
            if !self.info.first_run {
                out.push(("Tutorial", Button::Tutorial));
            }
        }
        out.push(("Encyclopedia", Button::Encyclopedia));
        out.push(("High scores", Button::Scores));
        out.push(("Elemental chart (C)", Button::Chart));
        out.push(("Customise UI", Button::Customise));
        out.push(("Sound", Button::Sound));
        out.push((if self.info.keeps_run { "Save and quit" } else { "Quit" }, Button::Quit));
        out
    }

    /// Whether the Sound screen is open.
    pub fn shows_sound(&self) -> bool {
        matches!(self.view, View::Sound(_))
    }

    /// Carry out a picked button: open its view or question here, or give
    /// the main loop its choice.
    fn pick(&mut self, button: Button) -> Option<Choice> {
        match button {
            Button::Resume => return Some(Choice::Resume),
            Button::Continue => match self.info.saved.as_ref().and_then(|s| s.header.as_ref()) {
                Some(h) if !h.is_this_version() => self.ask(Prompt::OtherVersion(h.version.clone())),
                _ => return Some(Choice::Continue),
            },
            Button::NewRun => return self.new_run(None),
            Button::EnterCode => self.view = View::Code(CodeScreen::default()),
            Button::Tutorial => return Some(Choice::Tutorial),
            Button::LeaveTutorial if self.info.first_run => self.ask(Prompt::SkipTutorial),
            Button::LeaveTutorial => return Some(Choice::LeaveTutorial),
            Button::Quit => return Some(Choice::Quit),
            Button::Encyclopedia => self.view = View::Encyclopedia(Box::default()),
            Button::Scores => self.view = View::Scores(ScoresScreen::default()),
            Button::Chart => self.view = View::Chart,
            Button::Customise => self.view = View::Customise(Box::new(Customise::new(self.info.settings))),
            Button::Sound => self.view = View::Sound(SoundScreen::new(self.info.settings.volumes)),
        }
        None
    }

    /// Start a new run, from a typed-in code if there is one. It asks first
    /// if that ends another.
    fn new_run(&mut self, code: Option<u64>) -> Option<Choice> {
        if !self.info.keeps_run && self.info.saved.is_none() {
            return Some(Choice::NewRun(code));
        }
        self.ask(Prompt::Abandon(code));
        None
    }

    /// Carry out an answer to a question (None: back).
    fn answer(&mut self, answer: Option<Choice>) -> Option<Choice> {
        if answer.is_none() {
            if self.straight_to_prompt {
                return Some(Choice::Resume);
            }
            self.view = View::Buttons;
        }
        answer
    }

    /// Where the Wu Xing chart goes, if the window has room for it beside
    /// the buttons: (left, top, cell width, cell height). Tries full-size
    /// cells, then smaller ones; None in a small window.
    fn chart_rect() -> Option<(f32, f32, f32, f32)> {
        let (sw, sh) = (screen_width(), screen_height());
        [(11.0, 19.0), (9.0, 16.0)].into_iter().find_map(|(cw, ch)| {
            let (w, h) = wuxing::size(cw, ch);
            let fits = sw >= w + COLUMN_W + 3.0 * CHART_GAP && sh >= h + 70.0;
            fits.then(|| ((sw - w - CHART_GAP).floor(), ((sh - 30.0 - h) / 2.0).floor().max(10.0), cw, ch))
        })
    }

    /// Centre line of the title and buttons: the middle of the window, or
    /// of the space left of the chart.
    fn column_cx() -> f32 {
        match Self::chart_rect() {
            Some((x, ..)) => (x / 2.0).floor(),
            None => (screen_width() / 2.0).floor(),
        }
    }

    /// Left, top, width and height of button `i` of `labels`, centred under
    /// the title and wide enough for the longest label. In a low window
    /// they move up, then get lower, so the last one clears the help line.
    fn button_rect(i: usize, labels: &[&str]) -> (f32, f32, f32, f32) {
        let text_w = labels.iter().map(|l| measure_text(l, None, TEXT_SIZE as u16, 1.0).width).fold(0.0, f32::max);
        let w = BUTTON_W.max(text_w + 24.0);
        let x = (Self::column_cx() - w / 2.0).floor().max(4.0);
        let n = labels.len() as f32;
        let bottom = screen_height() - 34.0;
        let step = ((bottom - MENU_TOP) / n).floor().clamp(BUTTON_GAP + 24.0, BUTTON_H + BUTTON_GAP);
        let top = (screen_height() / 2.0 - 40.0).min(bottom - n * step).floor().max(MENU_TOP);
        // In a low window the buttons move together, so that Continue keeps
        // room for its second line.
        let gap = if step < BUTTON_H { LOW_GAP } else { BUTTON_GAP };
        (x, top + i as f32 * step, w, step - gap)
    }

    /// The hints toggle in the bottom right corner: its label, and left,
    /// top, width and height. It sits above the help line where the window
    /// is too narrow for both.
    fn hints_toggle(&self) -> (&'static str, (f32, f32, f32, f32)) {
        let label = if self.info.hints { "Hints: On [H]" } else { "Hints: Off [H]" };
        let w = measure_text(label, None, 20, 1.0).width + 16.0;
        let x = (screen_width() - w - 8.0).floor();
        let help_w = measure_text(self.help(), None, 20, 1.0).width;
        let clear = (screen_width() + help_w) / 2.0 + 8.0 <= x;
        let y = screen_height() - if clear { 34.0 } else { 64.0 };
        (label, (x, y, w, 26.0))
    }

    /// The controls line at the bottom.
    fn help(&self) -> &'static str {
        if matches!(&self.view, View::Prompt(p, _) if p.must_answer()) {
            "Up/Down: select   Enter or click: choose"
        } else if matches!(self.view, View::Prompt(..)) {
            "Up/Down: select   Enter or click: choose   Esc: back"
        } else if self.info.paused {
            "Up/Down: select   Enter or click: choose   C: elemental chart   Esc: resume"
        } else {
            "Up/Down: select   Enter or click: choose   C: elemental chart"
        }
    }

    /// Move `selected` over the buttons `labels` with this frame's keys and mouse,
    /// and return the one picked, if any.
    fn select(&mut self, selected: &mut usize, labels: &[&str]) -> Option<usize> {
        let n = labels.len();
        if any_pressed(&[KeyCode::Up, KeyCode::W, KeyCode::Kp8]) {
            *selected = (*selected + n - 1) % n;
        }
        if any_pressed(&[KeyCode::Down, KeyCode::X, KeyCode::Kp2]) {
            *selected = (*selected + 1) % n;
        }
        let mut picked = None;
        let mouse = mouse_position();
        let moved = self.last_mouse.is_some_and(|m| m != mouse);
        self.last_mouse = Some(mouse);
        for i in 0..n {
            let (x, y, w, h) = Self::button_rect(i, labels);
            if mouse_in(x, y, w, h) {
                if moved {
                    *selected = i;
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    *selected = i;
                    picked = Some(i);
                }
            }
        }
        if any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]) {
            picked = Some(*selected);
        }
        picked
    }

    /// The buttons for fingers.
    pub fn touch_sheet(&self) -> touch::Sheet {
        match &self.view {
            View::Encyclopedia(_) => return Encyclopedia::touch_sheet(),
            View::Code(_) => return CodeScreen::touch_sheet(),
            _ => touch::drop_letters(),
        }
        match &self.view {
            View::Customise(c) => buttons::full(c.touch_buttons()),
            View::Sound(_) => buttons::full(vec![buttons::esc("back")]),
            View::Chart => buttons::full(vec![buttons::esc("back")]),
            View::Scores(_) => buttons::full(vec![buttons::esc("back"), buttons::tab("list")]),
            View::Prompt(p, _) if p.must_answer() => buttons::full(buttons::choices()),
            View::Buttons if !self.info.paused => buttons::full(buttons::choices()),
            View::Prompt(..) => buttons::full(buttons::chooser("back")),
            View::Buttons => buttons::full(buttons::chooser("resume")),
            View::Encyclopedia(_) | View::Code(_) => touch::Sheet::default(),
        }
    }

    /// Read this frame's input. On the buttons: Up/Down (or W/X) move the
    /// selection, Enter or Space picks it, a click picks the button under
    /// the mouse, C opens the elemental chart, H or a click on the toggle
    /// turns hints on or off and Esc resumes a paused run.
    /// The chart closes with C or Esc, the high scores and the encyclopedia
    /// with Esc; Esc goes back from a question.
    pub fn update(&mut self) -> Option<Choice> {
        match &mut self.view {
            View::Encyclopedia(e) => {
                if !e.update() {
                    self.view = View::Buttons;
                }
                return None;
            }
            View::Customise(c) => {
                let open = c.update();
                let prefs = c.prefs;
                if !open {
                    self.view = View::Buttons;
                }
                let changed = std::mem::replace(&mut self.info.settings.ui, prefs) != prefs;
                return changed.then_some(Choice::SetUi(prefs));
            }
            View::Sound(s) => {
                let open = s.update();
                let volumes = s.volumes;
                if !open {
                    self.view = View::Buttons;
                }
                let changed = std::mem::replace(&mut self.info.settings.volumes, volumes) != volumes;
                return changed.then_some(Choice::SetVolumes(volumes));
            }
            View::Chart => {
                if any_pressed(&[KeyCode::Escape, KeyCode::C]) || is_mouse_button_pressed(MouseButton::Left) {
                    self.view = View::Buttons;
                }
                return None;
            }
            View::Scores(s) => {
                if !s.update() {
                    self.view = View::Buttons;
                }
                return None;
            }
            View::Code(c) => match c.update() {
                Entry::Typing => return None,
                Entry::Back => {
                    self.view = View::Buttons;
                    return None;
                }
                Entry::Play(seed) => return self.new_run(Some(seed)),
            },
            View::Prompt(prompt, selected) => {
                let (answers, mut at) = (prompt.answers(), *selected);
                let must_answer = prompt.must_answer();
                let labels: Vec<&str> = answers.iter().map(|a| a.0).collect();
                let picked = self.select(&mut at, &labels);
                if let View::Prompt(_, selected) = &mut self.view {
                    *selected = at;
                }
                if is_key_pressed(KeyCode::Escape) && !must_answer {
                    return self.answer(None);
                }
                return picked.and_then(|i| self.answer(answers[i].1));
            }
            View::Buttons => {}
        }
        let buttons = self.buttons();
        let mut at = self.selected;
        let labels: Vec<&str> = buttons.iter().map(|b| b.0).collect();
        let mut picked = self.select(&mut at, &labels).map(|i| buttons[i].1);
        self.selected = at;
        let (_, (x, y, w, h)) = self.hints_toggle();
        if is_key_pressed(KeyCode::H) || (is_mouse_button_pressed(MouseButton::Left) && mouse_in(x, y, w, h)) {
            return Some(Choice::SetHints(!self.info.hints));
        }
        if is_key_pressed(KeyCode::C) {
            picked = Some(Button::Chart);
        }
        if self.info.paused && is_key_pressed(KeyCode::Escape) {
            picked = Some(Button::Resume);
        }
        self.pick(picked?)
    }

    /// Draw the menu filling the window (the caller clears it first).
    pub fn draw(&self) {
        match &self.view {
            View::Encyclopedia(e) => return e.draw(),
            View::Chart => return element_chart::draw(),
            View::Customise(c) => return c.draw(),
            View::Sound(s) => return s.draw(),
            View::Scores(s) => return s.draw(&self.info.scores),
            View::Code(c) => return c.draw(),
            View::Buttons | View::Prompt(..) => {}
        }
        let prompt = match &self.view {
            View::Prompt(p, selected) => Some((p, *selected)),
            _ => None,
        };
        let buttons: Vec<&str> = match prompt {
            Some((p, _)) => p.answers().into_iter().map(|(label, _)| label).collect(),
            None => self.buttons().into_iter().map(|(label, _)| label).collect(),
        };
        let selected_now = prompt.map_or(self.selected, |(_, at)| at);
        let column = Self::column_cx();
        let centred_at = |cx: f32, s: &str, size: f32, y: f32, color: Color| {
            let w = measure_text(s, None, size as u16, 1.0).width;
            draw_text(s, (cx - w / 2.0).floor(), y, size, color);
        };
        let centred = |s: &str, size: f32, y: f32, color: Color| centred_at(column, s, size, y, color);
        if let Some((x, y, cw, ch)) = Self::chart_rect() {
            wuxing::draw(x, y, cw, ch);
        }
        let (_, first_y, ..) = Self::button_rect(0, &buttons);
        let title_y = first_y - 60.0;
        if let Some((p, _)) = prompt {
            let lines = p.lines(self.info.paused);
            for (i, line) in lines.iter().enumerate() {
                centred(line, TEXT_SIZE, first_y - 30.0 - (lines.len() - 1 - i) as f32 * 28.0, TEXT_COLOR);
            }
        } else {
            title::draw(column, title_y, TITLE_SIZE, 2.0 * (column - TITLE_MARGIN), PLAYER_COLOR);
            let sub = if self.info.paused { "paused".to_string() } else { format!("version {VERSION}") };
            centred(&sub, 20.0, title_y + 30.0, DIM_TEXT);
        }

        // Under "Continue": which run it is.
        let run = match &self.info.saved {
            Some(s) if prompt.is_none() && !self.info.paused => {
                Some(s.header.as_ref().map_or_else(|| "damaged save".to_string(), Header::summary))
            }
            _ => None,
        };
        for (i, label) in buttons.iter().enumerate() {
            let (x, y, bw, bh) = Self::button_rect(i, &buttons);
            let selected = i == selected_now;
            draw_rectangle(x, y, bw, bh, BUTTON_COLOR);
            if selected {
                draw_rectangle(x, y, bw, bh, HOVER_COLOR);
            }
            let border = if selected { HIGHLIGHT } else { PANEL_BORDER };
            draw_rectangle_lines(x, y, bw, bh, 2.0, border);
            let color = if selected { HIGHLIGHT } else { TEXT_COLOR };
            let w = measure_text(label, None, TEXT_SIZE as u16, 1.0).width;
            let note = run.as_ref().filter(|_| i == 0);
            let baseline = if note.is_some() { y + bh / 2.0 } else { y + (bh / 2.0).floor() + 8.0 };
            draw_text(label, (x + (bw - w) / 2.0).floor(), baseline, TEXT_SIZE, color);
            if let Some(note) = note {
                centred_at(x + bw / 2.0, note, 16.0, y + bh - (bh * 0.15).min(6.0), DIM_TEXT);
            }
        }

        if prompt.is_none() {
            let (label, (x, y, w, h)) = self.hints_toggle();
            let hot = mouse_in(x, y, w, h);
            draw_rectangle(x, y, w, h, BUTTON_COLOR);
            draw_rectangle_lines(x, y, w, h, 2.0, if hot { HIGHLIGHT } else { PANEL_BORDER });
            draw_text(label, x + 8.0, y + 18.0, 20.0, if self.info.hints { TEXT_COLOR } else { DIM_TEXT });
        }
        centred_at(screen_width() / 2.0, self.help(), 20.0, screen_height() - 16.0, DIM_TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    fn saved(version: &str) -> Option<Saved> {
        let header = Header { version: version.to_string(), floor: 3, score: "12.5".to_string(), turns: 240 };
        Some(Saved { header: Some(header) })
    }

    fn labels(m: &MainMenu) -> Vec<&'static str> {
        m.buttons().into_iter().map(|(l, _)| l).collect()
    }

    #[test]
    fn a_saved_run_puts_continue_on_top_and_new_run_asks_first() {
        let mut m = MainMenu::new(MenuInfo { saved: saved(VERSION), ..Default::default() }, None);
        assert_eq!(
            labels(&m),
            [
                "Continue",
                "New run",
                "Enter a subject code",
                "Tutorial",
                "Encyclopedia",
                "High scores",
                "Elemental chart (C)",
                "Customise UI",
                "Sound",
                "Quit"
            ]
        );
        assert_eq!(m.info.saved.as_ref().unwrap().header.as_ref().unwrap().summary(), "Floor 3, score 12.5, turn 240");
        assert_eq!(m.pick(Button::NewRun), None);
        assert!(matches!(&m.view, View::Prompt(Prompt::Abandon(None), 0)));
        // No goes back to the menu, yes starts the run.
        assert_eq!(Prompt::Abandon(None).answers()[0].1, None);
        assert_eq!(m.answer(None), None);
        assert!(matches!(m.view, View::Buttons));
        assert_eq!(m.answer(Prompt::Abandon(None).answers()[1].1), Some(Choice::NewRun(None)));
        assert_eq!(m.pick(Button::Continue), Some(Choice::Continue));
        m.save_deleted();
        assert_eq!(labels(&m)[0], "Start");
        assert_eq!(m.pick(Button::NewRun), Some(Choice::NewRun(None)));
    }

    #[test]
    fn a_typed_code_asks_before_it_ends_a_run_and_is_kept_through_the_question() {
        let mut m = MainMenu::new(MenuInfo::default(), None);
        assert_eq!(m.new_run(Some(42)), Some(Choice::NewRun(Some(42))));
        for info in [
            MenuInfo { saved: saved(VERSION), ..Default::default() },
            MenuInfo { paused: true, keeps_run: true, ..Default::default() },
        ] {
            let mut m = MainMenu::new(info, None);
            assert_eq!(m.new_run(Some(42)), None);
            let View::Prompt(p, 0) = &m.view else { panic!("no question") };
            assert_eq!(p.answers()[1].1, Some(Choice::NewRun(Some(42))));
        }
    }

    #[test]
    fn a_save_from_another_version_warns_before_loading() {
        let mut m = MainMenu::new(MenuInfo { saved: saved("0.0.1"), ..Default::default() }, None);
        assert_eq!(m.pick(Button::Continue), None);
        let View::Prompt(p, _) = &m.view else { panic!("no warning") };
        assert_eq!(p.lines(false)[0], format!("This save is from 0.0.1 and you're on {VERSION}."));
        let answers: Vec<_> = p.answers();
        assert_eq!(answers.iter().map(|a| a.0).collect::<Vec<_>>(), ["Load anyway", "Delete save", "Back"]);
        assert_eq!(answers[0].1, Some(Choice::Continue));
        assert_eq!(answers[1].1, Some(Choice::DeleteSave));
    }

    #[test]
    fn the_tutorial_has_no_button_before_the_first_run() {
        let m = MainMenu::new(MenuInfo { first_run: true, ..Default::default() }, None);
        assert_eq!(labels(&m)[..3], ["Start", "Enter a subject code", "Encyclopedia"]);
        assert!(labels(&MainMenu::new(MenuInfo::default(), None)).contains(&"Tutorial"));
    }

    #[test]
    fn skipping_the_first_runs_tutorial_asks_first() {
        let info = MenuInfo { paused: true, tutorial: true, first_run: true, ..Default::default() };
        let mut m = MainMenu::new(info, None);
        assert_eq!(labels(&m)[..2], ["Resume", "Skip tutorial"]);
        assert_eq!(m.pick(Button::LeaveTutorial), None);
        assert!(matches!(&m.view, View::Prompt(Prompt::SkipTutorial, 0)));
        let answers = Prompt::SkipTutorial.answers();
        assert_eq!(answers[0].1, None, "the answer already chosen skips nothing");
        assert_eq!(m.answer(answers[1].1), Some(Choice::LeaveTutorial));
    }

    #[test]
    fn the_end_of_the_first_runs_tutorial_asks_about_hints() {
        let hints: Vec<_> = Prompt::KeepHints.answers().into_iter().map(|a| a.1).collect();
        assert_eq!(hints, [true, false].map(|hints| Some(Choice::FirstFloor { hints })));
        assert!(Prompt::KeepHints.must_answer());
        assert!(!Prompt::SkipTutorial.must_answer());
    }

    #[test]
    fn the_tutorial_can_be_left_but_not_restarted_as_a_run() {
        let mut m = MainMenu::new(MenuInfo { paused: true, tutorial: true, ..Default::default() }, None);
        assert_eq!(
            labels(&m),
            [
                "Resume",
                "Leave tutorial",
                "Encyclopedia",
                "High scores",
                "Elemental chart (C)",
                "Customise UI",
                "Sound",
                "Quit"
            ]
        );
        assert_eq!(m.pick(Button::LeaveTutorial), Some(Choice::LeaveTutorial));
        let mut m = MainMenu::new(MenuInfo::default(), None);
        assert_eq!(labels(&m)[..2], ["Start", "Enter a subject code"]);
        assert_eq!(m.pick(Button::Tutorial), Some(Choice::Tutorial));
    }

    #[test]
    fn a_question_asked_on_the_map_goes_back_to_the_map() {
        let info = MenuInfo { paused: true, keeps_run: true, ..Default::default() };
        let mut m = MainMenu::new(info.clone(), Some(Prompt::Abandon(None)));
        assert_eq!(m.answer(None), Some(Choice::Resume));
        // Asked from the paused menu, it goes back to that.
        let mut m = MainMenu::new(info, None);
        assert_eq!(labels(&m).last(), Some(&"Save and quit"));
        assert_eq!(m.pick(Button::NewRun), None);
        assert_eq!(m.answer(None), None);
        // A run that isn't kept (an arena fight) just restarts.
        let mut m = MainMenu::new(MenuInfo { paused: true, ..Default::default() }, None);
        assert_eq!(m.pick(Button::NewRun), Some(Choice::NewRun(None)));
    }
}
