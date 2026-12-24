//! Hits on the map: beside whoever was just hit, the damage and the part,
//! or "miss", for a moment. The rules record them (`game::hits`); this only
//! shows them.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text};

use super::*;
use crate::game::{Game, Hit, HitKind};

/// Seconds a hit stays. GUESS: long enough to read two or three short
/// words, gone before the next turn of someone who is thinking.
const SHOWN: f64 = 1.1;
/// Seconds the creature's cell flashes. GUESS.
const FLASH: f64 = 0.18;
const FONT: f32 = 18.0;
const LINE_H: f32 = 17.0;
/// Most lines beside one creature; the last ones are the newest. GUESS.
const MAX_LINES: usize = 4;

/// The hits on show, and since when.
#[derive(Default)]
pub struct Hits {
    list: Vec<Hit>,
    since: f64,
}

/// "-2 arm", "miss", with its colour: what is done to the player reads as
/// a warning.
fn label(hit: &Hit, on_player: bool) -> (String, Color) {
    let bad = if on_player { ENEMY_COLOR } else { HIGHLIGHT };
    match hit.kind {
        HitKind::Hurt(0) => (format!("blocked {}", hit.part), DIM_TEXT),
        HitKind::Hurt(n) => (format!("-{n} {}", hit.part), bad),
        HitKind::Severed => (format!("{} cut off", hit.part), bad),
        HitKind::Mended(n) => (format!("+{n} {}", hit.part), GOOD_COLOR),
        HitKind::Miss => ("miss".to_string(), DIM_TEXT),
    }
}

impl Hits {
    /// Take what the last action did, in place of what is on show. An
    /// action without hits leaves the last ones to fade.
    pub fn take(&mut self, game: &mut Game) {
        if !game.hits.is_empty() {
            self.list = std::mem::take(&mut game.hits);
            self.since = get_time();
        }
    }

    pub fn clear(&mut self) {
        self.list.clear();
    }

    /// Hits that stay up, for the preview of the "Customise UI" screen.
    pub fn draw_still(list: &[Hit], game: &Game, lay: &Layout) {
        draw_list(list, game, lay, 1.0, false);
    }

    /// Draw them over the map. Call before the panels, which cover what
    /// runs past the map's edge.
    pub fn draw(&self, game: &Game, lay: &Layout) {
        let age = get_time() - self.since;
        if self.list.is_empty() || age > SHOWN || !prefs::shows(prefs::Show::Hits) {
            return;
        }
        let left = ((SHOWN - age) / SHOWN) as f32;
        draw_list(&self.list, game, lay, (left * 3.0).min(1.0), age < FLASH);
    }
}

fn draw_list(list: &[Hit], game: &Game, lay: &Layout, alpha: f32, flash: bool) {
    let me = game.player();
    let mut done: Vec<u32> = Vec::new();
    for hit in list {
        if done.contains(&hit.actor) {
            continue;
        }
        done.push(hit.actor);
        // Beside where they are now, or where they fell.
        let now = game.actor(hit.actor).filter(|a| a.is_player() || game.in_view(a.pos));
        let pos = now.map_or(hit.pos, |a| a.pos);
        if !lay.tile_visible(pos) {
            continue;
        }
        if flash && list.iter().any(|h| h.actor == hit.actor && matches!(h.kind, HitKind::Hurt(1..) | HitKind::Severed))
        {
            lay.fill_cell(pos, Color::new(1.0, 0.3, 0.25, 0.55));
        }
        let on_player = hit.actor == me.id;
        let lines: Vec<(String, Color)> =
            list.iter().filter(|h| h.actor == hit.actor).map(|h| label(h, on_player)).collect();
        let lines = &lines[lines.len().saturating_sub(MAX_LINES)..];
        let w = lines.iter().map(|(s, _)| measure_text(s, None, FONT as u16, 1.0).width).fold(0.0, f32::max) + 6.0;
        let (x, y) = lay.cell_origin(pos);
        // The player's on one side and everyone else's on the other, so
        // the two sides of a fight don't cover each other.
        let left_of = if on_player { left_for_player(list, me.pos, me.id) } else { pos.0 < me.pos.0 };
        let left_of = if left_of { x - w - 3.0 >= 0.0 } else { x + lay.cell_w + 3.0 + w > lay.map_area_w };
        let x = if left_of { x - w - 3.0 } else { x + lay.cell_w + 3.0 };
        let h = lines.len() as f32 * LINE_H;
        let y = (y + (lay.cell_h - h) / 2.0).clamp(0.0, (lay.map_area_h - h).max(0.0));
        draw_rectangle(x, y, w, h, Color::new(0.0, 0.0, 0.0, 0.78 * alpha));
        for (i, (text, c)) in lines.iter().enumerate() {
            draw_text(text, x + 3.0, y + i as f32 * LINE_H + 13.0, FONT, Color::new(c.r, c.g, c.b, alpha));
        }
    }
}

/// Whether the player's own hits go to their left: yes, unless whoever
/// else was hit is mostly on that side.
fn left_for_player(list: &[Hit], me: (i32, i32), id: u32) -> bool {
    list.iter().filter(|h| h.actor != id).map(|h| (h.pos.0 - me.0).signum()).sum::<i32>() >= 0
}

#[cfg(test)]
mod tests {
    use super::*;

    fn hit(actor: u32, pos: (i32, i32), kind: HitKind) -> Hit {
        Hit { actor, pos, part: "arm".to_string(), kind }
    }

    #[test]
    fn labels_say_what_happened() {
        assert_eq!(label(&hit(1, (0, 0), HitKind::Hurt(2)), true).0, "-2 arm");
        assert_eq!(label(&hit(1, (0, 0), HitKind::Hurt(0)), true).0, "blocked arm");
        assert_eq!(label(&hit(1, (0, 0), HitKind::Severed), false).0, "arm cut off");
        assert_eq!(label(&hit(1, (0, 0), HitKind::Mended(3)), false).0, "+3 arm");
        assert_eq!(label(&hit(1, (0, 0), HitKind::Miss), false).0, "miss");
    }

    #[test]
    fn the_two_sides_of_a_fight_are_kept_apart() {
        let right = [hit(0, (5, 5), HitKind::Miss), hit(7, (6, 5), HitKind::Miss)];
        assert!(left_for_player(&right, (5, 5), 0));
        let left = [hit(0, (5, 5), HitKind::Miss), hit(7, (4, 5), HitKind::Miss)];
        assert!(!left_for_player(&left, (5, 5), 0));
        assert!(left_for_player(&right[..1], (5, 5), 0));
    }
}
