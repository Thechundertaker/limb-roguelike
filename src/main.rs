//! Window, input and the main loop. Rules live in `game.rs` and `body.rs`;
//! drawing and screens live in `ui/`.

// Release builds on Windows open no console window beside the game.
#![cfg_attr(all(windows, not(debug_assertions)), windows_subsystem = "windows")]

mod alien_script;
mod audio;
mod autosave;
mod body;
mod element;
mod creatures;
// The cross-module test files live in src/tests/ (one file per feature or review).
#[cfg(test)]
mod tests;
mod game;
mod hints;
mod input;
mod items;
mod item_roll;
mod item_body;
mod key_input;
mod map_keys;
mod first_run;
mod fov;
mod map;
mod mapgen;
mod mutate;
mod names;
mod platform;
mod rng;
mod save;
mod scores;
mod settings;
mod rules;
mod status;
mod subject_code;
mod theme;
mod touch;
mod consumables;
mod window_focus;
#[cfg(test)]
mod run_sim;
#[cfg(test)]
mod sim;
#[cfg(test)]
mod test_util;
mod ui;

use creatures::conqueror_builder::Conqueror;
use macroquad::prelude::*;
use ui::scale::{draw_text, mouse_position, screen_height, screen_width};

use audio::Beep;
use autosave::Autosave;
use game::{Action, Game, RunState};
use hints::HintWatch;
use input::{
    get_char_pressed, is_key_down, is_key_pressed, is_mouse_button_down, is_mouse_button_pressed, mouse_wheel,
};
use key_input::*;
use macroquad::miniquad::{window::set_mouse_cursor, CursorIcon};
use map::distance;
use map_keys::*;
use save::Store;
use scores::{Score, ScoreList};
use settings::Settings;
use theme::Theme;
use ui::abilities::AbilitiesScreen;
use ui::attack_menu::AttackMenu;
use ui::body_screen::BodyScreen;
use ui::boss_picks::PicksScreen;
use ui::cutscene::Cutscene;
use ui::ending::EndingScreen;
use ui::graft_table::TableScreen;
use ui::hits::Hits;
use ui::inspect::InspectScreen;
use ui::keys_screen::{KeysFor, KeysScreen};
use ui::main_menu::{Choice, MainMenu, MenuInfo, Prompt};
use ui::message_log::LogScreen;
use ui::ranged::{RangedMemory, RangedScreen};
use ui::run_info::RunInfo;
use ui::scale::Room;
use ui::special_ui::{PrizeScreen, ShrineScreen};
use ui::stairs_menu::StairsMenu;
use ui::{Border, Layout, ScreenResult};

/// Seconds between steps when walking along a mouse-clicked path.
const AUTO_STEP_DELAY: f64 = 0.06;

/// GUESS: seconds to wait after a zoom or window-size change before saving the
/// settings, so a burst of wheel notches writes the file once.
const SAVE_DELAY: f64 = 0.5;

fn window_conf() -> Conf {
    // The window opens at the size it had last time.
    let s = Settings::load();
    Conf {
        window_title: ui::title::NAME.to_owned(),
        window_width: s.window_w.clamp(640.0, 4000.0) as i32,
        window_height: s.window_h.clamp(480.0, 3000.0) as i32,
        window_resizable: true,
        platform: platform::conf(),
        ..Default::default()
    }
}

/// Zoom, panel sizes and the dragging of panel borders. Lives outside the
/// `Game`, so a new run keeps it; saved to the settings file.
struct UiState {
    settings: Settings,
    /// The border being dragged, while the left button is held.
    drag: Option<Border>,
    /// When to write the settings file next, if they changed.
    save_at: Option<f64>,
    cursor: CursorIcon,
}

impl UiState {
    fn new() -> UiState {
        UiState { settings: Settings::load(), drag: None, save_at: None, cursor: CursorIcon::Default }
    }

    /// The player's UI choices and text size take effect, for `mode`'s
    /// screen.
    fn begin_frame(&self, mode: &Mode, game: &Game) {
        let room = match mode {
            Mode::Body(_)
            | Mode::Inspect(_)
            | Mode::Shrine(_)
            | Mode::Table(_)
            | Mode::Prizes(_)
            | Mode::Picks(_)
            | Mode::Keys(..)
            | Mode::Run(_) => Room::Body,
            // The last screen lists the body beside the last messages, and a
            // phone is too low for one over the other.
            Mode::Map if touch::on() && game.state != RunState::Playing => Room::Body,
            _ => Room::Map,
        };
        touch::set_sheet(|| touch::buttons::of_mode(mode, game));
        begin_frame(&self.settings, room);
        // What the player hides of their own body still shows for a
        // creature they look at.
        if matches!(mode, Mode::Inspect(_) | Mode::Run(_) | Mode::Picks(_)) {
            ui::prefs::set(self.settings.ui.with_body_shown());
        }
    }

    fn layout(&self, game: &Game) -> Layout {
        let screen = (screen_width(), screen_height());
        Layout::new(screen, &self.settings, (game.map.width, game.map.height), game.player().pos)
    }

    fn changed(&mut self, delay: f64) {
        self.save_at = Some(get_time() + delay);
    }

    /// Zoom with the wheel (over the map) or +/- keys, and drag panel
    /// borders. Only on the plain map view: menus cover the panels and use
    /// the wheel themselves. Returns true if the mouse is busy with a
    /// border this frame (hovering or dragging), so it should not also
    /// pick a map tile.
    fn update(&mut self, game: &Game, map_view: bool) -> bool {
        let (sw, sh) = (screen_width(), screen_height());
        // The window's own pixels, whatever the text size.
        let window = ui::scale::window_size();
        if window != (self.settings.window_w, self.settings.window_h) {
            (self.settings.window_w, self.settings.window_h) = window;
            self.changed(SAVE_DELAY);
        }
        let lay = self.layout(game);
        let (mx, my) = mouse_position();
        let mut busy = false;
        if let Some(border) = self.drag {
            busy = true;
            match border {
                Border::Sidebar => self.settings.sidebar_w = sw - mx,
                Border::Log => self.settings.log_h = sh - my,
            }
            let (s, l) = ui::clamp_panels(sw, sh, self.settings.sidebar_w, self.settings.log_h);
            self.settings.sidebar_w = s;
            self.settings.log_h = l;
            if !is_mouse_button_down(MouseButton::Left) {
                self.drag = None;
                self.changed(0.0);
            }
        } else if map_view {
            for border in [Border::Sidebar, Border::Log] {
                ui::scale::add_handle(lay.border_grab(border));
            }
            if let Some(border) = lay.border_at(mx, my) {
                busy = true;
                if is_mouse_button_pressed(MouseButton::Left) {
                    self.drag = Some(border);
                }
            }
        }

        if map_view {
            let mut steps = 0;
            let wheel = mouse_wheel().1;
            if wheel != 0.0 && lay.in_map_area(mx, my) && self.drag.is_none() {
                steps += wheel.signum() as i32;
            }
            if ui::any_pressed(&[KeyCode::Equal, KeyCode::KpAdd]) {
                steps += 1;
            }
            if ui::any_pressed(&[KeyCode::Minus, KeyCode::KpSubtract]) {
                steps -= 1;
            }
            if steps != 0 {
                let (min, max) = lay.zoom_limits();
                let z = ui::step_zoom(lay.zoom, steps, min, max) * ui::scale::zoom_unit();
                if z != self.settings.zoom {
                    self.settings.zoom = z;
                    self.changed(SAVE_DELAY);
                }
            }
        }

        // A resize cursor over (or while dragging) a border.
        let cursor = match self.hot_border(&lay, map_view) {
            Some(Border::Sidebar) => CursorIcon::EWResize,
            Some(Border::Log) => CursorIcon::NSResize,
            None => CursorIcon::Default,
        };
        if cursor != self.cursor {
            set_mouse_cursor(cursor);
            self.cursor = cursor;
        }

        if self.drag.is_none() && self.save_at.is_some_and(|t| get_time() >= t) {
            self.settings.save();
            self.save_at = None;
        }
        busy
    }

    /// The border to highlight: the one dragged, else the one under the
    /// mouse on the map view.
    fn hot_border(&self, lay: &Layout, map_view: bool) -> Option<Border> {
        let (mx, my) = mouse_position();
        self.drag.or(if map_view { lay.border_at(mx, my) } else { None })
    }
}

/// Put the player's UI choices and text size in force. Every frame loop
/// calls it first.
fn begin_frame(settings: &Settings, room: Room) {
    ui::prefs::set(settings.ui);
    ui::scale::begin(settings.ui.text_size, room);
}

/// A mouse-clicked walk in progress.
struct AutoWalk {
    path: Vec<(i32, i32)>,
    /// Enemies already in view when the walk started; a new one stops it.
    seen_at_start: Vec<u32>,
    next_step_at: f64,
}

/// What has the keyboard and mouse right now.
enum Mode {
    Map,
    /// F was pressed with several creatures adjacent: the next direction
    /// key picks which one to attack.
    ChooseTarget,
    Attack(AttackMenu),
    Body(BodyScreen),
    /// T: choose something to throw or fire, then a target on the map.
    Ranged(RangedScreen),
    /// J: the next direction key picks which way to leap.
    Leap,
    /// A wall step's key: the next direction key picks the wall.
    WallStep,
    /// V over a creature in view, or a middle-click on it: its body,
    /// read-only. Takes no game time.
    Inspect(InspectScreen),
    /// B: the abilities screen (modes and keys 1-9). Takes no game time.
    Abilities(AbilitiesScreen),
    /// I, also on the death screen: what this run has taught the player.
    /// Takes no game time.
    Run(RunInfo),
    /// L, also on the death screen: every message of the run.
    Log(LogScreen),
    /// `?`: the list of keys, over the screen it was asked for on.
    Keys(KeysScreen, Box<Mode>),
    /// Enter on a shrine's altar: choose what to give and what gets the gift.
    Shrine(ShrineScreen),
    /// Enter on a graft room's table: choose one of its operations.
    Table(TableScreen),
    /// V over a vault's prize, or on one: the prizes side by side.
    Prizes(PrizeScreen),
    /// `>` or Enter on open stairs: pick one of two floors.
    Stairs(StairsMenu),
    /// A fed boss died: take parts of its body.
    Picks(PicksScreen),
    /// Freedom is won: the aliens' offer, until it is answered.
    Ending(EndingScreen),
    /// The run ended in the core: the last cutscene, over the last screen.
    Fused(Cutscene),
}

impl Mode {
    /// Where the open screen's selection is (`ui::spot`): when it moves,
    /// the menus' small sound is heard. None for screens without one.
    fn spot(&self) -> Option<String> {
        match self {
            Mode::Attack(menu) => menu.spot(),
            Mode::Body(screen) => Some(screen.spot()),
            Mode::Ranged(screen) => Some(screen.spot()),
            Mode::Inspect(screen) => Some(screen.spot()),
            Mode::Abilities(screen) => Some(screen.spot()),
            Mode::Run(screen) => Some(screen.spot()),
            Mode::Shrine(screen) => Some(screen.spot()),
            Mode::Table(screen) => Some(screen.spot()),
            Mode::Stairs(menu) => Some(menu.spot()),
            Mode::Picks(screen) => Some(screen.spot()),
            Mode::Ending(screen) => Some(screen.spot()),
            Mode::Map
            | Mode::ChooseTarget
            | Mode::Leap
            | Mode::WallStep
            | Mode::Log(_)
            | Mode::Keys(..)
            | Mode::Fused(_)
            | Mode::Prizes(_) => None,
        }
    }
}

/// The seed of a new run, and whether it was asked for: by a typed-in code,
/// else by `--seed=`, else one nobody chose. The flag's first run has its own
/// seed and the ones after it (`last` is the run before) others that follow.
fn pick_seed(typed: Option<u64>, flag: Option<u64>, last: Option<u64>) -> (u64, bool) {
    match (typed, flag) {
        (Some(seed), _) => (seed, true),
        (None, Some(seed)) => (last.map_or(seed, |l| seed.wrapping_add(l).wrapping_add(1)), true),
        (None, None) => (subject_code::scrambled((macroquad::miniquad::date::now() * 1000.0) as u64), false),
    }
}

/// What the prisoner of `--arena=prisoner` is worth: little, as the player has
/// only just begun.
const PRISONER_TRIAL: f32 = 60.0;

/// A new game; `--arena=rat|cat|dog|beetle|hound|crab|ape` starts with only that creature,
/// a few steps away, for quickly trying a fight. `--arena=prisoner` starts the
/// run's condemned conqueror there.
fn new_game(seed: u64) -> Game {
    let arena = std::env::args().skip(1).find_map(|a| a.strip_prefix("--arena=").map(str::to_string));
    // `--theme=flooded` gives every floor that theme, for trying it out.
    let theme = std::env::args().skip(1).find_map(|a| a.strip_prefix("--theme=").and_then(theme::Theme::parse));
    // The arena is the fixed test hall; a normal run starts on floor 1.
    let mut game = if arena.is_some() { Game::arena(seed) } else { Game::new_themed(seed, theme) };
    // `--gear` puts one of every item on your tile, for trying them out.
    if std::env::args().any(|a| a == "--gear") {
        game.add_test_kit();
    }
    if let Some(name) = arena {
        if let Some(species) = game::Species::ALL.into_iter().find(|s| s.key() == name) {
            let me = game.player().pos;
            game.place_only_enemy(species, (me.0 + 3, me.1));
            game.message(format!("Arena: just you and {}.", game::floors::with_article(&name)));
        } else if name == "prisoner" {
            let me = game.player().pos;
            game.actors.truncate(1);
            game.add_conqueror(Conqueror::Prisoner, PRISONER_TRIAL, (me.0 + 3, me.1));
        }
    }
    game
}

/// What the main menu ended in.
enum Next {
    Resume,
    /// With the seed of the code typed in, if one was.
    NewRun(Option<u64>),
    /// The saved run, loaded.
    Loaded(Box<Game>),
    Tutorial,
    /// Out of the tutorial, to the main menu.
    LeaveTutorial,
    /// The run is saved (or there is none, or the player gave it up).
    Quit,
}

/// Whether leaving this run saves it: a living one, and not a `--arena`
/// fight or the tutorial, which never touch the save.
fn keeps_run(game: &Game) -> bool {
    game.state == RunState::Playing && is_real_run(game)
}

/// Whether this is a run that is saved, scored and given hints: not a
/// `--arena` fight and not the tutorial.
fn is_real_run(game: &Game) -> bool {
    !game.arena && game.tutorial.is_none()
}

/// The floor whose background is heard: that of a living run, also under the
/// main menu. Without one it is quiet, except on the Sound screen, whose
/// volumes need something to be heard by. GUESS.
fn floor_heard(run: Option<&Game>, sound_screen: bool) -> Option<Theme> {
    let living = run.filter(|g| g.state == RunState::Playing);
    living.map(|g| g.theme).or(sound_screen.then_some(Theme::Halls))
}

/// Show the main menu, over `run` if there is one, until something is
/// picked that ends it; saving and loading happen here, so what goes wrong
/// is asked about in the menu. `prompt` opens it on a question. Its own
/// frames, so the run underneath is frozen.
async fn run_menu(store: &Store, settings: &mut Settings, run: Option<&Game>, prompt: Option<Prompt>) -> Next {
    let paused = run.is_some_and(|g| g.state == RunState::Playing);
    let to_save = run.filter(|g| keeps_run(g));
    let info = MenuInfo {
        paused,
        keeps_run: to_save.is_some(),
        tutorial: run.is_some_and(|g| g.tutorial.is_some()),
        first_run: !settings.tutorial_offered,
        hints: settings.hints,
        settings: *settings,
        saved: if paused { None } else { store.saved() },
        scores: ScoreList::ALL.map(|list| store.scores(list)),
    };
    let mut menu = MainMenu::new(info, prompt);
    // The Esc that opened it is still "pressed" this frame: read input
    // from the next frame on, or it would resume at once.
    let mut first = true;
    loop {
        touch::read();
        touch::set_sheet(|| menu.touch_sheet());
        begin_frame(settings, Room::Map);
        refresh_key_repeat();
        let before = menu.spot();
        let mut choice = if first { None } else { menu.update() };
        let after = menu.spot();
        match choice {
            // It is heard by itself.
            Some(Choice::SetVolumes(_)) => {}
            Some(_) => audio::beep(Beep::Choose),
            None if after.0 != before.0 => audio::beep(Beep::Choose),
            None if after != before => audio::beep(Beep::Move),
            None => {}
        }
        audio::set_floor(floor_heard(run, menu.shows_sound()));
        keep_going();
        first = false;
        if is_quit_requested() {
            // Closing the window again while asked about it means yes.
            choice = Some(if menu.asks_to_quit_unsaved() { Choice::QuitUnsaved } else { Choice::Quit });
        }
        touch::set_sheet(|| menu.touch_sheet());
        begin_frame(settings, Room::Map);
        clear_background(BLACK);
        menu.draw();
        ui::keywords::draw_tooltip();
        touch::draw();
        next_frame().await;
        // The key or click that picked it has had its frame, so the run
        // doesn't also read it.
        match choice {
            None => {}
            Some(Choice::Resume) => return Next::Resume,
            Some(Choice::NewRun(code)) => return Next::NewRun(code),
            Some(Choice::QuitUnsaved) => return Next::Quit,
            Some(Choice::Quit) => match to_save.map_or(Ok(()), |g| store.save(g)) {
                Ok(()) => return Next::Quit,
                Err(why) => menu.ask(Prompt::SaveFailed(why)),
            },
            Some(Choice::Tutorial) => match to_save.map_or(Ok(()), |g| store.save(g)) {
                Ok(()) => return Next::Tutorial,
                Err(why) => menu.ask(Prompt::SaveFailed(why)),
            },
            Some(Choice::LeaveTutorial) => return Next::LeaveTutorial,
            Some(Choice::FirstFloor { hints }) => {
                settings.hints = hints;
                settings.save();
                return Next::Resume;
            }
            Some(Choice::SetHints(on)) => {
                settings.hints = on;
                settings.save();
                menu.set_hints(on);
            }
            Some(Choice::SetUi(prefs)) => {
                settings.ui = prefs;
                settings.save();
            }
            Some(Choice::SetVolumes(volumes)) => {
                // The background is always there to be heard.
                let needs_sample = settings.volumes.background == volumes.background;
                settings.volumes = volumes;
                settings.save();
                audio::set_volumes(volumes);
                if needs_sample {
                    audio::sample(get_time());
                }
            }
            Some(Choice::Continue) => match store.load() {
                Ok(game) => return Next::Loaded(Box::new(game)),
                Err(why) => menu.ask(Prompt::LoadFailed(why)),
            },
            Some(Choice::DeleteSave) => {
                store.delete();
                menu.save_deleted();
            }
        }
    }
}

/// The run "Start" begins: the player's first one starts in the tutorial. A
/// typed-in code is played as it is.
fn begin_run(store: &Store, settings: &Settings, typed: Option<u64>, last: Option<u64>) -> Game {
    if typed.is_none() && first_run::is_due(settings, std::env::args()) {
        return Game::new_tutorial_run();
    }
    start_run(store, typed, last)
}

/// The first time down the tutorial's stairs: floor 1, and there the question
/// whether to keep the hints.
async fn go_on_from_tutorial(store: &Store, settings: &mut Settings, tutorial: Game) -> Next {
    let run = first_run::go_on(tutorial, settings);
    match run_menu(store, settings, Some(&run), Some(Prompt::KeepHints)).await {
        Next::Resume => Next::Loaded(Box::new(run)),
        other => other,
    }
}

/// A new run in place of any saved one: the run of the code typed in, if one
/// was. `last` is the seed of the run before it.
fn start_run(store: &Store, typed: Option<u64>, last: Option<u64>) -> Game {
    let (seed, seeded) = pick_seed(typed, subject_code::from_args(std::env::args()), last);
    let mut game = new_game(seed);
    game.seeded = seeded;
    if keeps_run(&game) {
        store.delete();
    }
    game
}

#[macroquad::main(window_conf)]
async fn main() {
    platform::start();
    touch::start();
    play().await;
    platform::leave().await;
}

/// The whole game, from the main menu until the player quits.
async fn play() {
    // Closing the window saves the run first.
    prevent_quit();
    let store = Store::new();
    let mut ui_state = UiState::new();
    audio::start(ui_state.settings.volumes, macroquad::miniquad::date::now().to_bits());
    // The main menu comes first; `--arena` (for quick test fights) skips it.
    let next = if std::env::args().any(|a| a.starts_with("--arena=")) {
        Next::NewRun(None)
    } else {
        run_menu(&store, &mut ui_state.settings, None, None).await
    };
    let mut game = match next {
        Next::Quit => return,
        Next::Loaded(game) => *game,
        Next::Tutorial => first_run::tutorial(&ui_state.settings, &store),
        Next::NewRun(code) => begin_run(&store, &ui_state.settings, code, None),
        Next::Resume | Next::LeaveTutorial => begin_run(&store, &ui_state.settings, None, None),
    };
    let mut hints = HintWatch::new(&game);
    let mut walk: Option<AutoWalk> = None;
    let mut mode = Mode::Map;
    let mut ranged = RangedMemory::default();
    let mut hits = Hits::default();
    let mut heard_turn = game.player_turns;
    let mut autosave = Autosave::default();

    loop {
        touch::read();
        ui_state.begin_frame(&mode, &game);
        let shift = ui::shift_down();
        refresh_key_repeat();
        let typed = typed_keys(shift);
        let in_menu = !matches!(mode, Mode::Map);
        let mut next = None;
        if is_quit_requested() {
            if !keeps_run(&game) {
                return;
            }
            match store.save(&game) {
                Ok(()) => return,
                Err(why) => {
                    next =
                        Some(run_menu(&store, &mut ui_state.settings, Some(&game), Some(Prompt::SaveFailed(why))).await)
                }
            }
        } else if first_run::leads_on(&game) {
            let tutorial = std::mem::replace(&mut game, Game::new_tutorial());
            next = Some(go_on_from_tutorial(&store, &mut ui_state.settings, tutorial).await);
        } else if game.tutorial.as_ref().is_some_and(|t| t.complete) {
            first_run::completed(&mut ui_state.settings);
            next = Some(run_menu(&store, &mut ui_state.settings, None, Some(Prompt::TutorialComplete)).await);
        } else if is_key_pressed(KeyCode::R) && shift && !in_menu && game.tutorial.is_some() {
            game.tutorial_restart_room("You start the room again.");
        } else if is_key_pressed(KeyCode::R) && !in_menu && (shift || game.state != RunState::Playing) {
            // Ending a living run asks first.
            next = Some(if keeps_run(&game) {
                run_menu(&store, &mut ui_state.settings, Some(&game), Some(Prompt::Abandon(None))).await
            } else {
                Next::NewRun(None)
            });
        } else if (!in_menu || matches!(mode, Mode::Ending(_))) && is_key_pressed(KeyCode::Escape) {
            // Esc on the map (or once the run is over) opens the main menu; the
            // run waits underneath until Resume. A phone may end the game while
            // it does, so to the autosave the player has left.
            if keeps_run(&game) {
                autosave.keep(&store, &game, get_time(), false);
            }
            next = Some(run_menu(&store, &mut ui_state.settings, Some(&game), None).await);
        }
        if matches!(next, Some(Next::LeaveTutorial)) {
            first_run::skipped(&mut ui_state.settings);
            next = Some(run_menu(&store, &mut ui_state.settings, None, None).await);
        }
        let mut restart = false;
        if let Some(next) = next {
            walk = None;
            match next {
                Next::Resume => continue,
                Next::Quit => return,
                Next::Loaded(loaded) => game = *loaded,
                Next::Tutorial => game = first_run::tutorial(&ui_state.settings, &store),
                Next::NewRun(code) => game = begin_run(&store, &ui_state.settings, code, Some(game.seed)),
                Next::LeaveTutorial => game = begin_run(&store, &ui_state.settings, None, Some(game.seed)),
            }
            restart = true;
            hits.clear();
            autosave = Autosave::default();
            heard_turn = game.player_turns;
            hints = HintWatch::new(&game);
            mode = Mode::Map;
            ranged = RangedMemory::default();
        }
        let before = (place(&game), game.state);
        let spot_before = mode.spot();
        let picks_before = game.picks_left();
        let map_view = matches!(mode, Mode::Map) && game.state == RunState::Playing;
        let border_busy = ui_state.update(&game, map_view);
        let hover = if border_busy { None } else { mouse_tile(&game, &ui_state.layout(&game)) };

        ui::tutorial_box::reserve(&game, matches!(mode, Mode::Body(_)));
        if let Mode::Keys(mut screen, under) = mode {
            mode = if screen.update(typed.help) { Mode::Keys(screen, under) } else { *under };
        } else if typed.help && !restart && game.state == RunState::Playing && matches!(mode, Mode::Map | Mode::Body(_))
        {
            walk = None;
            let keys = if matches!(mode, Mode::Body(_)) { KeysFor::Body } else { KeysFor::Map };
            mode = Mode::Keys(KeysScreen::new(keys), Box::new(mode));
        } else if game.state == RunState::Playing && !restart {
            mode = match mode {
                // Handled above.
                Mode::Keys(_, under) => *under,
                // Only once the run is over.
                Mode::Fused(_) => Mode::Map,
                Mode::Body(mut screen) => {
                    let result = screen.update(&game);
                    after_screen(&mut game, result, Mode::Body(screen), true)
                }
                // Looking only reads the game: there is nothing to act on.
                Mode::Inspect(mut screen) => {
                    if screen.update(&game) {
                        Mode::Inspect(screen)
                    } else {
                        Mode::Map
                    }
                }
                Mode::Run(mut screen) => {
                    if screen.update(&game) {
                        Mode::Run(screen)
                    } else {
                        Mode::Map
                    }
                }
                Mode::Log(mut screen) => {
                    if screen.update(&game) {
                        Mode::Log(screen)
                    } else {
                        Mode::Map
                    }
                }
                Mode::Abilities(mut screen) => {
                    if screen.update(&mut game) {
                        Mode::Abilities(screen)
                    } else {
                        Mode::Map
                    }
                }
                Mode::Attack(mut menu) => {
                    let result = menu.update(&game);
                    after_screen(&mut game, result, Mode::Attack(menu), false)
                }
                Mode::Ranged(mut screen) => {
                    let result = screen.update(&game, &mut ranged, hover);
                    after_screen(&mut game, result, Mode::Ranged(screen), false)
                }
                Mode::Shrine(mut screen) => {
                    let result = screen.update(&game);
                    after_screen(&mut game, result, Mode::Shrine(screen), false)
                }
                Mode::Table(mut screen) => {
                    let result = screen.update(&game);
                    after_screen(&mut game, result, Mode::Table(screen), false)
                }
                Mode::Prizes(mut screen) => {
                    let result = screen.update(&game);
                    after_screen(&mut game, result, Mode::Prizes(screen), false)
                }
                Mode::Stairs(mut menu) => {
                    let result = menu.update();
                    after_screen(&mut game, result, Mode::Stairs(menu), false)
                }
                Mode::Picks(mut screen) => match screen.update(&game) {
                    ScreenResult::Close if screen.leaving && game.picks_left() > 0 => go_down(&mut game),
                    result => after_screen(&mut game, result, Mode::Picks(screen), true),
                },
                Mode::Ending(mut screen) => {
                    let result = screen.update(&game);
                    let next = after_screen(&mut game, result, Mode::Ending(screen), false);
                    Cutscene::of(&game).map_or(next, Mode::Fused)
                }
                Mode::ChooseTarget => {
                    if is_key_pressed(KeyCode::Escape) {
                        Mode::Map
                    } else if let Some((dx, dy)) = ui::direction_tapped() {
                        let me = game.player().pos;
                        // A reach weapon also strikes 2 tiles off in that direction.
                        let near = game.seen_actor_at((me.0 + dx, me.1 + dy)).filter(|a| !a.is_player());
                        let far = || {
                            game.seen_actor_at((me.0 + 2 * dx, me.1 + 2 * dy))
                                .filter(|a| !a.is_player() && game.player_can_reach(a.id))
                        };
                        match near.or_else(far).map(|a| a.id) {
                            Some(id) => attack_menu(&mut game, id),
                            None => {
                                game.refuse("Nothing there to attack.".to_string());
                                Mode::Map
                            }
                        }
                    } else {
                        Mode::ChooseTarget
                    }
                }
                Mode::Leap => {
                    if is_key_pressed(KeyCode::Escape) {
                        Mode::Map
                    } else if let Some((dx, dy)) = ui::direction_tapped() {
                        game.player_act(Action::Leap { dx, dy });
                        Mode::Map
                    } else {
                        Mode::Leap
                    }
                }
                Mode::WallStep => {
                    if is_key_pressed(KeyCode::Escape) {
                        Mode::Map
                    } else if let Some((dx, dy)) = ui::direction_tapped() {
                        game.player_act(Action::WallStep { dx, dy });
                        Mode::Map
                    } else {
                        Mode::WallStep
                    }
                }
                Mode::Map => {
                    let stairs = stairs_pressed(typed.stairs, shift, game.on_stairs());
                    map_input(&mut game, &mut walk, hover, &mut ranged, MapKeys { shift, stairs })
                }
            };
        } else if game.state != RunState::Playing && !restart {
            // Only the run screen and the messages open over the last screen.
            mode = match mode {
                Mode::Run(mut screen) => {
                    if screen.update(&game) {
                        Mode::Run(screen)
                    } else {
                        Mode::Map
                    }
                }
                Mode::Log(mut screen) => {
                    if screen.update(&game) {
                        Mode::Log(screen)
                    } else {
                        Mode::Map
                    }
                }
                Mode::Fused(mut scene) => {
                    if scene.update() {
                        Mode::Fused(scene)
                    } else {
                        Mode::Map
                    }
                }
                _ if is_key_pressed(KeyCode::I) => Mode::Run(RunInfo::new()),
                _ if is_key_pressed(KeyCode::L) => Mode::Log(LogScreen::new(&game)),
                _ => Mode::Map,
            };
        }

        // The boss just died: its body opens by itself.
        if picks_before == 0 && matches!(mode, Mode::Map) && game.state == RunState::Playing {
            mode = PicksScreen::open(&game, false).map_or(mode, Mode::Picks);
        }

        // The aliens don't wait for a key, nor do they after a save is loaded.
        if matches!(mode, Mode::Map) && game.open_ending().is_some() {
            mode = Mode::Ending(EndingScreen::default());
        }

        if let (Some(was), Some(now)) = (spot_before, mode.spot()) {
            if was != now {
                audio::beep(Beep::Move);
            }
        }
        // A step without a sound still ends the sounds of the turn before.
        if !game.cues.is_empty() || game.player_turns != heard_turn {
            audio::turn(&std::mem::take(&mut game.cues), get_time());
            heard_turn = game.player_turns;
        }
        audio::set_floor(floor_heard(Some(&game), false));
        let here = keep_going();
        if keeps_run(&game) {
            autosave.keep(&store, &game, get_time(), here);
        }

        if is_real_run(&game) {
            keep_files(&store, &mut game, before);
            // Only on the map, where the log can be read.
            if matches!(mode, Mode::Map) && game.state == RunState::Playing {
                show_hint(&mut game, &mut hints, &mut ui_state.settings);
            }
        }
        // Input may have changed the screen, and with it the text size that
        // fits.
        ui_state.begin_frame(&mode, &game);
        // The step may have changed, and with it the text's height.
        ui::tutorial_box::reserve(&game, matches!(mode, Mode::Body(_)));

        clear_background(BLACK);
        // Laid out again after input, so the camera is on the player's new tile.
        let lay = ui_state.layout(&game);
        let hot = ui_state.hot_border(&lay, map_view);
        // The hover tile may have moved under a still mouse as the camera followed.
        let hover = if hover.is_some() { mouse_tile(&game, &lay) } else { None };
        ui::world::draw_world(&game, &lay, hover, walk.as_ref().map(|w| w.path.as_slice()));
        // While aiming, the sidebar describes the target.
        let side_hover = match &mode {
            Mode::Ranged(screen) => screen.focus(&game).or(hover),
            _ => hover,
        };
        if let Mode::Ranged(screen) = &mode {
            screen.draw_map(&game, &lay);
        }
        hits.take(&mut game);
        if place(&game) != before.0 {
            // They happened on the floor above.
            hits.clear();
        }
        hits.draw(&game, &lay);
        ui::sidebar::draw_sidebar(&game, &lay, side_hover, hot == Some(Border::Sidebar), matches!(mode, Mode::Map));
        ui::message_log::draw_log(&game, &lay, hot == Some(Border::Log));
        // The body screen draws it again, in its own column.
        if !matches!(mode, Mode::Body(_)) {
            ui::tutorial_box::draw(&game, &lay);
        }
        // A screen drawn over the map hides the sidebar and log, so their
        // keywords don't show tooltips through it.
        if !matches!(mode, Mode::Map | Mode::ChooseTarget | Mode::Leap | Mode::WallStep | Mode::Ranged(_)) {
            ui::keywords::clear();
        }
        match &mode {
            Mode::Body(screen) => screen.draw(&game, &lay),
            Mode::Inspect(screen) => screen.draw(&game),
            Mode::Abilities(screen) => screen.draw(&game),
            Mode::Run(screen) => screen.draw(&game),
            Mode::Log(screen) => screen.draw(&game),
            Mode::Keys(screen, _) => screen.draw(),
            Mode::Shrine(screen) => screen.draw(&game),
            Mode::Table(screen) => screen.draw(&game),
            Mode::Prizes(screen) => screen.draw(&game),
            Mode::Stairs(menu) => menu.draw(),
            Mode::Picks(screen) => screen.draw(&game),
            Mode::Ending(screen) => screen.draw(&game),
            Mode::Fused(scene) => scene.draw(),
            Mode::Attack(menu) => menu.draw(&game),
            Mode::Ranged(screen) => screen.draw(&game, &lay),
            Mode::ChooseTarget => draw_prompt("Attack which way? (direction key, Esc to cancel)"),
            Mode::Leap => draw_prompt("Leap which way? (direction key, Esc to cancel)"),
            Mode::WallStep => draw_prompt("Step through which wall? (direction key, Esc to cancel)"),
            Mode::Map => {}
        }
        if game.state != RunState::Playing && !matches!(mode, Mode::Run(_) | Mode::Log(_) | Mode::Fused(_)) {
            ui::keywords::clear();
            ui::death::draw_last_screen(&game);
        }
        ui::keywords::draw_tooltip();
        touch::draw();
        next_frame().await;
    }
}

/// What every frame needs once its input is read: the sound, and on a phone
/// the next frame. Returns whether the player is here.
fn keep_going() -> bool {
    let here = window_focus::has_focus();
    platform::next_frame(here);
    audio::update(get_time(), here);
    here
}

/// Where a run is: its floor number and what the floor looks like, since the
/// aliens' places share the number of the floor above them.
type Place = (u32, Theme);

fn place(game: &Game) -> Place {
    (game.depth, game.theme)
}

/// Put the contextual hint that is due, if any, in the log, and remember
/// that it was shown (at once: each shows only once ever).
fn show_hint(game: &mut Game, hints: &mut HintWatch, settings: &mut Settings) {
    if !settings.hints {
        return;
    }
    if let Some(hint) = hints.next(game, settings.hints_seen) {
        game.message(format!("{}{}", hints::PREFIX, touch::worded(hint.text())));
        settings.hints_seen.add(hint);
        #[cfg(not(test))]
        settings.save();
    }
}

/// Keep the files on disk in step with what this frame did to the run
/// (`before`: its place and state at the start): a new floor autosaves,
/// and a death or a victory deletes the save and goes on the high scores.
fn keep_files(store: &Store, game: &mut Game, before: (Place, RunState)) {
    if game.state != RunState::Playing {
        if before.1 == RunState::Playing {
            store.delete();
            // A list that can't be written is not worth a crash.
            let _ = store.add_score(ScoreList::of(game), &Score::of(game));
        }
    } else if place(game) != before.0 {
        if let Err(why) = store.save(game) {
            game.message(format!("The run couldn't be saved ({why})."));
        }
    }
}

/// The mode after a screen handled a frame: `screen` (still open) on Stay,
/// the map on Close. An action is performed, and then the screen stays open
/// if `keep_open` (the body screen) or closes (the attack and ranged menus).
fn after_screen(game: &mut Game, result: ScreenResult, screen: Mode, keep_open: bool) -> Mode {
    match result {
        ScreenResult::Stay => screen,
        ScreenResult::Close => Mode::Map,
        ScreenResult::Act(action) => {
            if game.player_act(action) {
                audio::beep(Beep::Choose);
            }
            if keep_open {
                screen
            } else {
                Mode::Map
            }
        }
    }
}

/// A one-line prompt in the top-left corner, over the map.
fn draw_prompt(text: &str) {
    draw_rectangle(0.0, 0.0, 520.0, 26.0, ui::PANEL_BG);
    draw_text(text, 8.0, 19.0, 20.0, ui::HIGHLIGHT);
}

#[cfg(test)]
mod main_tests {
    use super::*;
    use crate::game::alien_fights::Stop;
    use crate::game::Way;
    use crate::test_util::temp_store;

    #[test]
    fn stairs_autosave_and_death_deletes_the_save_and_scores_the_run() {
        let (store, _dir) = temp_store("keep-files");
        let mut game = Game::new(5);
        let first = place(&game);
        keep_files(&store, &mut game, (first, RunState::Playing));
        assert!(store.saved().is_none(), "nothing happened, nothing saved");
        game.enter_floor(2);
        keep_files(&store, &mut game, (first, RunState::Playing));
        assert_eq!(store.saved().unwrap().header.unwrap().floor, 2);
        // The aliens' places have no number of their own.
        store.delete();
        let second = place(&game);
        game.enter_floor_as(2, Way::Stop(Stop::TheProof));
        keep_files(&store, &mut game, (second, RunState::Playing));
        assert!(store.saved().is_some());
        let last = place(&game);
        game.state = RunState::Dead;
        game.score = 7.5;
        game.cause_of_death = Some("Lost your last head to a rat".to_string());
        keep_files(&store, &mut game, (last, RunState::Playing));
        assert!(store.saved().is_none(), "death is final");
        // Later frames on the death screen don't score it again.
        keep_files(&store, &mut game, (last, RunState::Dead));
        let scores = store.scores(ScoreList::Drawn);
        assert_eq!(scores.len(), 1);
        assert_eq!(
            (scores[0].score, scores[0].floor, scores[0].cause.as_str()),
            (7.5, 2, "Lost your last head to a rat")
        );
    }

    #[test]
    fn a_floor_is_heard_while_the_run_lives_and_on_the_sound_screen() {
        let mut game = Game::new_themed(5, Some(Theme::Caves));
        assert_eq!(floor_heard(Some(&game), false), Some(Theme::Caves));
        assert_eq!(floor_heard(Some(&game), true), Some(Theme::Caves));
        game.state = RunState::Dead;
        assert_eq!(floor_heard(Some(&game), false), None);
        assert_eq!(floor_heard(None, false), None);
        assert_eq!(floor_heard(None, true), Some(Theme::Halls));
    }

    #[test]
    fn a_new_run_drops_the_saved_one() {
        let (store, _dir) = temp_store("new-run");
        store.save(&Game::new(5)).unwrap();
        start_run(&store, Some(6), None);
        assert!(store.saved().is_none());
    }

    #[test]
    fn a_typed_code_gives_the_same_body_and_first_floor() {
        let (store, _dir) = temp_store("typed-code");
        let first = start_run(&store, None, None);
        assert!(!first.seeded);
        let code = first.subject_code().expect("a run has a code");
        assert_eq!(code.len(), 7, "{code}");
        let again = start_run(&store, subject_code::seed_of(&code), Some(first.seed));
        assert!(again.seeded);
        let body = |g: &Game| ui::death::body_diagram(&g.player().body);
        assert_eq!(body(&first), body(&again));
        let (width, height) = (first.map.width, first.map.height);
        assert_eq!((width, height), (again.map.width, again.map.height));
        let same = |x: i32, y: i32| first.map.tile(x, y) == again.map.tile(x, y);
        assert!((0..height).all(|y| (0..width).all(|x| same(x, y))));
        assert_eq!(first.theme, again.theme);
        let others = |g: &Game| g.actors.iter().map(|a| (a.species, a.pos)).collect::<Vec<_>>();
        assert_eq!(others(&first), others(&again));
        let gear = |g: &Game| g.floor_gear.iter().map(|(at, g)| (*at, g.label())).collect::<Vec<_>>();
        assert_eq!(gear(&first), gear(&again));
    }

    #[test]
    fn a_run_from_a_code_is_scored_on_the_list_of_its_own() {
        let (store, _dir) = temp_store("seeded-score");
        store.save(&start_run(&store, Some(42), None)).expect("a folder to save in");
        // Saved and loaded, it is still one.
        let mut game = store.load().expect("the save");
        let at = place(&game);
        game.state = RunState::Dead;
        keep_files(&store, &mut game, (at, RunState::Playing));
        assert!(store.scores(ScoreList::Drawn).is_empty());
        assert_eq!(store.scores(ScoreList::Seeded)[0].code, subject_code::code(42));
    }

    #[test]
    fn a_typed_code_wins_over_the_flag_and_the_next_run_is_drawn() {
        assert_eq!(pick_seed(Some(7), Some(42), Some(9)), (7, true));
        assert_eq!(pick_seed(None, Some(42), None), (42, true));
        assert_eq!(pick_seed(None, Some(42), Some(42)), (85, true));
        assert!(!pick_seed(None, None, Some(7)).1);
    }

    #[test]
    fn the_first_run_starts_in_the_tutorial_and_later_ones_on_floor_1() {
        let (store, _dir) = temp_store("first-run");
        let mut settings = Settings::default();
        let first = begin_run(&store, &settings, None, None);
        assert!(first.tutorial.is_some_and(|t| t.leads_on));
        assert!(begin_run(&store, &settings, Some(42), None).tutorial.is_none(), "a code is played as it is");
        first_run::skipped(&mut settings);
        assert!(begin_run(&store, &settings, None, None).tutorial.is_none());
    }

    #[test]
    fn hints_go_in_the_log_once_and_never_when_off() {
        let mut game = crate::test_util::bare_arena(1, (3, 4));
        crate::test_util::spawn(&mut game, game::Species::Rat, (6, 4));
        let count = |g: &Game| g.log.iter().filter(|l| l.starts_with(hints::PREFIX)).count();
        let mut settings = Settings { hints: false, ..Settings::default() };
        let mut watch = HintWatch::new(&game);
        show_hint(&mut game, &mut watch, &mut settings);
        assert_eq!(count(&game), 0);
        settings.hints = true;
        for _ in 0..5 {
            show_hint(&mut game, &mut watch, &mut settings);
            game.player_turns += 1;
        }
        assert_eq!(count(&game), 1);
        // Nor in the next run.
        let mut settings = Settings::parse(&settings.serialize());
        let mut watch = HintWatch::new(&game);
        show_hint(&mut game, &mut watch, &mut settings);
        assert_eq!(count(&game), 1);
    }

    #[test]
    fn the_tutorial_is_never_kept() {
        assert!(!keeps_run(&Game::new_tutorial()));
        assert!(keeps_run(&Game::new(5)));
    }

    #[test]
    fn gear_message_lists_a_few_then_counts() {
        let l = |v: &[&str]| v.iter().map(|s| s.to_string()).collect::<Vec<_>>();
        assert_eq!(gear_here_message(&l(&["knife"])), "Here: knife. G picks up, Tab equips.");
        assert_eq!(
            gear_here_message(&l(&["knife", "8 arrows", "helmet"])),
            "Here: knife, 8 arrows, helmet. G picks up, Tab equips."
        );
        assert_eq!(gear_here_message(&l(&["a", "b", "c", "d"])), "Here: 4 pieces of gear. G picks up, Tab equips.");
    }
}
