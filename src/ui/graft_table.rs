//! The operating table's screen (Enter on it, `game::graft_room`): which
//! operation, what it is done to, and a yes. Rows that can't be chosen are
//! dimmed, with the reason. Esc goes back a step; only the last yes does
//! anything.

use macroquad::prelude::*;

use super::body_screen::{acceptance_text, draw_lines_at, part_stats_lines, text_at, text_width, ROW_H, TEXT_SIZE};
use super::sidebar::wrap_words;
use super::special_ui::{first_row, list_input, part_rows, place, row_background, HEAD_ROWS, PAD, PANEL_W};
use super::swap_compare::{self, Choice, SwapView};
use super::*;
use crate::body::{Body, BodyRow, Category, Part, PartId, BUYABLE_SLOTS};
use crate::game::graft_room::OPERATION_COST;
use crate::game::{turns_text, Action, Game, Operation, Source, TURN};
use crate::input::is_key_pressed;

/// Where a row's note starts, from the panel's left edge.
const NOTE_X: f32 = 330.0;
/// List rows the panel makes room for while it shows a part's stats.
const STATS_ROWS: usize = 18;

/// What the screen is asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Operations,
    CarefulPart,
    CarefulLoose { part: PartId },
    CarefulConfirm { part: PartId, source: Source },
    EvolvePart,
    EvolveInto { part: PartId },
    EvolveConfirm { part: PartId, into: &'static str },
    ReshapeSlot,
    ReshapeKind { holder: PartId, slot: usize },
    ReshapeConfirm { holder: PartId, slot: usize, kind: Category },
    TakeOffPart,
    TakeOffConfirm { part: PartId },
}

/// What choosing a row does.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Next {
    Ask(Step),
    Do(Operation),
}

struct Row {
    text: String,
    /// The element of the part it names, for its colour.
    element: Option<Element>,
    /// Depth in the body tree.
    depth: usize,
    note: String,
    /// Why it can't be chosen, if so; shown in place of the note.
    refused: Option<String>,
    next: Next,
}

impl Row {
    fn new(text: impl Into<String>, note: impl Into<String>, next: Next) -> Row {
        Row { text: text.into(), element: None, depth: 0, note: note.into(), refused: None, next }
    }

    /// A row named for a part.
    fn of_part(part: &Part, note: impl Into<String>, next: Next) -> Row {
        Row { element: shown_element(part), ..Row::new(part.name(), note, next) }
    }

    fn refused(self, refused: Option<String>) -> Row {
        Row { refused, ..self }
    }
}

pub struct TableScreen {
    step: Step,
    /// The highlighted row.
    selected: usize,
    /// The rows of this step. Kept, as finding every part's upgrades is too
    /// slow for each frame, and nothing changes while the screen is open.
    rows: Vec<Row>,
    /// The steps before this one and what was highlighted there.
    trail: Vec<(Step, usize)>,
}

/// The first row that can be chosen.
fn first_open(rows: &[Row]) -> usize {
    rows.iter().position(|r| r.refused.is_none()).unwrap_or(0)
}

fn rows_for(game: &Game, step: Step) -> Vec<Row> {
    match step {
        Step::Operations => operation_rows(game),
        Step::CarefulPart => careful_part_rows(game),
        Step::CarefulLoose { part } => careful_loose_rows(game, part),
        Step::EvolvePart => evolve_part_rows(game),
        Step::EvolveInto { part } => evolve_into_rows(game, part),
        Step::ReshapeSlot => reshape_slot_rows(game),
        Step::ReshapeKind { holder, slot } => reshape_kind_rows(game, holder, slot),
        Step::CarefulConfirm { part, source } => vec![yes(Operation::CarefulGraft { part, source })],
        Step::EvolveConfirm { part, into } => vec![yes(Operation::GuidedEvolve { part, into })],
        Step::ReshapeConfirm { holder, slot, kind } => vec![yes(Operation::Reshape { holder, slot, kind })],
        Step::TakeOffPart => take_off_rows(game),
        Step::TakeOffConfirm { part } => vec![yes(Operation::TakeOff { part })],
    }
}

fn yes(operation: Operation) -> Row {
    Row::new("Yes, do it (Enter)", "", Next::Do(operation))
}

fn operation_rows(game: &Game) -> Vec<Row> {
    let row = |name: &str, note: &str, step: Step, why: &str| {
        let none = rows_for(game, step).iter().all(|r| r.refused.is_some());
        Row::new(name, note, Next::Ask(step)).refused(none.then(|| why.to_string()))
    };
    let no_graft = if game.loose_parts().is_empty() {
        "you have no loose part to graft"
    } else {
        "no loose part fits a part with acceptance"
    };
    let mut rows = vec![
        row("Careful graft", "a loose part inherits a part's acceptance; free", Step::CarefulPart, no_graft),
        row(
            "Guided evolve",
            "choose what a part evolves into; normal mulch",
            Step::EvolvePart,
            "none of your parts can evolve right now",
        ),
        row(
            "Reshape a slot",
            "change an empty slot's type; free",
            Step::ReshapeSlot,
            "you have no empty slot to reshape",
        ),
    ];
    // Only whoever wears an alien part hears of it.
    if game.player().body.parts.iter().any(Part::is_alien) {
        rows.push(row(
            "Take a part off",
            "remove a part that won't let go; free",
            Step::TakeOffPart,
            "you would die without it",
        ));
    }
    rows
}

fn take_off_rows(game: &Game) -> Vec<Row> {
    let worn = game.player().body.parts.iter().filter(|p| p.is_alien());
    worn.map(|p| {
        let note = format!("HP {}/{}", p.hp, p.max_hp());
        Row::of_part(p, note, Next::Ask(Step::TakeOffConfirm { part: p.id })).refused(game.take_off_refusal(p.id))
    })
    .collect()
}

/// A row for each part of the player's.
fn rows_of_parts(game: &Game, row: impl Fn(PartId, &Part) -> Row) -> Vec<Row> {
    let body = &game.player().body;
    part_rows(game).into_iter().filter_map(|(id, depth)| body.part(id).map(|p| Row { depth, ..row(id, p) })).collect()
}

fn careful_part_rows(game: &Game) -> Vec<Row> {
    rows_of_parts(game, |id, p| {
        let slot = if p.accepted_slot { ", with its extra slot" } else { "" };
        let note = format!("{} accepted{slot}", acceptance_text(p));
        Row::of_part(p, note, Next::Ask(Step::CarefulLoose { part: id })).refused(game.careful_part_refusal(id))
    })
}

fn careful_loose_rows(game: &Game, part: PartId) -> Vec<Row> {
    let kind = game.player().body.part(part).map(Part::category);
    game.loose_parts()
        .into_iter()
        .filter(|(_, p)| Some(p.category()) == kind)
        .map(|(source, p)| {
            let place = if matches!(source, Source::Floor(_)) { ", on the floor" } else { "" };
            let note = format!("HP {}/{}{place}", p.hp, p.max_hp());
            Row::of_part(p, note, Next::Ask(Step::CarefulConfirm { part, source }))
                .refused(game.careful_refusal(part, source))
        })
        .collect()
}

fn evolve_part_rows(game: &Game) -> Vec<Row> {
    rows_of_parts(game, |id, p| {
        let next = Next::Ask(Step::EvolveInto { part: id });
        match game.evolve_cost(id) {
            Ok(cost) => {
                let results = match p.def.upgrade_options().as_slice() {
                    [one] => format!("only one result, the {}", one.name),
                    many => format!("{} results", many.len()),
                };
                Row::of_part(p, format!("{cost} mulch, {results}"), next)
            }
            Err(_) => Row::of_part(p, "", next).refused(Some(short_evolve_refusal(game, p))),
        }
    })
}

/// Why a part can't evolve now, without its name, which the row shows.
fn short_evolve_refusal(game: &Game, p: &Part) -> String {
    match p.upgrade_price() {
        None => "it can't be upgraded any further".to_string(),
        Some(cost) => p.evolve_refusal().unwrap_or_else(|| format!("needs {cost} mulch; you have {}", game.mulch)),
    }
}

fn evolve_into_rows(game: &Game, part: PartId) -> Vec<Row> {
    let options = game.player().body.part(part).map(|p| p.def.upgrade_options()).unwrap_or_default();
    options
        .into_iter()
        .map(|to| {
            let row = Row::new(to.name, "", Next::Ask(Step::EvolveConfirm { part, into: to.name }));
            Row { element: to.element, ..row }.refused(game.guided_refusal(part, to.name))
        })
        .collect()
}

fn reshape_slot_rows(game: &Game) -> Vec<Row> {
    let body = &game.player().body;
    body.rows()
        .into_iter()
        .filter_map(|r| {
            let BodyRow::EmptySlot { holder, slot, .. } = r else { return None };
            let text = format!("{} slot", body.slot_kind(holder, slot)?.name());
            let note = format!("on your {}", body.part(holder)?.name());
            let refused = body.reshape_refusal(holder, slot).map(str::to_string);
            Some(Row::new(text, note, Next::Ask(Step::ReshapeKind { holder, slot })).refused(refused))
        })
        .collect()
}

fn reshape_kind_rows(game: &Game, holder: PartId, slot: usize) -> Vec<Row> {
    let now = game.player().body.slot_kind(holder, slot);
    BUYABLE_SLOTS
        .into_iter()
        .map(|kind| {
            Row::new(format!("{} slot", kind.name()), "", Next::Ask(Step::ReshapeConfirm { holder, slot, kind }))
                .refused((now == Some(kind)).then(|| "it is that type already".to_string()))
        })
        .collect()
}

/// The player's body after evolving `part`, and what would fall off.
fn evolved(game: &Game, part: PartId, into: &str) -> Option<(Body, Vec<Part>)> {
    let mut body = game.player().body.clone();
    let to = body.part(part)?.def.upgrade_option(into)?;
    let loose = body.upgrade(part, to).ok()?;
    Some((body, loose))
}

impl TableScreen {
    pub fn new(game: &Game) -> TableScreen {
        let rows = rows_for(game, Step::Operations);
        TableScreen { step: Step::Operations, selected: first_open(&rows), rows, trail: Vec::new() }
    }

    fn confirming(&self) -> bool {
        matches!(
            self.step,
            Step::CarefulConfirm { .. }
                | Step::EvolveConfirm { .. }
                | Step::ReshapeConfirm { .. }
                | Step::TakeOffConfirm { .. }
        )
    }

    /// Enter or a click: choose the highlighted row.
    fn choose(&mut self, game: &Game) -> ScreenResult {
        let Some(row) = self.rows.get(self.selected).filter(|r| r.refused.is_none()) else { return ScreenResult::Stay };
        match row.next {
            Next::Do(operation) => ScreenResult::Act(Action::Operate(operation)),
            Next::Ask(step) => {
                self.trail.push((self.step, self.selected));
                self.step = step;
                self.rows = rows_for(game, step);
                self.selected = first_open(&self.rows);
                ScreenResult::Stay
            }
        }
    }

    /// Esc: back one step, or out.
    fn back(&mut self, game: &Game) -> ScreenResult {
        let Some((step, selected)) = self.trail.pop() else { return ScreenResult::Close };
        self.step = step;
        self.rows = rows_for(game, step);
        self.selected = selected;
        ScreenResult::Stay
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot((self.step, self.selected))
    }

    /// The side by side view of a careful graft waiting for its yes.
    fn comparison(&self, game: &Game) -> Option<SwapView> {
        let Step::CarefulConfirm { part, source } = self.step else { return None };
        let body = &game.player().body;
        Some(SwapView::careful(body, body.part(part)?, game.peek_part(source)?))
    }

    pub fn update(&mut self, game: &Game) -> ScreenResult {
        if !game.table_here() {
            return ScreenResult::Close;
        }
        if let Some(view) = self.comparison(game) {
            return match swap_compare::choose(swap_compare::read_input(&view.geom()), view.refused.is_none()) {
                Choice::Wait => ScreenResult::Stay,
                Choice::Confirm => self.choose(game),
                Choice::Cancel => self.back(game),
            };
        }
        let confirm = self.confirming();
        if is_key_pressed(KeyCode::Escape) || (confirm && is_key_pressed(KeyCode::N)) {
            return self.back(game);
        }
        let enter = any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]);
        if enter || (confirm && is_key_pressed(KeyCode::Y)) {
            return self.choose(game);
        }
        let l = place(self.list_rows());
        if list_input(&mut self.selected, &l, self.rows.len()) {
            return self.choose(game);
        }
        ScreenResult::Stay
    }

    /// List rows the panel has room for.
    fn list_rows(&self) -> usize {
        match self.step {
            Step::EvolveInto { .. } => self.rows.len().max(STATS_ROWS),
            // Below the yes: what else would happen.
            Step::EvolveConfirm { .. } | Step::ReshapeConfirm { .. } | Step::TakeOffConfirm { .. } => 3,
            _ => self.rows.len(),
        }
    }

    /// The question over the list.
    fn ask(&self, game: &Game) -> String {
        let body = &game.player().body;
        let name = |id: PartId| body.part(id).map_or("part", |p| p.name());
        let slot_name = |holder, slot| {
            let kind = body.slot_kind(holder, slot).map_or("empty", Category::name);
            format!("empty {kind} slot on your {}", name(holder))
        };
        match self.step {
            Step::Operations => {
                let takes = turns_text(OPERATION_COST / TURN);
                format!("Single-use operating table. Each operation takes {takes}, and enemies can still reach you.")
            }
            Step::CarefulPart => "Careful graft: which part are you replacing?".to_string(),
            Step::CarefulLoose { part } | Step::CarefulConfirm { part, .. } => {
                format!("Which loose part replaces your {}? It inherits that part's acceptance.", name(part))
            }
            Step::EvolvePart => format!("Guided evolve: which part? You have {} mulch.", game.mulch),
            Step::EvolveInto { part } if self.rows.len() == 1 => {
                format!("Your {} only has one outcome, so a normal evolve gives the same result.", name(part))
            }
            Step::EvolveInto { part } => format!("What should your {} evolve into?", name(part)),
            Step::EvolveConfirm { part, into } => {
                let cost = body.part(part).and_then(Part::upgrade_price).unwrap_or_default();
                format!("Evolve your {} into the {into} for {cost} mulch? Its acceptance resets to 0%.", name(part))
            }
            Step::ReshapeSlot => "Reshape: which empty slot do you want to change?".to_string(),
            Step::ReshapeKind { holder, slot } => format!("What should the {} become?", slot_name(holder, slot)),
            Step::ReshapeConfirm { holder, slot, kind } => {
                format!("Permanently convert the {} into {} slot?", slot_name(holder, slot), kind.with_article())
            }
            Step::TakeOffPart => "Take a part off: which one?".to_string(),
            Step::TakeOffConfirm { part } => {
                format!("Remove your {}? Both the part and its slot stay intact.", name(part))
            }
        }
    }

    /// What else saying yes would do.
    fn warning(&self, game: &Game) -> Option<String> {
        match self.step {
            Step::EvolveConfirm { part, into } => {
                let names: Vec<&str> = evolved(game, part, into)?.1.iter().map(Part::name).collect();
                (!names.is_empty()).then(|| format!("Falls off: {}.", names.join(", ")))
            }
            Step::ReshapeConfirm { holder, slot, .. } => {
                let n = game.player().body.remembered_beyond(holder, slot);
                let slots = if n == 1 { "the 1 slot".to_string() } else { format!("the {n} slots") };
                (n > 0).then(|| format!("Your body forgets {slots} remembered from what grew here before."))
            }
            Step::TakeOffConfirm { part } => {
                let mut body = game.player().body.clone();
                let loose = body.take_off_alien(part).ok()?;
                let names: Vec<&str> = loose.iter().skip(1).map(Part::name).collect();
                (!names.is_empty()).then(|| format!("Falls off with it: {}.", names.join(", ")))
            }
            _ => None,
        }
    }

    pub fn draw(&self, game: &Game) {
        if let Some(view) = self.comparison(game) {
            swap_compare::draw(&view);
            return;
        }
        let l = place(self.list_rows());
        panel(l.x, l.y, PANEL_W, l.h);
        let x = l.x + PAD;
        let width = PANEL_W - 2.0 * PAD;
        let row_y = |row: usize| l.y + PAD + row as f32 * ROW_H + ROW_H * 0.75;
        text_at("Operating table", x, row_y(0), HIGHLIGHT);
        for (i, line) in wrap_words(&self.ask(game), width, text_width).iter().take(HEAD_ROWS - 3).enumerate() {
            text_at(line, x, row_y(2 + i), TEXT_COLOR);
        }
        let first = first_row(self.selected, l.shown, self.rows.len());
        for (i, row) in self.rows.iter().enumerate().skip(first).take(l.shown) {
            let top = l.list_y + (i - first) as f32 * ROW_H;
            row_background(&l, top, i == self.selected);
            draw_row(row, x, top + ROW_H * 0.75, i == self.selected);
        }
        if let Some(warning) = self.warning(game) {
            for (i, line) in wrap_words(&warning, width, text_width).iter().take(2).enumerate() {
                text_at(line, x, l.list_y + (1 + i) as f32 * ROW_H + ROW_H * 0.75, ENEMY_COLOR);
            }
        }
        self.draw_result_stats(game, &l);
        let help = l.y + l.h - PAD;
        if self.rows.len() > l.shown {
            text_at(&format!("{}-{} of {}", first + 1, first + l.shown, self.rows.len()), x, help - ROW_H, DIM_TEXT);
        }
        let keys = if self.confirming() {
            format!("Enter or Y: yes   Esc or N: back   ({})", turns_text(OPERATION_COST / TURN))
        } else {
            "Up/Down, then Enter, or click: choose   Esc: back".to_string()
        };
        text_at(&keys, x, help, DIM_TEXT);
    }

    /// The highlighted result of a guided evolve, as it would be on the
    /// player's body.
    fn draw_result_stats(&self, game: &Game, l: &super::special_ui::Place) {
        let Step::EvolveInto { part } = self.step else { return };
        let Some(Row { next: Next::Ask(Step::EvolveConfirm { into, .. }), .. }) = self.rows.get(self.selected) else {
            return;
        };
        let Some((body, _)) = evolved(game, part, into) else { return };
        let Some(p) = body.part(part) else { return };
        let x = l.x + PANEL_W * 0.5;
        draw_line(x - PAD * 0.5, l.list_y, x - PAD * 0.5, l.list_y + l.shown as f32 * ROW_H, 1.0, PANEL_BORDER);
        let lines = part_stats_lines(p, &body.part_stats(part), Some(&body));
        draw_lines_at(&lines, x, l.list_y, PANEL_W * 0.5 - PAD, l.shown);
    }
}

/// A row's name and its note, or why it can't be chosen.
fn draw_row(row: &Row, x: f32, y: f32, selected: bool) {
    let color = match (&row.refused, row.element) {
        (Some(_), _) => DIM_TEXT,
        (None, Some(e)) => element_color(e),
        (None, None) if selected => HIGHLIGHT,
        (None, None) => TEXT_COLOR,
    };
    let name_x = x + row.depth.min(8) as f32 * 14.0;
    let note_x = x + NOTE_X;
    text_at(&clip_text(&row.text, note_x - 10.0 - name_x, TEXT_SIZE), name_x, y, color);
    let note = row.refused.as_ref().unwrap_or(&row.note);
    text_at(&clip_text(note, PANEL_W - 2.0 * PAD - NOTE_X, TEXT_SIZE), note_x, y, DIM_TEXT);
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::HUMAN_ARM;
    use crate::game::special_rooms::{SpecialKind, SpecialRoom};
    use crate::map::Tile;
    use crate::test_util::{find, human_game};

    /// A human on a table that works, with nothing it could be used for.
    fn at_table() -> Game {
        let mut g = human_game(1);
        let me = g.player().pos;
        g.map.set(me.0, me.1, Tile::Table);
        g.rooms = vec![crate::map::Room::rect(me.0 - 1, me.1 - 1, 3, 3)];
        g.special = vec![SpecialRoom { table_ready: true, ..SpecialRoom::empty(0, SpecialKind::GraftRoom) }];
        g.inventory.clear();
        g.floor.clear();
        g
    }

    /// Chooses the rows named, one step each, and says yes at the end.
    fn pick(s: &mut TableScreen, g: &Game, rows: &[&str]) -> Option<Operation> {
        for text in rows {
            s.selected = s.rows.iter().position(|r| r.text == *text).unwrap_or_else(|| panic!("no row {text}"));
            assert!(matches!(s.choose(g), ScreenResult::Stay));
        }
        assert!(s.confirming(), "still asks {:?}", s.step);
        match s.choose(g) {
            ScreenResult::Act(Action::Operate(operation)) => Some(operation),
            _ => None,
        }
    }

    #[test]
    fn operations_with_nothing_to_work_on_are_dimmed_with_the_reason() {
        let g = at_table();
        let mut s = TableScreen::new(&g);
        assert_eq!(s.rows.len(), 3);
        assert!(s.rows.iter().all(|r| r.refused.is_some()), "a fresh human with an empty pack and no empty slot");
        s.choose(&g);
        assert_eq!(s.step, Step::Operations);
        assert!(matches!(s.back(&g), ScreenResult::Close));
    }

    #[test]
    fn only_someone_with_an_alien_part_is_offered_to_have_it_taken_off() {
        let mut g = at_table();
        assert!(TableScreen::new(&g).rows.iter().all(|r| r.text != "Take a part off"));
        let vents = crate::test_util::graft(&mut g, 0, &crate::creatures::alien_parts::SPORE_VENTS, None);
        g.read_alien_parts();
        let mut s = TableScreen::new(&g);
        let name = g.player().body.part(vents).unwrap().name();
        assert_eq!(pick(&mut s, &g, &["Take a part off", name]), Some(Operation::TakeOff { part: vents }));
        assert!(s.ask(&g).contains(name));
        for want in [Step::TakeOffPart, Step::Operations] {
            s.back(&g);
            assert_eq!(s.step, want);
        }
    }

    #[test]
    fn every_operation_can_be_reached_and_backed_out_of() {
        let mut g = at_table();
        g.mulch = 10_000;
        let arm = find(&g.player().body, &HUMAN_ARM);
        g.actors[0].body.add_acceptance(arm, 0.5);
        let new = Part::grown(g.ids().next(), &HUMAN_ARM);
        g.inventory.push(new);
        let hand = g.player().body.children(arm)[0];
        g.actors[0].body.sever(hand);

        let mut s = TableScreen::new(&g);
        let got = pick(&mut s, &g, &["Careful graft", "human arm", "human arm"]);
        assert_eq!(got, Some(Operation::CarefulGraft { part: arm, source: Source::Inventory(0) }));
        assert!(s.comparison(&g).is_some_and(|v| v.refused.is_none()));
        for want in [Step::CarefulLoose { part: arm }, Step::CarefulPart, Step::Operations] {
            s.back(&g);
            assert_eq!(s.step, want);
        }

        let into = HUMAN_ARM.upgrade_options()[0].name;
        let got = pick(&mut s, &g, &["Guided evolve", "human arm", into]);
        assert_eq!(got, Some(Operation::GuidedEvolve { part: arm, into }));

        let mut s = TableScreen::new(&g);
        let got = pick(&mut s, &g, &["Reshape a slot", "appendage slot", "head slot"]);
        assert_eq!(got, Some(Operation::Reshape { holder: arm, slot: 0, kind: Category::Head }));
        s.back(&g);
        let same = s.rows.iter().find(|r| r.text == "appendage slot").unwrap();
        assert!(same.refused.is_some(), "it is one already");
    }
}
