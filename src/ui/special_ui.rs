//! The screens of special rooms: the altar's (Enter on it), which asks for
//! the part to give, the part that gets the gift and a yes; and a vault's
//! prizes side by side (V), which only looks but for G.

use macroquad::prelude::*;

use super::scale::{screen_height, screen_width};

use super::body_screen::{
    acceptance_text, draw_lines_at, gear_stats_lines, part_stats_lines, text_at, text_width, ROW_H, TEXT_SIZE,
};
use super::sidebar::wrap_words;
use super::*;
use crate::body::{BodyRow, PartId};
use crate::game::special_rooms::Prize;
use crate::game::{Action, Game};
use crate::input::{is_key_pressed, is_mouse_button_pressed, mouse_wheel};

pub(super) const PANEL_W: f32 = 860.0;
pub(super) const PAD: f32 = 18.0;
/// Rows above the part list: the title, two of text, a gap and the headings.
pub(super) const HEAD_ROWS: usize = 6;

/// What the altar's screen is asking.
#[derive(Clone, Copy, Debug, PartialEq, Eq)]
enum Step {
    Give,
    To { give: PartId },
    Confirm { give: PartId, to: PartId },
}

pub struct ShrineScreen {
    step: Step,
    /// The highlighted part row.
    selected: usize,
}

/// The parts of the player's body in the body screen's order, with their
/// depth in the tree.
pub(super) fn part_rows(game: &Game) -> Vec<(PartId, usize)> {
    let rows = game.player().body.rows().into_iter();
    rows.filter_map(|r| match r {
        BodyRow::Part { id, depth } => Some((id, depth)),
        BodyRow::EmptySlot { .. } => None,
    })
    .collect()
}

/// Where the panel and its list are, for `n` part rows.
pub(super) struct Place {
    pub(super) x: f32,
    pub(super) y: f32,
    pub(super) h: f32,
    pub(super) list_y: f32,
    /// Part rows that fit.
    pub(super) shown: usize,
}

pub(super) fn place(n: usize) -> Place {
    let max_rows = ((screen_height() - 24.0 - 2.0 * PAD) / ROW_H) as usize;
    let shown = n.min(max_rows.saturating_sub(HEAD_ROWS + 2)).max(1);
    let h = (HEAD_ROWS + shown + 2) as f32 * ROW_H + 2.0 * PAD;
    let x = ((screen_width() - PANEL_W) / 2.0).floor().max(0.0);
    let y = ((screen_height() - h) / 2.0).floor().max(4.0);
    Place { x, y, h, list_y: y + PAD + HEAD_ROWS as f32 * ROW_H, shown }
}

/// The first row shown so that the selected one is in view.
pub(super) fn first_row(selected: usize, shown: usize, n: usize) -> usize {
    selected.saturating_sub(shown / 2).min(n.saturating_sub(shown))
}

/// One frame's arrow keys, wheel and clicks on a list of `n` rows. True if a
/// row was clicked, which is then the selected one.
pub(super) fn list_input(selected: &mut usize, l: &Place, n: usize) -> bool {
    if n == 0 {
        return false;
    }
    let wheel = mouse_wheel().1;
    if any_pressed(&[KeyCode::Up, KeyCode::W]) {
        *selected = (*selected + n - 1) % n;
    } else if any_pressed(&[KeyCode::Down, KeyCode::X]) {
        *selected = (*selected + 1) % n;
    } else if wheel != 0.0 {
        *selected = if wheel > 0.0 { selected.saturating_sub(1) } else { (*selected + 1).min(n - 1) };
    } else if is_mouse_button_pressed(MouseButton::Left) {
        let first = first_row(*selected, l.shown, n);
        let under =
            (0..l.shown.min(n)).find(|i| mouse_in(l.x + 8.0, l.list_y + *i as f32 * ROW_H, PANEL_W - 16.0, ROW_H));
        if let Some(i) = under {
            *selected = first + i;
            return true;
        }
    }
    false
}

/// Behind a list row: the selected one, or the one under the mouse.
pub(super) fn row_background(l: &Place, top: f32, selected: bool) {
    if selected {
        draw_rectangle(l.x + 8.0, top, PANEL_W - 16.0, ROW_H, SELECT_BG);
    } else if mouse_in(l.x + 8.0, top, PANEL_W - 16.0, ROW_H) {
        draw_rectangle(l.x + 8.0, top, PANEL_W - 16.0, ROW_H, HOVER_COLOR);
    }
}

impl ShrineScreen {
    pub fn new(game: &Game) -> ShrineScreen {
        let mut s = ShrineScreen { step: Step::Give, selected: 0 };
        s.select_first(game);
        s
    }

    /// Highlight the first part that can be chosen now.
    fn select_first(&mut self, game: &Game) {
        self.selected = part_rows(game).iter().position(|(id, _)| self.refusal(game, *id).is_none()).unwrap_or(0);
    }

    /// Why a part can't be chosen in this step, if so.
    fn refusal(&self, game: &Game, part: PartId) -> Option<String> {
        match self.step {
            Step::Give => game.offer_refusal(part),
            Step::To { give } => game.gift_here().and_then(|g| game.gift_refusal(g, give, part)),
            Step::Confirm { .. } => None,
        }
    }

    /// Enter or a click: choose the highlighted part, or say yes.
    fn choose(&mut self, game: &Game) -> ScreenResult {
        if let Step::Confirm { give, to } = self.step {
            return ScreenResult::Act(Action::Offer { give, to });
        }
        let Some((id, _)) = part_rows(game).get(self.selected).copied() else { return ScreenResult::Stay };
        if self.refusal(game, id).is_some() {
            return ScreenResult::Stay;
        }
        self.step = match self.step {
            Step::To { give } => Step::Confirm { give, to: id },
            _ => Step::To { give: id },
        };
        if let Step::To { .. } = self.step {
            self.select_first(game);
        }
        ScreenResult::Stay
    }

    /// Esc: back one step, or out.
    fn back(&mut self, game: &Game) -> ScreenResult {
        self.step = match self.step {
            Step::Give => return ScreenResult::Close,
            Step::To { .. } => Step::Give,
            Step::Confirm { give, .. } => Step::To { give },
        };
        self.select_first(game);
        ScreenResult::Stay
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        spot((self.step, self.selected))
    }

    pub fn update(&mut self, game: &Game) -> ScreenResult {
        if game.gift_here().is_none() {
            return ScreenResult::Close;
        }
        let confirm = matches!(self.step, Step::Confirm { .. });
        if is_key_pressed(KeyCode::Escape) || (confirm && is_key_pressed(KeyCode::N)) {
            return self.back(game);
        }
        if any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space]) || (confirm && is_key_pressed(KeyCode::Y)) {
            return self.choose(game);
        }
        let n = part_rows(game).len();
        let l = place(n);
        if confirm {
            let yes =
                is_mouse_button_pressed(MouseButton::Left) && mouse_in(l.x + PAD, l.list_y, PANEL_W - 2.0 * PAD, ROW_H);
            return if yes { self.choose(game) } else { ScreenResult::Stay };
        }
        if list_input(&mut self.selected, &l, n) {
            return self.choose(game);
        }
        ScreenResult::Stay
    }

    pub fn draw(&self, game: &Game) {
        let Some(gift) = game.gift_here() else { return };
        let body = &game.player().body;
        let rows = part_rows(game);
        let l = place(rows.len());
        panel(l.x, l.y, PANEL_W, l.h);
        let x = l.x + PAD;
        let row_y = |row: usize| l.y + PAD + row as f32 * ROW_H + ROW_H * 0.75;
        text_at("Altar", x, row_y(0), HIGHLIGHT);
        let title = format!("Gift: {}", gift.text());
        for (i, line) in wrap_words(&title, PANEL_W - 2.0 * PAD, text_width).iter().take(3).enumerate() {
            text_at(line, x, row_y(1 + i), GOOD_COLOR);
        }
        let name = |id: PartId| body.part(id).map_or("part", |p| p.name());
        let help = l.y + l.h - PAD;
        let list_text = |i: usize| l.list_y + i as f32 * ROW_H + ROW_H * 0.75;
        let ask = match self.step {
            Step::Give => "Which part do you offer? It is permanently destroyed, though its slot remains.".to_string(),
            Step::To { give } => format!("Offering your {}. Which part receives the gift?", name(give)),
            Step::Confirm { give, to } => {
                let gain = body.part(to).map_or(gift, |p| gift.on(p)).text();
                let again = format!("Permanently sacrifice your {} so your {} gains {gain}?", name(give), name(to));
                text_at(&clip_text(&again, PANEL_W - 2.0 * PAD, TEXT_SIZE), x, row_y(HEAD_ROWS - 2), TEXT_COLOR);
                if mouse_in(x, l.list_y, PANEL_W - 2.0 * PAD, ROW_H) {
                    draw_rectangle(x - 6.0, l.list_y, PANEL_W - 2.0 * PAD + 12.0, ROW_H, HOVER_COLOR);
                }
                text_at("Yes, give it (Enter)", x, list_text(0), HIGHLIGHT);
                let loose: Vec<String> = body.clone().destroy(give).iter().map(|p| p.name().to_string()).collect();
                if !loose.is_empty() {
                    let text = format!("Detaches intact with it: {}.", loose.join(", "));
                    text_at(&clip_text(&text, PANEL_W - 2.0 * PAD, TEXT_SIZE), x, list_text(1), DIM_TEXT);
                }
                text_at("Enter or Y: yes   Esc or N: back   (1 turn)", x, help, DIM_TEXT);
                return;
            }
        };
        text_at(&clip_text(&ask, PANEL_W - 2.0 * PAD, TEXT_SIZE), x, row_y(HEAD_ROWS - 2), TEXT_COLOR);
        let (c_acc, c_hp, c_why) = (l.x + 320.0, l.x + 400.0, l.x + 500.0);
        for (text, cx) in [("part", x), ("accepted", c_acc - 20.0), ("hp", c_hp + 10.0)] {
            text_at(text, cx, row_y(HEAD_ROWS - 1), DIM_TEXT);
        }
        let first = first_row(self.selected, l.shown, rows.len());
        for (i, (id, depth)) in rows.iter().enumerate().skip(first).take(l.shown) {
            let Some(p) = body.part(*id) else { continue };
            let top = l.list_y + (i - first) as f32 * ROW_H;
            row_background(&l, top, i == self.selected);
            let why = self.refusal(game, *id);
            let color = match &why {
                Some(_) => DIM_TEXT,
                None if i == self.selected => HIGHLIGHT,
                None => TEXT_COLOR,
            };
            let y = list_text(i - first);
            let nx = x + (*depth).min(8) as f32 * 14.0;
            let name_color = if why.is_some() { color } else { part_color(p, color) };
            text_at(&clip_text(p.name(), c_acc - 30.0 - nx, TEXT_SIZE), nx, y, name_color);
            text_at(&acceptance_text(p), c_acc, y, color);
            text_at(&format!("{}/{}", p.hp, p.max_hp()), c_hp, y, color);
            // A part that would gain less than the gift says so.
            let less = matches!(self.step, Step::To { .. }) && gift.on(p) != gift;
            let why = why.or_else(|| less.then(|| format!("gains only {}", gift.on(p).text())));
            if let Some(why) = why {
                text_at(&clip_text(&why, l.x + PANEL_W - PAD - c_why, TEXT_SIZE), c_why, y, DIM_TEXT);
            }
        }
        if rows.len() > l.shown {
            text_at(&format!("{}-{} of {}", first + 1, first + l.shown, rows.len()), x, help - ROW_H, DIM_TEXT);
        }
        text_at("Up/Down, then Enter, or click: choose   Esc: back", x, help, DIM_TEXT);
    }
}

/// A vault's prizes side by side.
pub struct PrizeScreen {
    /// Where one of them lies.
    at: (i32, i32),
}

impl PrizeScreen {
    /// For the vault of the prize under the mouse, or else under the player.
    pub fn open(game: &Game, hover: Option<(i32, i32)>) -> Option<PrizeScreen> {
        let spots = hover.into_iter().chain([game.player().pos]);
        spots.into_iter().find(|p| game.known_prize_at(*p).is_some()).map(|at| PrizeScreen { at })
    }

    pub fn update(&mut self, game: &Game) -> ScreenResult {
        if game.known_prize_at(self.at).is_none() || any_pressed(&[KeyCode::Escape, KeyCode::V]) {
            return ScreenResult::Close;
        }
        if is_key_pressed(KeyCode::G) && game.known_prize_at(game.player().pos).is_some() {
            return ScreenResult::Act(Action::PickUp);
        }
        ScreenResult::Stay
    }

    pub fn draw(&self, game: &Game) {
        let Some((vault, _)) = game.known_prize_at(self.at) else { return };
        // Those not seen yet stay a surprise.
        let seen: Vec<&((i32, i32), Prize)> = vault.prizes.iter().filter(|(p, _)| game.has_explored(*p)).collect();
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), BLACK);
        panel(0.0, 0.0, screen_width(), screen_height());
        text_at("Vault: take one, and the others crumble", PAD, 30.0, HIGHLIGHT);
        let col = (screen_width() - PAD) / vault.prizes.len().max(1) as f32;
        let top = 30.0 + 2.0 * ROW_H;
        let rows = ((screen_height() - top - 2.0 * ROW_H) / ROW_H).max(1.0) as usize;
        for (i, (pos, prize)) in seen.iter().enumerate() {
            let x = PAD + i as f32 * col;
            if i > 0 {
                draw_line(x - PAD * 0.5, top - ROW_H, x - PAD * 0.5, screen_height() - 2.0 * ROW_H, 1.0, PANEL_BORDER);
            }
            if *pos == game.player().pos {
                text_at("You stand on this one.", x, top - 6.0, GOOD_COLOR);
            }
            let lines = match prize {
                Prize::Gear(g) => gear_stats_lines(g, &targets(game, g)),
                Prize::Part(p) => part_stats_lines(p, &p.stats(), None),
            };
            draw_lines_at(&lines, x, top, col - PAD, rows);
        }
        text_at("Stand on a prize and press G to take it.   Esc or V: close", PAD, screen_height() - 14.0, DIM_TEXT);
    }
}

/// The names of the player's parts a piece of gear could go on.
fn targets<'g>(game: &'g Game, g: &crate::items::Gear) -> Vec<&'g str> {
    let body = &game.player().body;
    let fits = |id: PartId| {
        if g.def.holdable() {
            body.hands_for(id, g.size()).is_ok()
        } else {
            body.wear_check(id, g).is_ok()
        }
    };
    let hands = body.hands();
    body.parts.iter().filter(|p| (!g.def.holdable() || hands.contains(&p.id)) && fits(p.id)).map(|p| p.name()).collect()
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::special_rooms::{Gift, SpecialKind, SpecialRoom};
    use crate::map::Tile;
    use crate::test_util::human_game;

    #[test]
    fn the_altar_asks_for_a_part_a_receiver_and_a_yes() {
        let mut g = human_game(1);
        let me = g.player().pos;
        g.map.set(me.0, me.1, Tile::Altar);
        g.rooms = vec![crate::map::Room::rect(me.0 - 1, me.1 - 1, 3, 3)];
        g.special =
            vec![SpecialRoom { seen: true, gift: Some(Gift::MaxHp(8)), ..SpecialRoom::empty(0, SpecialKind::Shrine) }];
        let arm = g.player().body.parts.iter().find(|p| p.name() == "human arm").unwrap().id;
        let mut s = ShrineScreen::new(&g);
        s.choose(&g);
        assert_eq!(s.step, Step::Give, "nothing is accepted enough yet");
        g.actors[0].body.part_mut(arm).unwrap().acceptance = 0.5;
        let mut s = ShrineScreen::new(&g);
        s.choose(&g);
        assert_eq!(s.step, Step::To { give: arm }, "the first part it takes is highlighted");
        s.choose(&g);
        assert!(matches!(s.step, Step::Confirm { give, .. } if give == arm));
        s.back(&g);
        assert_eq!(s.step, Step::To { give: arm });
        s.choose(&g);
        assert!(matches!(s.choose(&g), ScreenResult::Act(Action::Offer { give, .. }) if give == arm));
    }

    #[test]
    fn the_selected_row_is_always_shown() {
        for n in 1..40 {
            for shown in 1..=n {
                for sel in 0..n {
                    let f = first_row(sel, shown, n);
                    assert!((f..f + shown).contains(&sel) && f + shown <= n, "{sel} of {n}, {shown} shown, from {f}");
                }
            }
        }
    }
}
