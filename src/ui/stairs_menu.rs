//! The choice at the stairs (`>` or Enter on open stairs): the two floors
//! they lead to, with what each is like and who lives there, or above a boss
//! floor the two bosses, with what each is and its element. Where the aliens
//! wait below (`game::alien_fights`) there is only that one way. The Sergeant's
//! summons (`game::final_offer`) adds the way back to him, and the compass
//! (`game::ship`) one of its own. A digit, a
//! click, or Up / Down and Enter picks one; Esc stays, at no cost. A boss
//! leads to a second page: how far to feed its floor (`game::feeding`), and
//! Esc there goes back to the bosses. What is not shown: special rooms, loot
//! and how hard it is.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, mouse_position, screen_height, screen_width};

use super::slot_menu::{step, MenuEvent, MenuInput};
use super::*;
use crate::game::alien_fights::Stop;
use crate::game::boss_floor::Boss;
use crate::game::capitalised;
use crate::game::feeding::{fed_score, fed_text, fed_until, feed_price, MAX_FED};
use crate::game::{Action, Game, Way};
use crate::input::{is_key_pressed, is_mouse_button_pressed};
use crate::theme::Theme;

const W: f32 = 632.0;
/// The page about feeding says more.
const FEED_W: f32 = 740.0;
const LINE_H: f32 = 24.0;
/// An option: two lines of text and a little air.
const ROW_H: f32 = LINE_H * 2.0 + 10.0;
const TEXT_SIZE: f32 = 20.0;
const PAD: f32 = 18.0;
/// Column of what a floor or a boss is like, from the panel's left edge.
const COL_TEXT: f32 = 222.0;
const FEED_COL_TEXT: f32 = 270.0;

/// What picking a row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Go(Way),
    /// To the page about feeding this boss's floor.
    AskToFeed(usize),
    Feed {
        boss: usize,
        level: u32,
    },
    /// Nothing: the player lacks this much mulch.
    Short(u32),
}

/// One way down, or one level to feed a floor to: its name, and two lines on
/// what it is.
struct Row {
    next: Next,
    name: String,
    lines: [(String, Color); 2],
}

impl Row {
    fn floor(theme: Theme) -> Row {
        let lines = [(theme.looks().to_string(), TEXT_COLOR), (theme.dwellers().to_string(), DIM_TEXT)];
        Row { next: Next::Go(Way::Floor(theme)), name: theme.name().to_string(), lines }
    }

    fn stop(stop: Stop) -> Row {
        let theme = stop.theme();
        let lines = [(theme.looks().to_string(), TEXT_COLOR), (theme.dwellers().to_string(), ENEMY_COLOR)];
        Row { next: Next::Go(Way::Stop(stop)), name: theme.name().to_string(), lines }
    }

    /// Using the Sergeant's summons.
    fn summons() -> Row {
        let lines = [
            ("Use his summons, and go back to him.".to_string(), TEXT_COLOR),
            ("His stairs lead on to the floor below.".to_string(), DIM_TEXT),
        ];
        Row { next: Next::Go(Way::Stop(Stop::FinalOffer)), name: "The Sergeant".to_string(), lines }
    }

    /// Following the compass (`game::ship`), which says no more than that.
    fn compass(way: Way) -> Row {
        let lines = [
            ("The needle holds still, pointing down.".to_string(), TEXT_COLOR),
            ("There is no way back up.".to_string(), DIM_TEXT),
        ];
        Row { next: Next::Go(way), name: "Follow the compass".to_string(), lines }
    }

    fn boss(which: usize, boss: &Boss) -> Row {
        let element = match boss.element {
            Some(e) => (capitalised(e.name()), element_color(e)),
            None => ("No element".to_string(), DIM_TEXT),
        };
        let lines = [(capitalised(boss.type_name), TEXT_COLOR), element];
        Row { next: Next::AskToFeed(which), name: boss.given.to_string(), lines }
    }

    /// Feeding boss `boss`'s floor, number `depth`, to `level`, with `mulch`
    /// to spend.
    fn feed(boss: usize, depth: u32, level: u32, mulch: u32) -> Row {
        if level == 0 {
            let lines = [
                ("Its creatures fight as they always do.".to_string(), TEXT_COLOR),
                ("No picks from the boss's body.".to_string(), DIM_TEXT),
            ];
            return Row { next: Next::Go(Way::Boss(boss)), name: "Don't feed it".to_string(), lines };
        }
        let price = feed_price(depth, level);
        let picks = if level == 1 { "1 pick" } else { &format!("{level} picks") };
        let gain = format!("Score x{}, better gear, {picks} from the boss", fed_score(level));
        let (next, colors) = match price.checked_sub(mulch) {
            None | Some(0) => (Next::Feed { boss, level }, [ENEMY_COLOR, GOOD_COLOR]),
            Some(short) => (Next::Short(short), [DIM_TEXT; 2]),
        };
        let lines = [(format!("Creatures get {}", fed_text(level)), colors[0]), (gain, colors[1])];
        Row { next, name: format!("Feed it {price} mulch"), lines }
    }
}

pub struct StairsMenu {
    title: &'static str,
    rows: Vec<Row>,
    /// The bosses, while the page about feeding is open.
    bosses: Vec<Row>,
    /// The floor number they would be.
    depth: u32,
    /// Mulch the player has.
    mulch: u32,
    /// Highlighted row.
    highlight: usize,
    /// Mouse position last frame: hovering only moves the highlight when
    /// the mouse moves, so it doesn't fight the arrow keys.
    last_mouse: Option<(f32, f32)>,
}

/// The top of row `i`, for a panel at `y`.
fn row_top(y: f32, i: usize) -> f32 {
    y + PAD + LINE_H * 1.5 + i as f32 * ROW_H
}

impl StairsMenu {
    /// The menu for the two ways down from where the player stands.
    pub fn new(ways: [Way; 2], game: &Game) -> StairsMenu {
        let bosses = game.bosses_below();
        let row = |way| match (way, &bosses) {
            (Way::Floor(theme), _) => Some(Row::floor(theme)),
            (Way::Boss(which), Some(two)) => two.get(which).map(|b| Row::boss(which, b)),
            (Way::Boss(_), None) => None,
            (Way::Stop(stop), _) => Some(Row::stop(stop)),
            // One way only: nothing to choose.
            (Way::Trial(_), _) => None,
        };
        let title = if bosses.is_some() { "A boss waits below" } else { "The stairs split" };
        let back = game.summons_works_here().then(Row::summons);
        let under = game.compass_way().map(Row::compass);
        StairsMenu::with(title, ways.into_iter().filter_map(row).chain(back).chain(under).collect(), game)
    }

    /// The menu where the stairs lead to the aliens only.
    pub fn to_stop(stop: Stop, game: &Game) -> StairsMenu {
        StairsMenu::with("There is only one way down", vec![Row::stop(stop)], game)
    }

    fn with(title: &'static str, rows: Vec<Row>, game: &Game) -> StairsMenu {
        StairsMenu {
            title,
            rows,
            bosses: Vec::new(),
            depth: game.depth + 1,
            mulch: game.mulch,
            highlight: 0,
            last_mouse: None,
        }
    }

    /// Whether the page about feeding is open.
    fn feeding(&self) -> bool {
        !self.bosses.is_empty()
    }

    /// Open the page about feeding boss `boss`'s floor.
    fn ask_to_feed(&mut self, boss: usize) {
        let levels = (0..=MAX_FED).map(|level| Row::feed(boss, self.depth, level, self.mulch)).collect();
        self.bosses = std::mem::replace(&mut self.rows, levels);
        self.highlight = 0;
    }

    /// Esc: back to the bosses, or off the stairs.
    fn back(&mut self) -> ScreenResult {
        if !self.feeding() {
            return ScreenResult::Close;
        }
        self.rows = std::mem::take(&mut self.bosses);
        self.highlight = 0;
        ScreenResult::Stay
    }

    /// The panel's width and height.
    fn size(&self) -> (f32, f32) {
        let w = if self.feeding() { FEED_W } else { W };
        (w, PAD + LINE_H * 1.5 + self.rows.len() as f32 * ROW_H + LINE_H * 1.25 + PAD)
    }

    /// The panel's top left corner.
    fn corner(&self) -> (f32, f32) {
        let (w, h) = self.size();
        (((screen_width() - w) / 2.0).floor().max(0.0), ((screen_height() - h) / 2.0).floor().max(4.0))
    }

    /// What a frame's input does.
    fn handle(&mut self, input: MenuInput) -> ScreenResult {
        match step(input, &mut self.highlight, self.rows.len()) {
            MenuEvent::Stay => ScreenResult::Stay,
            MenuEvent::Close => self.back(),
            MenuEvent::Pick(i) => match self.rows[i].next {
                Next::Go(way) => ScreenResult::Act(Action::DescendTo(way)),
                Next::Feed { boss, level } => ScreenResult::Act(Action::DescendFed { boss, level }),
                Next::AskToFeed(boss) => {
                    self.ask_to_feed(boss);
                    ScreenResult::Stay
                }
                Next::Short(_) => ScreenResult::Stay,
            },
        }
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot((self.feeding(), self.highlight))
    }

    pub fn update(&mut self) -> ScreenResult {
        let (x, y) = self.corner();
        let mouse = mouse_position();
        let moved = self.last_mouse.is_some_and(|m| m != mouse);
        self.last_mouse = Some(mouse);
        let under = (0..self.rows.len()).find(|i| mouse_in(x + 8.0, row_top(y, *i), self.size().0 - 16.0, ROW_H));
        self.handle(MenuInput {
            close: is_key_pressed(KeyCode::Escape),
            up: is_key_pressed(KeyCode::Up) || is_key_pressed(KeyCode::W),
            down: is_key_pressed(KeyCode::Down) || is_key_pressed(KeyCode::X),
            confirm: any_pressed(&[KeyCode::Enter, KeyCode::KpEnter]),
            digit: digit_pressed(),
            hover: under.filter(|_| moved),
            click: under.filter(|_| is_mouse_button_pressed(MouseButton::Left)),
        })
    }

    pub fn draw(&self) {
        let (x, y) = self.corner();
        let (w, h) = self.size();
        let tx = x + PAD;
        let text = |s: &str, x: f32, top: f32, color: Color| draw_text(s, x, top + LINE_H * 0.75, TEXT_SIZE, color);
        panel(x, y, w, h);
        let (title, note, col_text) = if self.feeding() {
            let title = format!("Feed the dark? It lasts for floors {} to {}", self.depth, fed_until(self.depth));
            (title, format!("you have {} mulch", self.mulch), FEED_COL_TEXT)
        } else {
            let stop = matches!(self.rows[..], [Row { next: Next::Go(Way::Stop(_)), .. }]);
            let note = if stop { "no floor of its own".to_string() } else { format!("floor {}", self.depth) };
            (self.title.to_string(), note, COL_TEXT)
        };
        draw_text(&title, tx, y + PAD + 18.0, 24.0, HIGHLIGHT);
        let width = measure_text(&note, None, TEXT_SIZE as u16, 1.0).width;
        draw_text(&note, x + w - PAD - width, y + PAD + 18.0, TEXT_SIZE, DIM_TEXT);
        for (i, row) in self.rows.iter().enumerate() {
            let top = row_top(y, i);
            let chosen = i == self.highlight;
            if chosen {
                draw_rectangle(x + 8.0, top, w - 16.0, ROW_H, SELECT_BG);
            }
            let top = top + 5.0;
            let color = match row.next {
                Next::Short(_) => DIM_TEXT,
                _ if chosen => HIGHLIGHT,
                _ => TEXT_COLOR,
            };
            text(&format!("{})", i + 1), tx, top, color);
            text(&row.name, tx + 30.0, top, color);
            if let Next::Short(short) = row.next {
                text(&format!("need {short} more"), tx + 30.0, top + LINE_H, ENEMY_COLOR);
            }
            for (n, (line, color)) in row.lines.iter().enumerate() {
                let line = clip_text(line, w - col_text - PAD, TEXT_SIZE);
                text(&line, x + col_text, top + n as f32 * LINE_H, *color);
            }
        }
        let n = self.rows.len();
        let help = match (self.feeding(), &self.rows[..]) {
            (true, _) => format!("1-{n} / click: go down   Up/Down + Enter   Esc: back to the bosses"),
            (false, [Row { next: Next::AskToFeed(_), .. }, ..]) => {
                format!("1-{n} / click: pick one   Up/Down + Enter   Esc: stay here")
            }
            (false, [_]) => "1 / click / Enter: go down   Esc: stay here".to_string(),
            _ => format!("1-{n} / click: go down   Up/Down + Enter   Esc: stay here"),
        };
        draw_text(&help, tx, y + h - PAD, 17.0, DIM_TEXT);
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    const ESC: MenuInput =
        MenuInput { close: true, up: false, down: false, confirm: false, digit: None, hover: None, click: None };

    /// The key `n`.
    fn digit(n: usize) -> MenuInput {
        MenuInput { digit: Some(n - 1), ..Default::default() }
    }

    fn picked(menu: &mut StairsMenu, input: MenuInput) -> Option<Way> {
        match menu.handle(input) {
            ScreenResult::Act(Action::DescendTo(way)) => Some(way),
            _ => None,
        }
    }

    #[test]
    fn each_row_goes_its_way_and_esc_stays() {
        let mut g = Game::new(1);
        g.depth = 3;
        let two = g.ways_below().expect("a choice");
        let goes = |input| picked(&mut StairsMenu::new(two, &g), input);
        assert_eq!(goes(digit(1)), Some(two[0]));
        assert_eq!(goes(digit(2)), Some(two[1]));
        assert_eq!(goes(digit(3)), None);
        assert_eq!(goes(MenuInput { click: Some(1), ..Default::default() }), Some(two[1]));
        assert_eq!(goes(MenuInput { down: true, confirm: true, ..Default::default() }), Some(two[1]));
        assert_eq!(StairsMenu::new(two, &g).handle(ESC), ScreenResult::Close);
    }

    #[test]
    fn a_stop_is_the_only_way_on_its_menu() {
        let menu = || StairsMenu::to_stop(Stop::TheProof, &Game::new(1));
        assert_eq!(picked(&mut menu(), digit(1)), Some(Way::Stop(Stop::TheProof)));
        assert_eq!(picked(&mut menu(), digit(2)), None);
        assert_eq!(menu().handle(ESC), ScreenResult::Close);
    }

    #[test]
    fn the_summons_adds_a_way_to_the_menu() {
        let mut g = Game::new(1);
        for (depth, first) in [(3, None), (4, Some(1))] {
            g.depth = depth;
            g.alien_fights.last.summons = true;
            let two = g.ways_below().expect("a choice");
            let mut menu = StairsMenu::new(two, &g);
            assert_eq!(picked(&mut menu, digit(3)), Some(Way::Stop(Stop::FinalOffer)));
            assert_eq!(first.is_some(), g.bosses_below().is_some(), "also above a boss floor");
            g.alien_fights.last.summons = false;
            assert_eq!(picked(&mut StairsMenu::new(two, &g), digit(3)), None);
        }
    }

    #[test]
    fn the_compass_adds_a_way_where_a_boss_has_died() {
        let mut g = Game::new(1);
        g.alien_fights.last.compass = true;
        g.enter_floor_as(5, Way::Boss(0));
        let two = g.ways_below().expect("a choice");
        assert_eq!(StairsMenu::new(two, &g).rows.len(), 2, "its boss lives");
        let boss = g.boss.as_ref().expect("a boss floor").id;
        g.test_kill(boss, "you");
        g.rules.rl3.risers.clear();
        g.player_act(Action::Wait);
        let under = g.compass_way();
        assert!(under.is_some());
        assert_eq!(picked(&mut StairsMenu::new(two, &g), digit(3)), under);
    }

    /// The menu above the first boss floor, with `mulch` to spend.
    fn boss_menu(mulch: u32) -> StairsMenu {
        let mut g = Game::new(1);
        g.depth = 4;
        g.mulch = mulch;
        StairsMenu::new(g.ways_below().expect("a choice"), &g)
    }

    #[test]
    fn a_boss_leads_to_the_page_about_feeding() {
        for boss in [0, 1] {
            let mut menu = boss_menu(4500);
            assert_eq!(menu.handle(digit(boss + 1)), ScreenResult::Stay);
            assert_eq!(menu.rows.len(), 4);
            assert_eq!(menu.handle(digit(1)), ScreenResult::Act(Action::DescendTo(Way::Boss(boss))));
            for level in 1..=MAX_FED {
                let fed = Action::DescendFed { boss, level };
                assert_eq!(menu.handle(digit(level as usize + 1)), ScreenResult::Act(fed));
            }
            assert_eq!(menu.handle(ESC), ScreenResult::Stay, "back to the bosses");
            assert_eq!(menu.rows.len(), 2);
            assert_eq!(menu.handle(ESC), ScreenResult::Close);
        }
    }

    #[test]
    fn a_level_you_cannot_pay_for_says_how_much_is_missing() {
        let mut menu = boss_menu(2999);
        menu.handle(digit(1));
        let next: Vec<Next> = menu.rows.iter().map(|r| r.next).collect();
        let fed = Next::Feed { boss: 0, level: 1 };
        assert_eq!(next, [Next::Go(Way::Boss(0)), fed, Next::Short(1), Next::Short(1501)]);
        assert_eq!(menu.handle(digit(3)), ScreenResult::Stay);
        assert_eq!(menu.handle(digit(2)), ScreenResult::Act(Action::DescendFed { boss: 0, level: 1 }));
    }

    /// Chig: you see the boss's name, its element and its species.
    #[test]
    fn a_boss_row_tells_its_name_what_it_is_and_its_element() {
        for seed in 0..40 {
            let mut g = Game::new(seed);
            g.depth = 4;
            let menu = StairsMenu::new(g.ways_below().expect("a choice"), &g);
            for (row, boss) in menu.rows.iter().zip(g.bosses_below().expect("two bosses")) {
                assert_eq!(row.name, boss.given);
                assert_eq!(row.lines[0].0.to_lowercase(), boss.type_name.to_lowercase());
                let element = boss.element.map_or("no element", |e| e.name());
                assert_eq!(row.lines[1].0.to_lowercase(), element);
            }
        }
    }
}
