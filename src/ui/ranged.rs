//! Ranged attacks on the map (T): a small menu of everything you can throw
//! or fire (`Game::shot_options`), then targeting on the map itself. The
//! target cycles through visible enemies with Tab or the direction keys,
//! or follows the mouse; Enter, F, T or a click fires.
//!
//! Quick repeat: the menu opens on the shot used last, and targeting opens
//! on the creature shot last (if still in view), so T T T fires again.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, screen_height, screen_width};

use super::*;
use crate::game::{Action, Game, Shot, ShotOption};
use crate::input::{is_key_pressed, is_mouse_button_pressed, mouse_wheel};
use crate::map::distance;

const PANEL_W: f32 = 760.0;
const ROW_H: f32 = 22.0;
const TEXT_SIZE: f32 = 20.0;
const PAD: f32 = 18.0;
/// Shots listed with letters a to s; T is kept for "use the highlighted
/// one" so T T repeats the last shot. More options scroll with Up/Down.
const MAX_LETTERS: usize = 19;
/// Most rows the menu shows at once. GUESS: plenty for one body's hands
/// and inventory.
const MAX_ROWS: usize = 14;
/// Height of the targeting banner across the top of the map.
const BANNER_H: f32 = 52.0;
/// Extra banner height for the "in the way" warning line.
const WARNING_H: f32 = 20.0;
/// Line-of-fire dots between you and the target.
const LINE_OK: Color = Color::new(1.0, 0.95, 0.4, 0.22);
const LINE_BAD: Color = Color::new(1.0, 0.35, 0.3, 0.22);

/// What the last ranged attack was, kept between uses of T so the menu
/// and the target start where you left them.
#[derive(Clone, Copy, Debug, Default)]
pub struct RangedMemory {
    pub shot: Option<Shot>,
    pub target: Option<u32>,
}

/// One row of the menu.
enum MenuRow {
    Shot(ShotOption),
    /// Something else to do with a launcher (R and M on the map).
    Other {
        action: Action,
        label: String,
        note: String,
        /// False: choosing it only says why not (too little mulch).
        ready: bool,
    },
    /// Call a star down on a tile (`Game::star_offer`), after this many
    /// turns.
    Star {
        part: &'static str,
        wait: u64,
    },
}

impl MenuRow {
    fn shot(&self) -> Option<Shot> {
        match self {
            MenuRow::Shot(o) => Some(o.shot),
            MenuRow::Other { .. } | MenuRow::Star { .. } => None,
        }
    }

    fn is_reload(&self) -> bool {
        matches!(self, MenuRow::Other { action: Action::Reload, .. })
    }
}

/// Every shot, then a star to call down, then Reload if a held launcher
/// waits on it, then Make ammo if one is held.
fn menu_rows(game: &Game) -> Vec<MenuRow> {
    let mut out: Vec<MenuRow> = game.shot_options().into_iter().map(MenuRow::Shot).collect();
    out.extend(game.star_offer().map(|(part, wait)| MenuRow::Star { part, wait }));
    if let Some(names) = game.reload_names() {
        out.push(MenuRow::Other {
            action: Action::Reload,
            label: format!("reload your {names}"),
            note: "1 turn (R)".to_string(),
            ready: true,
        });
    }
    if let (Ok(action), Some((what, cost))) = (game.make_ammo_action(), game.make_ammo_offer()) {
        let note = format!("{cost} mulch of your {}, 1 turn (M)", game.mulch);
        out.push(MenuRow::Other { action, label: format!("make {what}"), note, ready: game.mulch >= cost });
    }
    out
}

/// Whether the mouse points at another tile than last frame. On the first
/// frame it hasn't: a mouse at rest must not take the mark off the enemy.
fn mouse_moved(last: &mut Option<Option<(i32, i32)>>, hover: Option<(i32, i32)>) -> bool {
    last.replace(hover).is_some_and(|before| before != hover)
}

/// The row the menu opens on: the shot used last, or Reload when that
/// launcher waits on it, else the first.
fn first_row(rows: &[MenuRow], last: Option<Shot>) -> usize {
    let used = last.and_then(|s| rows.iter().position(|r| r.shot() == Some(s)));
    let reload = || rows.iter().position(MenuRow::is_reload).filter(|_| matches!(last, Some(Shot::Fire(_))));
    used.or_else(reload).unwrap_or(0)
}

enum Stage {
    /// Choosing what to throw or fire; `selected` indexes `menu_rows`.
    Pick { selected: usize },
    /// Choosing whom to shoot.
    Aim {
        shot: Shot,
        target: Option<u32>,
        /// The hovered tile last frame, so the mouse only moves the target
        /// when it moves.
        last_hover: Option<(i32, i32)>,
    },
    /// Choosing the tile to call a star down on.
    /// `last_hover` is the tile the mouse pointed at last frame, if there
    /// was one yet.
    Star { at: (i32, i32), last_hover: Option<Option<(i32, i32)>> },
}

/// The ranged-attack mode: menu, then targeting.
pub struct RangedScreen {
    stage: Stage,
    /// The first menu row shown (when there are more than `MAX_ROWS`).
    scroll: usize,
    /// Abilities: opened from a top-row digit bound to a natural shot,
    /// that digit (1-9) fires too.
    fire_digit: Option<u8>,
}

/// Visible enemies with their positions.
fn enemies(game: &Game) -> Vec<(u32, (i32, i32))> {
    game.visible_enemies().into_iter().filter_map(|id| game.actor(id).map(|a| (id, a.pos))).collect()
}

/// Enemy ids in targeting order: nearest first, ties top to bottom then
/// left to right, so Tab sweeps outwards from you.
pub fn targets_in_order(me: (i32, i32), enemies: &[(u32, (i32, i32))]) -> Vec<u32> {
    let mut v = enemies.to_vec();
    v.sort_by_key(|&(id, p)| (distance(me, p), p.1, p.0, id));
    v.into_iter().map(|(id, _)| id).collect()
}

/// The target `step` places after `current` in `order` (negative steps go
/// back), wrapping round. With no current target (or one that is gone),
/// the first in order.
pub fn cycle_target(order: &[u32], current: Option<u32>, step: i32) -> Option<u32> {
    if order.is_empty() {
        return None;
    }
    let n = order.len() as i32;
    match current.and_then(|c| order.iter().position(|&id| id == c)) {
        Some(i) => Some(order[(i as i32 + step).rem_euclid(n) as usize]),
        None => Some(order[0]),
    }
}

/// The enemy best reached by moving from `from` in direction `dir`: only
/// ones on that side count, and among those the nearest and most nearly
/// in line wins. None if nothing lies that way.
pub fn target_toward(from: (i32, i32), dir: (i32, i32), enemies: &[(u32, (i32, i32))]) -> Option<u32> {
    enemies
        .iter()
        .filter_map(|&(id, p)| {
            let (vx, vy) = ((p.0 - from.0) as f32, (p.1 - from.1) as f32);
            let dot = vx * dir.0 as f32 + vy * dir.1 as f32;
            // Squared length over the projection: small when near and in line.
            (dot > 0.0).then(|| (id, (vx * vx + vy * vy) / dot))
        })
        .min_by(|a, b| a.1.total_cmp(&b.1))
        .map(|(id, _)| id)
}

/// The tiles a shot passes over from `from` to `to` (Bresenham, the same
/// walk as line of sight): every tile after `from`, ending at `to`.
pub fn line_tiles(from: (i32, i32), to: (i32, i32)) -> Vec<(i32, i32)> {
    let mut out = Vec::new();
    let (mut x, mut y) = from;
    let (dx, dy) = ((to.0 - x).abs(), -(to.1 - y).abs());
    let (sx, sy) = (if x < to.0 { 1 } else { -1 }, if y < to.1 { 1 } else { -1 });
    let mut err = dx + dy;
    while (x, y) != to {
        let e2 = 2 * err;
        if e2 >= dy {
            err += dy;
            x += sx;
        }
        if e2 <= dx {
            err += dx;
            y += sy;
        }
        out.push((x, y));
    }
    out
}

/// "2-4 sharp  range 1-6  -2%/tile" for a shot ("2-4 fire" for a
/// breath, "2-4 sharp + fire" for a fire-tipped spine).
fn shot_stats(game: &Game, o: &ShotOption) -> (String, String) {
    let a = &o.attack;
    let el = game.strike_element(game.player(), a);
    let dmg = format!("{}-{} {}", a.damage.0, a.damage.1, super::element_ui::attack_kind_text(a.damage_type, el));
    let dmg = game.player().body.attack_text(a, &dmg);
    let range = match a.range {
        Some(r) => format!("range {}-{}  -{}%/tile", r.min, r.max, fmt_falloff(r.falloff)),
        None => "range ?".to_string(),
    };
    (dmg, range)
}

fn fmt_falloff(f: f32) -> String {
    if f.fract() == 0.0 {
        format!("{f:.0}")
    } else {
        format!("{f:.1}")
    }
}

impl RangedScreen {
    /// Open the menu, on the shot used last if it is still there. Err with
    /// a message if there is nothing to throw or fire.
    pub fn open(game: &Game, memory: &RangedMemory) -> Result<RangedScreen, String> {
        let rows = menu_rows(game);
        if rows.is_empty() {
            return Err("You have nothing to throw or fire.".to_string());
        }
        let selected = first_row(&rows, memory.shot);
        let scroll = selected.saturating_sub(MAX_ROWS - 1);
        Ok(RangedScreen { stage: Stage::Pick { selected }, scroll, fire_digit: None })
    }

    /// Abilities: straight to targeting with a natural shot from `part`,
    /// opened by top-row digit `digit` (which then also fires).
    pub fn aim_natural(game: &Game, memory: &mut RangedMemory, part: crate::body::PartId, digit: u8) -> RangedScreen {
        let shot = Shot::Natural(part);
        memory.shot = Some(shot);
        RangedScreen { stage: Self::aim(game, memory, shot), scroll: 0, fire_digit: Some(digit) }
    }

    /// Straight to choosing the tile a star falls on, which starts where
    /// the enemy you would shoot stands. `digit`: as in `aim_natural`.
    pub fn aim_star(game: &Game, memory: &RangedMemory, digit: Option<u8>) -> RangedScreen {
        RangedScreen { stage: Self::star_stage(game, memory), scroll: 0, fire_digit: digit }
    }

    fn star_stage(game: &Game, memory: &RangedMemory) -> Stage {
        let me = game.player().pos;
        let at = Self::first_target(game, memory).and_then(|t| game.actor(t)).map_or(me, |a| a.pos);
        Stage::Star { at, last_hover: None }
    }

    /// The tile to show in the sidebar's hover panel while aiming: the
    /// target's.
    pub fn focus(&self, game: &Game) -> Option<(i32, i32)> {
        match self.stage {
            Stage::Aim { target: Some(t), .. } => game.actor(t).map(|a| a.pos),
            Stage::Star { at, .. } => Some(at),
            _ => None,
        }
    }

    fn option(options: &[ShotOption], shot: Shot) -> Option<&ShotOption> {
        options.iter().find(|o| o.shot == shot)
    }

    /// The last target if it is still in view, otherwise the nearest enemy.
    fn first_target(game: &Game, memory: &RangedMemory) -> Option<u32> {
        let order = targets_in_order(game.player().pos, &enemies(game));
        memory.target.filter(|t| order.contains(t)).or_else(|| order.first().copied())
    }

    /// Start aiming `shot` at the first target.
    fn aim(game: &Game, memory: &RangedMemory, shot: Shot) -> Stage {
        Stage::Aim { shot, target: Self::first_target(game, memory), last_hover: None }
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> String {
        match &self.stage {
            Stage::Pick { selected } => spot(selected),
            Stage::Aim { target, .. } => spot(target),
            Stage::Star { at, .. } => spot(at),
        }
    }

    /// Whether a target is being chosen, and no longer what to throw or fire.
    pub fn is_aiming(&self) -> bool {
        !matches!(self.stage, Stage::Pick { .. })
    }

    /// Handle a frame of input. `hover` is the map tile under the mouse.
    pub fn update(&mut self, game: &Game, memory: &mut RangedMemory, hover: Option<(i32, i32)>) -> ScreenResult {
        if is_key_pressed(KeyCode::Escape) {
            return ScreenResult::Close;
        }
        match &mut self.stage {
            Stage::Pick { selected } => {
                let menu = menu_rows(game);
                let n = menu.len();
                if n == 0 {
                    return ScreenResult::Close;
                }
                let mut sel = (*selected).min(n - 1);
                let mut chosen = None;
                if is_key_pressed(KeyCode::Up) {
                    sel = (sel + n - 1) % n;
                }
                if is_key_pressed(KeyCode::Down) {
                    sel = (sel + 1) % n;
                }
                if any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::Space, KeyCode::T]) {
                    chosen = Some(sel);
                }
                if let Some(i) = letter_pressed() {
                    // 't' (19) is the "highlighted" key above, never a row.
                    if i < MAX_LETTERS && i < n {
                        chosen = Some(i);
                    }
                }
                let l = MenuLayout::new(n.min(MAX_ROWS));
                let wheel = mouse_wheel().1;
                if wheel != 0.0 && n > MAX_ROWS {
                    let max_scroll = n - MAX_ROWS;
                    self.scroll =
                        if wheel > 0.0 { self.scroll.saturating_sub(1) } else { (self.scroll + 1).min(max_scroll) };
                }
                if is_mouse_button_pressed(MouseButton::Left) {
                    if let Some(row) = (0..n.min(MAX_ROWS)).find(|&r| l.row_hit(r)) {
                        chosen = Some(self.scroll + row);
                    }
                }
                // Keep the selection in view.
                if sel < self.scroll {
                    self.scroll = sel;
                } else if sel >= self.scroll + MAX_ROWS {
                    self.scroll = sel + 1 - MAX_ROWS;
                }
                *selected = sel;
                match chosen.and_then(|i| menu.get(i)) {
                    Some(MenuRow::Shot(o)) => {
                        memory.shot = Some(o.shot);
                        self.stage = Self::aim(game, memory, o.shot);
                        ScreenResult::Stay
                    }
                    // Without the mulch the rules say why not.
                    Some(MenuRow::Other { action, .. }) => ScreenResult::Act(*action),
                    // Not ready: calling it anyway says how long.
                    Some(MenuRow::Star { wait, .. }) if *wait > 0 => {
                        ScreenResult::Act(Action::CallStar { at: game.player().pos })
                    }
                    Some(MenuRow::Star { .. }) => {
                        self.stage = Self::star_stage(game, memory);
                        ScreenResult::Stay
                    }
                    None => ScreenResult::Stay,
                }
            }
            Stage::Star { at, last_hover } => Self::aim_at_tile(game, at, last_hover, self.fire_digit, hover),
            Stage::Aim { shot, target, last_hover } => {
                if Self::option(&game.shot_options(), *shot).is_none() {
                    return ScreenResult::Close;
                }
                if is_mouse_button_pressed(MouseButton::Right) {
                    return ScreenResult::Close;
                }
                let me = game.player().pos;
                let found = enemies(game);
                let order = targets_in_order(me, &found);
                if target.is_some_and(|t| !order.contains(&t)) {
                    *target = None;
                }
                if is_key_pressed(KeyCode::Tab) {
                    *target = cycle_target(&order, *target, if shift_down() { -1 } else { 1 });
                }
                if let Some(dir) = direction_tapped() {
                    let from = target.and_then(|t| game.actor(t)).map_or(me, |a| a.pos);
                    let others: Vec<_> = found.iter().copied().filter(|(id, _)| Some(*id) != *target).collect();
                    *target = target_toward(from, dir, &others).or(*target).or_else(|| order.first().copied());
                }
                let hovered = hover.and_then(|t| game.actor_at(t)).map(|a| a.id).filter(|id| order.contains(id));
                if hover != *last_hover {
                    *last_hover = hover;
                    if hovered.is_some() {
                        *target = hovered;
                    }
                }
                let fire_key = fire_pressed(self.fire_digit);
                let click = is_mouse_button_pressed(MouseButton::Left);
                if click && hovered.is_some() {
                    *target = hovered;
                }
                if fire_key || (click && hovered.is_some()) {
                    if let Some(t) = *target {
                        memory.shot = Some(*shot);
                        memory.target = Some(t);
                        return ScreenResult::Act(Action::Shoot { shot: *shot, target: t });
                    }
                }
                ScreenResult::Stay
            }
        }
    }

    /// A frame of choosing a star's tile: the direction keys move it a tile,
    /// Tab goes round the enemies in view, the mouse points.
    fn aim_at_tile(
        game: &Game,
        at: &mut (i32, i32),
        last_hover: &mut Option<Option<(i32, i32)>>,
        digit: Option<u8>,
        hover: Option<(i32, i32)>,
    ) -> ScreenResult {
        if is_mouse_button_pressed(MouseButton::Right) || game.star_offer().is_none() {
            return ScreenResult::Close;
        }
        if is_key_pressed(KeyCode::Tab) {
            let order = targets_in_order(game.player().pos, &enemies(game));
            let now = game.actor_at(*at).map(|a| a.id);
            let next = cycle_target(&order, now, if shift_down() { -1 } else { 1 });
            *at = next.and_then(|t| game.actor(t)).map_or(*at, |a| a.pos);
        }
        if let Some((dx, dy)) = direction_tapped() {
            let next = (at.0 + dx, at.1 + dy);
            if game.map.in_bounds(next.0, next.1) {
                *at = next;
            }
        }
        if mouse_moved(last_hover, hover) {
            *at = hover.unwrap_or(*at);
        }
        let click = is_mouse_button_pressed(MouseButton::Left) && hover.is_some();
        if click {
            *at = hover.unwrap_or(*at);
        }
        // A tile no star can reach only shows why, in the banner.
        if (click || fire_pressed(digit)) && game.star_refusal(*at).is_none() {
            return ScreenResult::Act(Action::CallStar { at: *at });
        }
        ScreenResult::Stay
    }

    /// Highlights on the map while aiming: the line of fire, the target,
    /// and a faint mark on every other enemy in view. Draw after the world
    /// and before the panels.
    pub fn draw_map(&self, game: &Game, lay: &Layout) {
        if let Stage::Star { at, .. } = self.stage {
            if lay.tile_visible(at) {
                lay.outline_cell(at, 2.0, if game.star_refusal(at).is_none() { HIGHLIGHT } else { ENEMY_COLOR });
            }
            return;
        }
        let Stage::Aim { shot, target, .. } = self.stage else { return };
        let me = game.player().pos;
        for (id, pos) in enemies(game) {
            if Some(id) != target && lay.tile_visible(pos) {
                lay.outline_cell(pos, 1.0, Color::new(HIGHLIGHT.r, HIGHLIGHT.g, HIGHLIGHT.b, 0.35));
            }
        }
        let Some(t) = target.and_then(|t| game.actor(t)) else { return };
        let options = game.shot_options();
        let ok = Self::option(&options, shot).is_some_and(|o| game.shot_chance(&o.attack, t.id).is_ok());
        let tiles = line_tiles(me, t.pos);
        for &p in &tiles[..tiles.len().saturating_sub(1)] {
            if lay.tile_visible(p) {
                let (x, y) = lay.cell_origin(p);
                let s = (lay.cell_w.min(lay.cell_h) * 0.3).max(3.0);
                draw_rectangle(
                    x + (lay.cell_w - s) / 2.0,
                    y + (lay.cell_h - s) / 2.0,
                    s,
                    s,
                    if ok { LINE_OK } else { LINE_BAD },
                );
            }
        }
        lay.outline_cell(t.pos, 2.0, if ok { HIGHLIGHT } else { ENEMY_COLOR });
    }

    /// The menu, or the targeting banner across the top of the map.
    pub fn draw(&self, game: &Game, lay: &Layout) {
        match self.stage {
            Stage::Pick { selected } => self.draw_menu(game, &menu_rows(game), selected),
            Stage::Aim { shot, target, .. } => {
                let options = game.shot_options();
                let Some(o) = Self::option(&options, shot) else { return };
                draw_banner(game, lay, o, target, self.fire_digit);
            }
            Stage::Star { at, .. } => draw_star_banner(game, lay, at, self.fire_digit),
        }
    }

    fn draw_menu(&self, game: &Game, menu: &[MenuRow], selected: usize) {
        let n = menu.len();
        let rows = n.min(MAX_ROWS);
        let l = MenuLayout::new(rows);
        panel(l.x, l.y, PANEL_W, l.h);
        let tx = l.x + PAD;
        let base = |top: f32| top + ROW_H * 0.75;
        let text = |s: &str, x: f32, top: f32, c: Color| draw_text(s, x, base(top), TEXT_SIZE, c);
        draw_text("Throw or fire", tx, l.y + PAD + 18.0, 24.0, HIGHLIGHT);

        // Chance against the enemy you would aim at first.
        let me = game.player().pos;
        let first = targets_in_order(me, &enemies(game)).first().copied();
        let first_actor = first.and_then(|id| game.actor(id));
        let vs = match first_actor {
            Some(a) => format!("vs {} ({} away)", a.name(), distance(me, a.pos)),
            None => "no enemy in sight".to_string(),
        };
        let (c_dmg, c_range, c_hit) = (l.x + 300.0, l.x + 420.0, l.x + 610.0);
        // A long name starts further left, to end inside the panel.
        let vs_w = measure_text(&vs, None, TEXT_SIZE as u16, 1.0).width;
        text(&vs, c_hit.min(l.x + PANEL_W - PAD - vs_w), l.rows_y - ROW_H, DIM_TEXT);

        for row in 0..rows {
            let i = self.scroll + row;
            let Some(entry) = menu.get(i) else { break };
            let top = l.rows_y + row as f32 * ROW_H;
            if i == selected {
                draw_rectangle(l.x + 8.0, top, PANEL_W - 16.0, ROW_H, SELECT_BG);
            } else if l.row_hit(row) {
                draw_rectangle(l.x + 8.0, top, PANEL_W - 16.0, ROW_H, HOVER_COLOR);
            }
            let color = if i == selected { HIGHLIGHT } else { TEXT_COLOR };
            let key = if i < MAX_LETTERS { format!("{})", (b'a' + i as u8) as char) } else { "  ".to_string() };
            text(&key, tx, top, color);
            let label =
                |s: &str, c: Color| text(&clip_text(s, c_dmg - 12.0 - (tx + 30.0), TEXT_SIZE), tx + 30.0, top, c);
            let o = match entry {
                MenuRow::Shot(o) => o,
                MenuRow::Star { part, wait } => {
                    let ready = *wait == 0;
                    label(&format!("call a star ({part})"), if ready { color } else { DIM_TEXT });
                    let note = if ready {
                        "4-8, half next to it; lands in 2 turns".to_string()
                    } else {
                        format!("ready in {}", crate::game::turns_text(*wait))
                    };
                    text(&note, c_dmg, top, DIM_TEXT);
                    continue;
                }
                MenuRow::Other { label: what, note, ready, .. } => {
                    label(what, if *ready { color } else { DIM_TEXT });
                    text(note, c_dmg, top, if *ready { MULCH_COLOR } else { DIM_TEXT });
                    continue;
                }
            };
            label(&o.label, color);
            let (dmg, range) = shot_stats(game, o);
            text(&dmg, c_dmg, top, color);
            text(&range, c_range, top, DIM_TEXT);
            if let Some(a) = first_actor {
                match game.shot_chance(&o.attack, a.id) {
                    Ok(c) => text(&format!("{c:>3}% to hit"), c_hit, top, color),
                    Err(why) => text(&clip_text(&why, PANEL_W - (c_hit - l.x) - 10.0, 17.0), c_hit, top, DIM_TEXT),
                };
            }
        }
        if n > rows {
            let shown = format!("{}-{} of {} (wheel / Up / Down to see more)", self.scroll + 1, self.scroll + rows, n);
            text(&shown, tx + 30.0, l.rows_y + rows as f32 * ROW_H, DIM_TEXT);
        }
        draw_text(
            "a-s / click: choose    Up / Down, then Enter or T: the highlighted one    Esc: cancel",
            tx,
            base(l.help_y),
            17.0,
            DIM_TEXT,
        );
    }
}

/// Whether a key that fires was pressed; the digit that opened the screen
/// is one.
fn fire_pressed(digit: Option<u8>) -> bool {
    digit.is_some_and(|d| digit_pressed() == Some(d as usize - 1))
        || any_pressed(&[KeyCode::Enter, KeyCode::KpEnter, KeyCode::F, KeyCode::T])
}

/// The strip while choosing a star's tile.
fn draw_star_banner(game: &Game, lay: &Layout, at: (i32, i32), digit: Option<u8>) {
    let w = lay.map_area_w;
    draw_rectangle(0.0, 0.0, w, BANNER_H, Color::new(PANEL_BG.r, PANEL_BG.g, PANEL_BG.b, 0.92));
    draw_line(0.0, BANNER_H, w, BANNER_H, 1.0, PANEL_BORDER);
    let (text, color) = match game.star_refusal(at) {
        Some(why) => (format!("Call a star down here: {why}"), ENEMY_COLOR),
        None => ("Call a star down here: it lands in 2 turns and spares only you".to_string(), HIGHLIGHT),
    };
    draw_text(clip_text(&text, w - 16.0, TEXT_SIZE), 8.0, 20.0, TEXT_SIZE, color);
    let keys = digit.map_or(String::new(), |d| format!("{d} / "));
    let help = format!(
        "direction: move the mark    Tab: next enemy    {keys}Enter / F / T / click: call    Esc / right-click: cancel"
    );
    draw_text(clip_text(&help, w - 16.0, 17.0), 8.0, 42.0, 17.0, DIM_TEXT);
}

/// The strip across the top of the map while aiming: what, at whom, the
/// chance (or why not), and the keys.
fn draw_banner(game: &Game, lay: &Layout, o: &ShotOption, target: Option<u32>, digit: Option<u8>) {
    let w = lay.map_area_w;
    // A creature on the line may take the shot: one more line to say so.
    let warning = target.and_then(|t| in_the_way_text(&game.in_the_way(t)));
    let h = if warning.is_some() { BANNER_H + WARNING_H } else { BANNER_H };
    draw_rectangle(0.0, 0.0, w, h, Color::new(PANEL_BG.r, PANEL_BG.g, PANEL_BG.b, 0.92));
    draw_line(0.0, h, w, h, 1.0, PANEL_BORDER);
    let me = game.player().pos;
    let (dmg, range) = shot_stats(game, o);
    let mut x = 8.0;
    let mut seg = |s: &str, c: Color| {
        let s = clip_text(s, (w - x - 8.0).max(0.0), TEXT_SIZE);
        draw_text(&s, x, 20.0, TEXT_SIZE, c);
        x += measure_text(&s, None, TEXT_SIZE as u16, 1.0).width;
    };
    seg(&o.label, HIGHLIGHT);
    match target.and_then(|t| game.actor(t)) {
        Some(a) => {
            seg(&format!(" at the {} ({} away): ", a.name(), distance(me, a.pos)), TEXT_COLOR);
            match game.shot_chance(&o.attack, a.id) {
                Ok(c) => {
                    let r = c as f32 / 100.0;
                    let color = if r > 0.66 {
                        GOOD_COLOR
                    } else if r > 0.33 {
                        HIGHLIGHT
                    } else {
                        ENEMY_COLOR
                    };
                    seg(&format!("{c}% to hit"), color);
                }
                Err(why) => seg(&why, ENEMY_COLOR),
            }
        }
        None => seg(": no enemy in sight", DIM_TEXT),
    }
    seg(&format!("   {dmg}  {range}"), DIM_TEXT);
    let keys = digit.map_or(String::new(), |d| format!("{d} / "));
    let help =
        format!("Tab / direction: next target    {keys}Enter / F / T / click: fire    Esc / right-click: cancel");
    draw_text(clip_text(&help, w - 16.0, 17.0), 8.0, 42.0, 17.0, DIM_TEXT);
    if let Some(warning) = warning {
        draw_text(clip_text(&warning, w - 16.0, TEXT_SIZE), 8.0, BANNER_H + 12.0, TEXT_SIZE, ENEMY_COLOR);
    }
}

/// The aim screen's warning for creatures standing on the line to the
/// target: "Giant ant in the way: it may take the shot". None when the
/// line is clear.
fn in_the_way_text(names: &[&str]) -> Option<String> {
    let list = names.join(", ");
    if list.is_empty() {
        return None;
    }
    let who = if names.len() == 1 { "it" } else { "one of them" };
    Some(format!("{} in the way: {who} may take the shot", crate::game::capitalised(&list)))
}

/// Screen positions of the menu, shared by input and drawing.
struct MenuLayout {
    x: f32,
    y: f32,
    h: f32,
    rows_y: f32,
    help_y: f32,
}

impl MenuLayout {
    fn new(rows: usize) -> MenuLayout {
        // Title, column header, rows, a "more" line, help.
        let h = PAD + ROW_H * 2.0 + ROW_H + rows as f32 * ROW_H + ROW_H + ROW_H * 0.5 + ROW_H + PAD;
        let x = ((screen_width() - PANEL_W) / 2.0).floor();
        let y = ((screen_height() - h) / 2.0).floor().max(4.0);
        let rows_y = y + PAD + ROW_H * 3.0;
        let help_y = y + h - PAD - ROW_H;
        MenuLayout { x, y, h, rows_y, help_y }
    }

    fn row_hit(&self, row: usize) -> bool {
        mouse_in(self.x + 8.0, self.rows_y + row as f32 * ROW_H, PANEL_W - 16.0, ROW_H)
    }
}

#[cfg(test)]
mod tests {
    use super::*;

    #[test]
    fn a_mouse_at_rest_leaves_the_star_on_its_enemy() {
        let mut last = None;
        assert!(!mouse_moved(&mut last, Some((9, 9))), "where it lay when aiming began");
        assert!(!mouse_moved(&mut last, Some((9, 9))));
        assert!(mouse_moved(&mut last, Some((8, 9))));
        assert!(mouse_moved(&mut last, None), "off the map");
        assert!(mouse_moved(&mut last, Some((8, 9))));
    }

    #[test]
    fn targets_nearest_first_then_top_left() {
        let me = (10, 10);
        let found = [(1, (15, 10)), (2, (11, 11)), (3, (9, 9)), (4, (10, 7))];
        // 3 and 2 are both 1 away: the upper one (3) first.
        assert_eq!(targets_in_order(me, &found), vec![3, 2, 4, 1]);
        assert!(targets_in_order(me, &[]).is_empty());
    }

    #[test]
    fn cycling_wraps_both_ways() {
        let order = [3, 2, 4];
        assert_eq!(cycle_target(&order, Some(3), 1), Some(2));
        assert_eq!(cycle_target(&order, Some(4), 1), Some(3));
        assert_eq!(cycle_target(&order, Some(3), -1), Some(4));
        // A target that left view, or none yet: start at the nearest.
        assert_eq!(cycle_target(&order, Some(99), 1), Some(3));
        assert_eq!(cycle_target(&order, None, -1), Some(3));
        assert_eq!(cycle_target(&[], Some(3), 1), None);
    }

    #[test]
    fn direction_picks_the_enemy_that_way() {
        let from = (10, 10);
        let found = [(1, (14, 10)), (2, (10, 4)), (3, (12, 13)), (4, (6, 10))];
        assert_eq!(target_toward(from, (1, 0), &found), Some(1));
        assert_eq!(target_toward(from, (-1, 0), &found), Some(4));
        assert_eq!(target_toward(from, (0, -1), &found), Some(2));
        assert_eq!(target_toward(from, (1, 1), &found), Some(3));
        // Nothing up and to the left.
        assert_eq!(target_toward(from, (-1, -1), &[(1, (14, 10)), (3, (12, 13))]), None);
        // Nearer but off to the side loses to farther and in line.
        assert_eq!(target_toward(from, (1, 0), &[(1, (11, 13)), (2, (14, 10))]), Some(2));
    }

    #[test]
    fn in_the_way_warning_names_the_blockers() {
        assert_eq!(in_the_way_text(&[]), None);
        assert_eq!(in_the_way_text(&["giant ant"]).as_deref(), Some("Giant ant in the way: it may take the shot"));
        assert_eq!(
            in_the_way_text(&["giant ant", "wolf"]).as_deref(),
            Some("Giant ant, wolf in the way: one of them may take the shot")
        );
    }

    #[test]
    fn line_runs_from_next_tile_to_target() {
        assert_eq!(line_tiles((0, 0), (3, 0)), vec![(1, 0), (2, 0), (3, 0)]);
        assert_eq!(line_tiles((2, 2), (0, 0)), vec![(1, 1), (0, 0)]);
        assert!(line_tiles((5, 5), (5, 5)).is_empty());
        let l = line_tiles((0, 0), (4, 2));
        assert_eq!(l.last(), Some(&(4, 2)));
        assert_eq!(l.len(), 4);
    }

    #[test]
    fn the_menu_ends_with_reload_and_make_ammo() {
        use crate::items::{Gear, ARROWS, CROSSBOW};
        let mut g = crate::test_util::human_game(1);
        g.gear.clear();
        g.consumables.clear();
        assert!(!menu_rows(&g).iter().any(|r| r.shot().is_none()), "nothing to load or make ammo for");

        let bow = Gear::new(g.ids().next(), &CROSSBOW);
        let id = bow.id;
        let hand = g.player().body.hands()[0];
        g.actors[0].body.hold(hand, bow).unwrap();
        let others = |g: &Game| {
            let rows = menu_rows(g);
            let first = rows.iter().position(|r| r.shot().is_none()).unwrap();
            assert!(rows[first..].iter().all(|r| r.shot().is_none()), "after every shot");
            rows.into_iter().skip(first).collect::<Vec<_>>()
        };
        g.mulch = 0;
        let rows = others(&g);
        assert!(
            matches!(&rows[..], [MenuRow::Other { action: Action::MakeAmmo { launcher }, ready: false, .. }] if *launcher == id)
        );
        g.mulch = 1000;
        g.actors[0].body.grips[0].gear.reloading = true;
        let rows = others(&g);
        assert!(rows[0].is_reload() && matches!(&rows[1], MenuRow::Other { ready: true, .. }));

        // After a crossbow shot the menu opens on Reload, not on something
        // to throw; after a throw it doesn't.
        let arrows = Gear::new(g.ids().next(), &ARROWS);
        g.gear.push(arrows);
        let rows = menu_rows(&g);
        assert!(rows[first_row(&rows, Some(Shot::Fire(id)))].is_reload());
        assert_eq!(first_row(&rows, None), 0);
    }
}
