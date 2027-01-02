//! The attack menu (F, or right-click an adjacent creature): choose which of
//! your attacks to use and, optionally, which of its parts to aim at.

use macroquad::prelude::*;

use super::scale::{draw_text, measure_text, screen_height, screen_width};

use super::*;
use crate::body::{BodyRow, Category, DamageType, PartId};
use crate::game::{blunt_spillover, Action, Actor, AttackPreview, Game};
use crate::input::{is_key_pressed, is_mouse_button_pressed};

const PANEL_W: f32 = 860.0;
const ROW_H: f32 = 22.0;
const TEXT_SIZE: f32 = 20.0;
const PAD: f32 = 18.0;
/// Most attacks listed (numbered 1..9).
const MAX_ATTACKS: usize = 9;
/// Colour for enemy parts that carry an attack: severing them disarms it.
const WARN_COLOR: Color = Color::new(1.0, 0.6, 0.25, 1.0);

pub struct AttackMenu {
    pub target: u32,
    /// Chosen attack, as an index into the player's attacks; `None` until the first frame picks the best one.
    selected: Option<usize>,
}

/// One row of the "With" list: attacks that are the same in every way (the
/// punches of two like hands), as indices into the attacker's attacks. Two
/// weapons never share a row: they can differ in ways the row doesn't show.
struct AttackRow {
    attacks: Vec<usize>,
    /// Average damage a swing at the target, counting the misses.
    value: f32,
}

/// The attacks in rows, the best against `target` first.
fn attack_rows(game: &Game, target: &Actor, previews: &[AttackPreview]) -> Vec<AttackRow> {
    let me = game.player();
    let values = game.preview_values(me, target, previews);
    // What grows on a part can lend its attack an effect.
    let extras = |p: &AttackPreview| -> Vec<&str> {
        let grown = me.body.children(p.attack.source).into_iter().filter_map(|id| me.body.part(id));
        grown.filter(|c| c.category() == Category::Extra).map(|c| c.name()).collect()
    };
    let like = |a: &AttackPreview, b: &AttackPreview| {
        let what = |p: &AttackPreview| {
            (
                p.chance,
                p.attack.accuracy,
                p.attack.size,
                p.attack.damage,
                p.attack.damage_type,
                p.attack.range.is_some(),
                game.strike_element(me, &p.attack),
            )
        };
        a.attack.weapon.is_none()
            && b.attack.weapon.is_none()
            && extras(a) == extras(b)
            && a.attack.verb == b.attack.verb
            && a.attack.source_name == b.attack.source_name
            && what(a) == what(b)
    };
    let mut rows: Vec<AttackRow> = Vec::new();
    for (i, p) in previews.iter().enumerate() {
        let value = values[i] / 100.0;
        match rows.iter_mut().find(|r| r.value == value && like(&previews[r.attacks[0]], p)) {
            Some(r) => r.attacks.push(i),
            None => rows.push(AttackRow { attacks: vec![i], value }),
        }
    }
    rows.sort_by(|a, b| b.value.total_cmp(&a.value));
    rows.truncate(MAX_ATTACKS);
    rows
}

/// Whether this part is the last head the creature has, and dies without.
fn last_head(target: &Actor, id: PartId) -> bool {
    if target.body.core.is_some() {
        return false;
    }
    let is_head = |p: &crate::body::Part| p.category() == Category::Head;
    target.body.part(id).is_some_and(is_head) && target.body.parts.iter().filter(|p| is_head(p)).count() == 1
}

/// One aimable enemy part, as shown in the "Aim at" list.
struct PartRow {
    id: PartId,
    depth: usize,
}

/// Screen positions shared by `update` (for clicks) and `draw`.
struct Layout {
    x: f32,
    y: f32,
    h: f32,
    /// Top of the first attack row.
    attacks_y: f32,
    /// Top of the "Anywhere" row.
    anywhere_y: f32,
    /// Top of the first part row.
    parts_y: f32,
    /// How many part rows fit.
    parts_shown: usize,
    /// Whether some parts were cut.
    parts_cut: bool,
    help_y: f32,
}

impl Layout {
    fn new(n_attacks: usize, n_parts: usize) -> Layout {
        let max_h = screen_height() - 24.0;
        let n_attacks = n_attacks.clamp(1, MAX_ATTACKS) as f32;
        // Title + gap, "With" header, attacks, half gap, "Aim at" header, Anywhere.
        let fixed = PAD + ROW_H * 2.0 + ROW_H + n_attacks * ROW_H + ROW_H * 0.5 + ROW_H + ROW_H;
        // Below the parts: half gap, room for a "more" line, the note, the
        // help line, padding.
        let tail = ROW_H * 0.5 + ROW_H * 3.0 + PAD;
        let room = ((max_h - fixed - tail) / ROW_H).floor().max(0.0) as usize;
        let parts_shown = n_parts.min(room).min(26);
        let parts_cut = parts_shown < n_parts;
        let more = if parts_cut { ROW_H } else { 0.0 };
        let h = fixed + parts_shown as f32 * ROW_H + more + ROW_H * 0.5 + ROW_H * 2.0 + PAD;
        let x = ((screen_width() - PANEL_W) / 2.0).floor().max(0.0);
        let y = ((screen_height() - h) / 2.0).floor().max(4.0);
        let attacks_y = y + PAD + ROW_H * 2.0 + ROW_H;
        let anywhere_y = attacks_y + n_attacks * ROW_H + ROW_H * 0.5 + ROW_H;
        let parts_y = anywhere_y + ROW_H;
        let help_y = y + h - PAD - ROW_H;
        Layout { x, y, h, attacks_y, anywhere_y, parts_y, parts_shown, parts_cut, help_y }
    }

    fn row_hit(&self, top: f32) -> bool {
        mouse_in(self.x + 8.0, top, PANEL_W - 16.0, ROW_H)
    }
}

fn aimable_parts(game: &Game, target: &Actor) -> Vec<PartRow> {
    target
        .body
        .rows()
        .into_iter()
        .filter_map(|r| match r {
            // A head pulled in by a retracting neck can't be aimed at.
            BodyRow::Part { id, .. } if target.head_retracted(id) => None,
            // Inside a worm (creature batch 2), only its segment.
            BodyRow::Part { id, .. } if !game.may_aim_at(target.id, id) => None,
            BodyRow::Part { id, depth } => Some(PartRow { id, depth }),
            BodyRow::EmptySlot { .. } => None,
        })
        .collect()
}

impl AttackMenu {
    pub fn new(target: u32) -> AttackMenu {
        AttackMenu { target, selected: None }
    }

    /// The selected attack's index, defaulting to the best one.
    fn selection(&self, game: &Game, target: &Actor, rows: &[AttackRow], previews: &[AttackPreview]) -> Option<usize> {
        // Two tiles off (a reach weapon): the best attack that reaches.
        let reach = || {
            let d = game.actors.iter().position(|a| a.id == target.id)?;
            let values = game.preview_values(game.player(), target, previews);
            game.attacks_reaching(0, d).into_iter().max_by(|a, b| values[*a].total_cmp(&values[*b]))
        };
        let far = crate::map::distance(game.player().pos, target.pos) == 2;
        let listed = |i: &usize| rows.iter().any(|r| r.attacks.contains(i));
        let first = rows.first()?.attacks[0];
        Some(self.selected.or_else(|| if far { reach() } else { None }).filter(listed).unwrap_or(first))
    }

    /// Where the selection is (`ui::spot`).
    pub fn spot(&self) -> Option<String> {
        self.selected.map(spot)
    }

    pub fn update(&mut self, game: &Game) -> ScreenResult {
        if is_key_pressed(KeyCode::Escape) {
            return ScreenResult::Close;
        }
        let Some(target) = game.actor(self.target) else { return ScreenResult::Close };
        let previews = game.attack_previews(game.player(), target);
        let rows = attack_rows(game, target, &previews);
        let Some(mut sel) = self.selection(game, target, &rows, &previews) else { return ScreenResult::Stay };
        let n = rows.len();
        let parts = aimable_parts(game, target);
        let layout = Layout::new(n, parts.len());
        let click = is_mouse_button_pressed(MouseButton::Left);

        // Choose the attack.
        let at = rows.iter().position(|r| r.attacks.contains(&sel)).unwrap_or(0);
        if let Some(d) = digit_pressed().filter(|d| *d < n) {
            sel = rows[d].attacks[0];
        }
        if is_key_pressed(KeyCode::Up) {
            sel = rows[(at + n - 1) % n].attacks[0];
        }
        if is_key_pressed(KeyCode::Down) {
            sel = rows[(at + 1) % n].attacks[0];
        }
        if click {
            if let Some(i) = (0..n).find(|&i| layout.row_hit(layout.attacks_y + i as f32 * ROW_H)) {
                sel = rows[i].attacks[0];
            }
        }
        self.selected = Some(sel);

        // Choose where to aim; this commits the attack.
        let attack = |aim: Option<PartId>| ScreenResult::Act(Action::Attack { target: self.target, attack: sel, aim });
        if any_pressed(&[KeyCode::Space, KeyCode::Enter, KeyCode::KpEnter]) {
            return attack(None);
        }
        if let Some(i) = letter_pressed() {
            if i < layout.parts_shown {
                return attack(Some(parts[i].id));
            }
        }
        if click {
            if layout.row_hit(layout.anywhere_y) {
                return attack(None);
            }
            if let Some(i) = (0..layout.parts_shown).find(|&i| layout.row_hit(layout.parts_y + i as f32 * ROW_H)) {
                return attack(Some(parts[i].id));
            }
        }
        ScreenResult::Stay
    }

    pub fn draw(&self, game: &Game) {
        let Some(target) = game.actor(self.target) else { return };
        let me = game.player();
        let previews = game.attack_previews(me, target);
        let title = format!("Attack the {}", target.name());

        if previews.is_empty() {
            let (w, h) = (520.0, 130.0);
            let x = ((screen_width() - w) / 2.0).floor();
            let y = ((screen_height() - h) / 2.0).floor();
            panel(x, y, w, h);
            draw_text(&title, x + PAD, y + PAD + 18.0, 24.0, HIGHLIGHT);
            draw_text("You have nothing to attack with.", x + PAD, y + PAD + 54.0, TEXT_SIZE, ENEMY_COLOR);
            draw_text("Esc: close", x + PAD, y + h - PAD, TEXT_SIZE, DIM_TEXT);
            return;
        }

        let rows = attack_rows(game, target, &previews);
        let sel = self.selection(game, target, &rows, &previews).unwrap_or(0);
        let parts = aimable_parts(game, target);
        let l = Layout::new(rows.len(), parts.len());
        let x = l.x;
        let tx = x + PAD;
        let base = |top: f32| top + ROW_H * 0.75;
        let text = |s: &str, x: f32, top: f32, color: Color| draw_text(s, x, base(top), TEXT_SIZE, color);
        // Column positions: of the attacks, then of the parts.
        let (c_dmg, c_type, c_hit, c_avg) = (x + 370.0, x + 460.0, x + 575.0, x + 690.0);
        let (c_hp, c_size, c_armor, c_part_hit, c_extra) = (x + 320.0, x + 400.0, x + 465.0, x + 540.0, x + 655.0);
        panel(x, l.y, PANEL_W, l.h);

        draw_text(&title, tx, l.y + PAD + 18.0, 24.0, HIGHLIGHT);

        // ---- With ----
        text("With:", tx, l.attacks_y - ROW_H, DIM_TEXT);
        for (i, row) in rows.iter().enumerate() {
            let p = &previews[row.attacks[0]];
            let top = l.attacks_y + i as f32 * ROW_H;
            let chosen = row.attacks.contains(&sel);
            if chosen {
                draw_rectangle(x + 8.0, top, PANEL_W - 16.0, ROW_H, SELECT_BG);
            } else if l.row_hit(top) {
                draw_rectangle(x + 8.0, top, PANEL_W - 16.0, ROW_H, HOVER_COLOR);
            }
            let color = if chosen { HIGHLIGHT } else { TEXT_COLOR };
            let a = &p.attack;
            let as_read = |text: &str| me.body.attack_text(a, text);
            text(&format!("{})", i + 1), tx, top, color);
            let count = if row.attacks.len() > 1 { format!(" x{}", row.attacks.len()) } else { String::new() };
            let room = c_dmg - 12.0 - (tx + 36.0) - measure_text(&count, None, TEXT_SIZE as u16, 1.0).width;
            let label = fit(&format!("{} with {}", as_read(a.verb), a.source_name), room);
            text(&format!("{label}{count}"), tx + 36.0, top, color);
            text(&format!("{} dmg", as_read(&format!("{}-{}", a.damage.0, a.damage.1))), c_dmg, top, color);
            let kind = super::element_ui::attack_kind_text(a.damage_type, game.strike_element(me, a));
            text(&fit(&as_read(&kind), c_hit - c_type - 8.0), c_type, top, color);
            text(&format!("{:>3}% to hit", p.chance), c_hit, top, color);
            text(&format!("about {} a swing", as_read(&format!("{:.1}", row.value))), c_avg, top, color);
        }

        // ---- Aim at ----
        let attack = &previews[sel].attack;
        text("Aim at:", tx, l.anywhere_y - ROW_H, DIM_TEXT);
        if l.row_hit(l.anywhere_y) {
            draw_rectangle(x + 8.0, l.anywhere_y, PANEL_W - 16.0, ROW_H, HOVER_COLOR);
        }
        text("Anywhere (Space / Enter)", tx + 36.0, l.anywhere_y, TEXT_COLOR);
        text(&format!("{:>3}% to hit", previews[sel].chance), c_part_hit, l.anywhere_y, TEXT_COLOR);

        for (i, row) in parts.iter().take(l.parts_shown).enumerate() {
            let Some(part) = target.body.part(row.id) else { continue };
            let top = l.parts_y + i as f32 * ROW_H;
            if l.row_hit(top) {
                draw_rectangle(x + 8.0, top, PANEL_W - 16.0, ROW_H, HOVER_COLOR);
            }
            let last_head = last_head(target, row.id);
            let color = match (last_head, part.is_readable() && part.def.attack.is_some()) {
                (true, _) => ENEMY_COLOR,
                (_, true) => WARN_COLOR,
                _ => TEXT_COLOR,
            };
            let letter = (b'a' + i as u8) as char;
            text(&format!("{letter})"), tx, top, color);
            let attached = target.body.children(row.id).len();
            let mut name = part.name().to_string();
            if last_head {
                name.push_str(", its last head");
            } else if part.is_readable() && target.body.is_core(row.id) {
                name.push_str(", its core");
            } else if attached > 0 {
                name.push_str(&format!(" (+{attached} attached)"));
            }
            let nx = tx + 36.0 + row.depth.min(6) as f32 * 16.0;
            // The letter and HP keep the warning colour.
            text(&fit(&name, c_hp - 12.0 - nx), nx, top, part_color(part, color));
            text(&format!("{}/{} hp", part.hp, part.max_hp()), c_hp, top, color);
            text(&format!("size {}", part.def.size), c_size, top, DIM_TEXT);
            if part.is_readable() && part.def.armored {
                text("armored", c_armor, top, DIM_TEXT);
            }
            let chance = game.chance(me, attack, target, Some(row.id));
            text(&format!("{chance:>3}% to hit"), c_part_hit, top, color);
            // What the damage type adds against this part.
            let extra = match attack.damage_type {
                DamageType::Sharp => {
                    let s = game.sever_chance(0, attack, &target.body, row.id);
                    (s > 0.0).then(|| format!("{s:.1}% sever"))
                }
                DamageType::Blunt => target.body.parent(row.id).map(|p| {
                    format!("+{} to {}", blunt_spillover(attack.damage.1), short_part_name(p.name(), target.name()))
                }),
                DamageType::Elemental => None,
            };
            if let Some(e) = extra {
                text(&fit(&e, PANEL_W - (c_extra - x) - 8.0), c_extra, top, DIM_TEXT);
            }
        }
        if l.parts_cut {
            let more = parts.len() - l.parts_shown;
            text(&format!("... and {more} more parts"), tx + 36.0, l.parts_y + l.parts_shown as f32 * ROW_H, DIM_TEXT);
        }

        let mut notes = vec![match attack.damage_type {
            DamageType::Blunt => "Blunt hits also do 10% to the part behind.",
            DamageType::Sharp => "Sharp hits may sever a hurt part.",
            DamageType::Elemental => "",
        }];
        if parts.iter().any(|p| last_head(target, p.id)) {
            notes.push("Losing its last head kills it.");
        }
        notes.push("Orange letter: that part carries an attack.");
        draw_text(notes.join("  ").trim_start(), tx, base(l.help_y - ROW_H), 17.0, DIM_TEXT);
        draw_text(
            "1-9 / Up / Down: choose attack    a-z / click: aim at a part    Space: anywhere    Esc: cancel",
            tx,
            base(l.help_y),
            17.0,
            DIM_TEXT,
        );
    }
}

/// Cut `text` with "..." so it is at most `width` pixels wide.
fn fit(text: &str, width: f32) -> String {
    let w = |s: &str| measure_text(s, None, TEXT_SIZE as u16, 1.0).width;
    if w(text) <= width {
        return text.to_string();
    }
    let mut s = text.to_string();
    while !s.is_empty() && w(&format!("{s}...")) > width {
        s.pop();
    }
    format!("{s}...")
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::game::Species;
    use crate::test_util::{bare_arena, spawn};

    #[test]
    fn like_attacks_share_a_row_and_the_best_comes_first() {
        let mut g = bare_arena(1, (3, 4));
        let i = spawn(&mut g, Species::Ape, (4, 4));
        let target = &g.actors[i];
        let previews = g.attack_previews(g.player(), target);
        let rows = attack_rows(&g, target, &previews);
        // Every attack is on one row, two like hands on the same one.
        let mut all: Vec<usize> = rows.iter().flat_map(|r| r.attacks.clone()).collect();
        all.sort_unstable();
        assert_eq!(all, (0..previews.len()).collect::<Vec<_>>());
        assert!(rows.iter().any(|r| r.attacks.len() == 2 && previews[r.attacks[0]].attack.source_name == "human hand"));
        assert!(rows.windows(2).all(|w| w[0].value >= w[1].value));
        // The menu opens on the best attack.
        let sel = AttackMenu::new(target.id).selection(&g, target, &rows, &previews).unwrap();
        let values = g.preview_values(g.player(), target, &previews);
        assert_eq!(values[sel], values[g.best_attack(g.player(), target).unwrap()]);
        // An average swing does no more than the most the attack can do.
        assert!(rows.iter().all(|r| r.value <= previews[r.attacks[0]].attack.damage.1 as f32 * 2.0));
        let heads: Vec<PartId> = target.body.parts.iter().filter(|p| last_head(target, p.id)).map(|p| p.id).collect();
        assert_eq!(heads.len(), 1);
    }

    #[test]
    fn two_like_weapons_keep_a_row_each() {
        use crate::game::GearSource;
        use crate::items::{Gear, KNIFE};
        let mut g = crate::test_util::gearless_arena(1, (3, 4));
        for hand in crate::test_util::all_of(&g.player().body, &crate::body::HUMAN_HAND) {
            let knife = Gear::new(g.ids().next(), &KNIFE);
            let pos = g.player().pos;
            g.floor_gear.push((pos, knife));
            assert!(g.player_act(Action::Equip { source: GearSource::Floor(0), on: hand }));
        }
        let i = spawn(&mut g, Species::Ape, (4, 4));
        let previews = g.attack_previews(g.player(), &g.actors[i]);
        let rows = attack_rows(&g, &g.actors[i], &previews);
        let knives = rows.iter().filter(|r| previews[r.attacks[0]].attack.weapon.is_some());
        assert_eq!(knives.map(|r| r.attacks.len()).collect::<Vec<_>>(), [1, 1]);
    }
}
