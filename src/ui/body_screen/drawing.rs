//! Drawing the body screen.

use super::super::world::ALLY_COLOR;
use super::*;
use crate::game::ship::Keepsake;

/// What the sections of the body screen share for one frame.
struct Shown<'a> {
    game: &'a Game,
    body: &'a Body,
    tree: Vec<TreeRow>,
    /// The selected row of `tree`.
    selected: usize,
    loose: Vec<Loose<'a>>,
    focused: Option<(usize, Loose<'a>)>,
    /// Parts drawn green: where the focused thing can go.
    targets: Option<Vec<PartId>>,
}

impl Shown<'_> {
    /// The selected row.
    fn row(&self) -> Option<&BodyRow> {
        self.tree.get(self.selected).map(|r| &r.row)
    }
}

impl BodyScreen {
    pub fn draw(&self, game: &Game, lay: &Layout) {
        draw_rectangle(0.0, 0.0, screen_width(), screen_height(), BLACK);
        panel(0.0, 0.0, screen_width(), screen_height());
        let shown = self.shown(game);
        self.draw_left(&shown);
        draw_line(RIGHT_X - 10.0, 14.0, RIGHT_X - 10.0, stats_top() - 6.0, 1.0, PANEL_BORDER);
        self.draw_hints(&shown);
        self.draw_loose_list(&shown);
        self.draw_stats(&shown);
        self.draw_bottom(&shown);
        super::super::tutorial_box::draw(game, lay);
        self.draw_popups(game);
    }

    /// Work out what every section of the screen draws from.
    fn shown<'a>(&self, game: &'a Game) -> Shown<'a> {
        let body = &game.player().body;
        let tree = self.tree(game);
        let selected = self.selected.min(tree.len().saturating_sub(1));
        let loose = loose_things(game);
        let focused = self.focus.find(&loose);
        // An organ waiting for a part highlights every part it can go on.
        let targets = if self.picking {
            Some(body.parts.iter().map(|p| p.id).collect())
        } else {
            focused_targets(game, focused).map(|(_, t)| t)
        };
        Shown { game, body, tree, selected, loose, focused, targets }
    }

    /// Left: your body, as a list or a picture.
    fn draw_left(&self, s: &Shown) {
        let &Shown { game, body, ref tree, selected, ref targets, .. } = s;
        let picture = self.picture(game);
        if let Some((pic, rows)) = &picture {
            let green: Vec<usize> = (0..rows.len())
                .filter(|&i| rows[i].part_id().is_some_and(|id| targets.iter().flatten().any(|t| *t == id)))
                .collect();
            let picked = Picked {
                row: selected,
                gear: row_part(tree, selected).map_or(0, |id| self.gear_pick(id)),
                targets: &green,
            };
            slot_view::draw(body, rows, self.view, pic, self.pan(pic), &picked);
            text_at(&slot_view::caption(body, rows, self.view), LEFT_X, LIST_TOP - 8.0, DIM_TEXT);
        }
        let x = slot_view::draw_tabs(self.view) + 16.0;
        // Up to the list's "^ more".
        let end = LEFT_X + LEFT_W - 78.0;
        if let Some(hint) = heal_all_hint(game) {
            let color =
                if game.heal_all_parts().is_empty() { DIM_TEXT } else { afford_color(game, game.heal_all_cost_now()) };
            text_at(&clip_text(&hint, end - x, TEXT_SIZE), x, 30.0, color);
        } else {
            text_at(&format!("({} parts)", body.parts.len()), x, 30.0, DIM_TEXT);
        }
        if picture.is_none() {
            draw_body_list(body, tree, selected, targets.as_deref(), true);
        }
    }

    /// Right, top: the headings and what a click or letter would do.
    fn draw_hints(&self, s: &Shown) {
        let &Shown { game, body, ref tree, selected, ref loose, focused, ref targets } = s;
        let sel_row = s.row();
        text_at("Loose parts, gear, potions, organs", RIGHT_X, 30.0, HIGHLIGHT);
        let mulch = format!("Mulch {}", game.mulch);
        text_at(&mulch, RIGHT_X + right_w() - text_width(&mulch), 30.0, MULCH_COLOR);
        let (hint, detail) = match sel_row {
            Some(BodyRow::EmptySlot { .. }) => {
                (format!("Graft into this slot: {}", turns(ATTACH_COST)), "Press a part's letter, or click it twice.")
            }
            Some(row @ BodyRow::Part { .. }) => {
                let detail = if is_limb_row(game, row) {
                    "Letter / 2nd click compares, then swaps. T flips (free)."
                } else {
                    "Press a part's letter, or click it twice, to compare."
                };
                (format!("Swap this part out: {}", turns(crate::game::swap_cost(body))), detail)
            }
            None => (String::new(), ""),
        };
        let sel_part = row_part(tree, selected);
        let (hint, detail) = match (focused, targets) {
            (Some((_, Loose::Gear { gear, .. })), Some(targets)) => {
                let detail = if targets.is_empty() {
                    "Nothing on your body can take it now."
                } else if sel_part.is_some_and(|s| targets.contains(&s)) {
                    "Click it again (or its letter) to equip here, or click a green part."
                } else {
                    "Click a part highlighted green to equip it there."
                };
                (format!("Equip {}: {}", gear.label(), turns(EQUIP_COST)), detail)
            }
            (Some((_, l @ Loose::Consumable { c, .. })), _) => {
                let verb = if self.picking { "Use it on which part?" } else { "Use" };
                // Using one costs `USE_COST`, one turn.
                (format!("{verb} {}: {}", l.name(&game.lore), turns(TURN)), consumable_ui::use_hint(c, self.picking))
            }
            (Some((_, Loose::Keepsake(k))), _) => (String::new(), k.use_hint()),
            (Some(_), _) => (hint, "Click it again (or press its letter) to graft / compare."),
            (None, _) => (hint, detail),
        };
        // The hint lines above the list, by row.
        let hint_y = |row: f32| LIST_TOP - 8.0 + row * ROW_H;
        text_at(&clip_text(&hint, right_w(), TEXT_SIZE), RIGHT_X, hint_y(0.0), TEXT_COLOR);
        text_at(&clip_text(detail, right_w(), TEXT_SIZE), RIGHT_X, hint_y(1.0), DIM_TEXT);
        if let Some(part) = sel_part.and_then(|id| body.part(id)) {
            draw_acceptance(body, part, hint_y(2.0));
        }
        if loose.iter().any(|l| matches!(l, Loose::Part { .. })) {
            let spare = format!("Shift+letter / right-click: mulch a spare part ({})", turns(MULCH_PART_COST));
            text_at(&clip_text(&spare, right_w(), TEXT_SIZE), RIGHT_X, hint_y(3.0), DIM_TEXT);
        }
    }

    /// Right: the loose parts, gear and consumables.
    fn draw_loose_list(&self, s: &Shown) {
        let &Shown { game, ref loose, focused, .. } = s;
        let lines = right_lines(game, loose);
        let visible = right_rows();
        let top = clamp_scroll(self.right_top, lines.len(), visible);
        let overflow = lines.len() > visible;
        // Text stops short of the scrollbar, when there is one.
        let text_right = RIGHT_X + right_w() - if overflow { SCROLLBAR_W + 6.0 } else { 0.0 };
        let clip_at = |text: &str, x: f32, base: f32, color: Color| {
            text_at(&clip_text(text, text_right - x, TEXT_SIZE), x, base, color);
        };
        for (n, line) in lines.iter().enumerate().skip(top).take(visible) {
            let y = RIGHT_ITEMS_TOP + (n - top) as f32 * ROW_H;
            let base = y + ROW_H * 0.75;
            match line {
                RightLine::Heading(h) => {
                    text_at(h, RIGHT_X, base, DIM_TEXT);
                }
                RightLine::Empty(t) => clip_at(t, RIGHT_X + COL_R_NAME, base, DIM_TEXT),
                RightLine::Item(i) => {
                    let item = loose[*i];
                    let letter = index_to_letter(*i);
                    if focused.is_some_and(|(_, f)| f.key() == item.key()) {
                        draw_rectangle(RIGHT_X - 4.0, y, right_w() + 4.0, ROW_H, SELECT_BG);
                    } else if letter.is_some() && mouse_in(RIGHT_X, y, right_w(), ROW_H) {
                        draw_rectangle(RIGHT_X - 4.0, y, right_w() + 4.0, ROW_H, HOVER_COLOR);
                    }
                    if let Some(c) = letter {
                        text_at(&format!("{c})"), RIGHT_X + 8.0, base, HIGHLIGHT);
                    }
                    let name_w = (COL_R_MULCH - COL_R_NAME - 8.0).min(text_right - RIGHT_X - COL_R_NAME);
                    draw_loose_item(game, item, base, name_w, text_right);
                }
            }
        }
        if overflow {
            // Scrollbar along the list's right edge.
            let track_x = RIGHT_X + right_w() - SCROLLBAR_W;
            let track_h = visible as f32 * ROW_H;
            let (off, len) = scrollbar_thumb(top, lines.len(), visible, track_h);
            draw_rectangle(track_x, RIGHT_ITEMS_TOP, SCROLLBAR_W, track_h, Color::new(1.0, 1.0, 1.0, 0.08));
            draw_rectangle(track_x, RIGHT_ITEMS_TOP + off, SCROLLBAR_W, len, PANEL_BORDER);
        }
    }

    /// Right, bottom: stats of the focused or selected part.
    fn draw_stats(&self, s: &Shown) {
        let &Shown { game, body, focused, ref targets, .. } = s;
        let sel_row = s.row();
        draw_line(
            RIGHT_X - 4.0,
            part_stats_top() + 2.0,
            RIGHT_X + right_w(),
            part_stats_top() + 2.0,
            1.0,
            PANEL_BORDER,
        );
        let stats_y = part_stats_top() + 4.0;
        match (focused, sel_row) {
            (Some((_, Loose::Part { part, .. })), _) => {
                let lines = with_ability_tags(
                    part_stats_lines(part, &Game::player_part_stats(part, part.stats()), None),
                    game.part_ability_text(part, true),
                );
                draw_lines(&lines, stats_y, PART_STATS_ROWS);
            }
            (Some((_, Loose::Gear { gear, .. })), _) => {
                let names: Vec<&str> =
                    targets.iter().flatten().filter_map(|id| body.part(*id)).map(|p| p.name()).collect();
                draw_lines(&gear_stats_lines(gear, &names), stats_y, PART_STATS_ROWS);
            }
            (Some((_, Loose::Consumable { c, .. })), _) => {
                // One plain description line before use (handoff section 8).
                let lines: Vec<Line> = vec![
                    vec![chunk(game.lore.name(c), consumable_ui::consumable_color(game, c))],
                    game.lore.describe(c).split_inclusive(' ').map(|w| chunk(w, TEXT_COLOR)).collect(),
                ];
                draw_lines(&lines, stats_y, PART_STATS_ROWS);
            }
            (Some((_, Loose::Keepsake(k))), _) => {
                let lines: Vec<Line> = vec![k.text().split_inclusive(' ').map(|w| chunk(w, TEXT_COLOR)).collect()];
                draw_lines(&lines, stats_y, PART_STATS_ROWS);
            }
            // Item generation: a digit picked one of the part's gear: its
            // stats and affixes show instead of the part's.
            (None, Some(BodyRow::Part { id, .. }))
                if self.gear_pick.is_some_and(|(p, _)| p == *id)
                    && picked_gear(body, *id, self.gear_pick(*id)).is_some() =>
            {
                if let Some(g) = picked_gear(body, *id, self.gear_pick(*id)) {
                    draw_lines(&gear_stats_lines(g, &[]), stats_y, PART_STATS_ROWS);
                }
            }
            (None, Some(BodyRow::Part { id, .. })) => {
                if let Some(part) = body.part(*id) {
                    let lines =
                        part_stats_lines(part, &Game::player_part_stats(part, body.part_stats(*id)), Some(body));
                    draw_lines(
                        &with_ability_tags(lines, game.part_ability_text(part, false)),
                        stats_y,
                        PART_STATS_ROWS,
                    );
                }
            }
            (None, Some(BodyRow::EmptySlot { holder, slot, .. })) => {
                text_at(&body.empty_slot_label(*holder, *slot), RIGHT_X, stats_y + ROW_H * 0.75, TEXT_COLOR);
                text_at("Click a loose part or gear to see its stats.", RIGHT_X, stats_y + ROW_H * 1.75, DIM_TEXT);
            }
            (None, None) => {}
        }
    }

    /// Bottom: the body's stats, the latest message and the selected row's keys.
    fn draw_bottom(&self, s: &Shown) {
        let &Shown { game, body, ref tree, selected, ref loose, focused, .. } = s;
        let sel_row = s.row();
        let sel_part = row_part(tree, selected);
        // Vision after blinding (review 3), as the game uses it.
        draw_body_summary(
            body,
            body.speed(),
            game.actor_vision(game.player()),
            Some((game.carried(), game.capacity())),
        );

        // Latest message, since the log is hidden behind this screen. It
        // sits just above the controls.
        let keys_top = screen_height() - 10.0 - (SELECTION_ROWS as f32 + 0.75) * ROW_H;
        if let Some(msg) = game.log.last().filter(|_| shows(Show::BodyMessage)) {
            text_at(
                &clip_text(msg, screen_width() - 2.0 * MARGIN, TEXT_SIZE),
                LEFT_X,
                keys_top - ROW_H * 0.25,
                DIM_TEXT,
            );
        }
        let width = screen_width() - 2.0 * MARGIN;
        if let Some(row) = sel_row {
            let pick = sel_part.map_or(0, |id| self.gear_pick(id));
            let mut line = vec![selection_name(body, row)];
            let keys = if self.picking {
                vec![Key::new("Enter", "use the organ on this part")]
            } else {
                selection_keys(game, row, loose, focused.map(|(_, l)| l), pick)
            };
            line.extend(keys.iter().map(|k| k.chunk(game.mulch)));
            draw_lines_at(&[line], LEFT_X, keys_top, width, SELECTION_ROWS);
        }
        self.draw_general_keys(s, keys_top + SELECTION_ROWS as f32 * ROW_H, width);
    }

    /// The last line: keys that work whatever is selected.
    fn draw_general_keys(&self, s: &Shown, y: f32, width: f32) {
        let &Shown { game, ref loose, .. } = s;
        let mut always = vec![Key::new("?", "all keys")];
        if self.picking {
            always.push(Key::new("Esc", "don't use it"));
        } else {
            always.extend([Key::new("Esc", "close"), Key::new("Shift+Tab", "other view")]);
            if !loose.iter().all(Loose::carried) {
                always.push(Key::new("G", "pick up"));
            }
            if loose.iter().any(|l| l.consumable().is_some()) {
                always.push(Key::new("E", "use a potion or organ"));
            }
        }
        always.push(Key::new("Up/Down", "select"));
        if self.view == View::List && !self.picking {
            always.push(Key::new("Space", "fold"));
        }
        draw_lines_at(&[always.iter().map(|k| k.chunk(game.mulch)).collect()], LEFT_X, y, width, 1);
    }

    /// The comparison, slot menu or question open over the screen.
    fn draw_popups(&self, game: &Game) {
        let body = &game.player().body;
        if let Some((view, _)) = self.pending.and_then(|p| pending_view(game, p)) {
            swap_compare::draw(&view);
        }
        if let Some(menu) = &self.slot_menu {
            menu.draw(game);
        }
        if let Some(name) = self.confirm_cut.and_then(|id| body.part(id)).map(|p| p.name()) {
            super::super::keywords::clear();
            draw_cut_prompt(&cut_prompt(name));
        }
    }
}

/// The confirmation line for Cut off (item generation, Chig 25).
pub(in crate::ui) fn cut_prompt(part: &str) -> String {
    format!(
        "Cut off your {part}? It is destroyed; what hangs from it drops loose, its gear falls to the floor. ({}) Y / N",
        turns(crate::game::CUT_OFF_COST)
    )
}

/// The Cut off prompt: a box across the middle of the screen.
pub(super) fn draw_cut_prompt(text: &str) {
    let w = (text_width(text) + 40.0).min(screen_width() - 2.0 * MARGIN);
    let h = ROW_H * 2.0;
    let x = (screen_width() - w) / 2.0;
    let y = (screen_height() - h) / 2.0;
    draw_rectangle(x, y, w, h, PANEL_BG);
    draw_rectangle_lines(x, y, w, h, 2.0, ENEMY_COLOR);
    text_at(&clip_text(text, w - 20.0, TEXT_SIZE), x + 10.0, y + h / 2.0 + TEXT_SIZE * 0.35, HIGHLIGHT);
}

/// The gear at `on_part` index `n` of body part `id`, if any.
pub(super) fn picked_gear(body: &Body, id: PartId, n: usize) -> Option<&Gear> {
    let o = on_part(body, id);
    let gid = o.get(n)?.gear;
    body.grips
        .iter()
        .flat_map(|g| std::iter::once(&g.gear).chain(g.gear.loaded.as_deref()))
        .chain(body.parts.iter().filter_map(|p| p.armour.as_ref()))
        .find(|g| g.id == gid)
}

/// Draw the body list in the left column: the column headings and one row
/// per tree row, scrolled so `selected` is on screen. `targets` are parts to
/// highlight (where focused gear can go). `live` is false on the read-only
/// close-up of a creature, where the [upper]/[lower] tag is not a button.
pub(in crate::ui) fn draw_body_list(
    body: &Body,
    tree: &[TreeRow],
    selected: usize,
    targets: Option<&[PartId]>,
    live: bool,
) {
    let head_y = LIST_TOP - 8.0;
    text_at("part", LEFT_X, head_y, DIM_TEXT);
    text_at("hp", LEFT_X + COL_HP, head_y, DIM_TEXT);
    let (accept, traits) = (shows(Show::BodyAccept), shows(Show::BodyTraits));
    if accept {
        text_at("accept", LEFT_X + COL_ACC, head_y, DIM_TEXT);
    }
    text_at("slot", LEFT_X + COL_POS, head_y, DIM_TEXT);
    if traits {
        text_at("traits / attack", LEFT_X + COL_INFO, head_y, DIM_TEXT);
    }

    let top = scroll(selected);
    for (i, TreeRow { row, has_children, collapsed }) in tree.iter().enumerate().skip(top).take(list_rows()) {
        let y = row_top(i, selected);
        let base = y + ROW_H * 0.75;
        let target = row.part_id().is_some_and(|id| targets.is_some_and(|t| t.contains(&id)));
        if target {
            draw_rectangle(LEFT_X - 4.0, y, LEFT_W, ROW_H, TARGET_BG);
        }
        if i == selected {
            draw_rectangle(LEFT_X - 4.0, y, LEFT_W, ROW_H, SELECT_BG);
        } else if mouse_in(LEFT_X, y, LEFT_W, ROW_H) {
            draw_rectangle(LEFT_X - 4.0, y, LEFT_W, ROW_H, HOVER_COLOR);
        }
        let ax = arrow_x(row.depth());
        if *has_children {
            if mouse_in(ax, y, ARROW_W, ROW_H) {
                draw_rectangle(ax - 2.0, y + 1.0, ARROW_W, ROW_H - 2.0, HOVER_COLOR);
            }
            draw_fold_arrow(ax, y, *collapsed, TEXT_COLOR);
        }
        let name_x = ax + ARROW_W;
        let name_w = LEFT_X + COL_HP - 8.0 - name_x;
        match row {
            BodyRow::EmptySlot { holder, slot, .. } => {
                // Nothing else stands on an empty slot's row.
                let w = LEFT_X + LEFT_W - 8.0 - name_x;
                text_at(&clip_text(&body.empty_slot_label(*holder, *slot), w, TEXT_SIZE), name_x, base, DIM_TEXT);
            }
            BodyRow::Part { id, .. } => {
                let Some(part) = body.part(*id) else { continue };
                let name_color = match (i == selected, part.off_word().is_some()) {
                    (true, _) => HIGHLIGHT,
                    (false, true) => DIM_TEXT,
                    (false, false) => TEXT_COLOR,
                };
                // Long names are cut short of the hp column; the stats
                // panel shows the full name.
                let after_name = text_at(&clip_text(part.name(), name_w, TEXT_SIZE), name_x, base, name_color);
                let mut after_name = after_name;
                if let Some(off) = part.off_word() {
                    let w = LEFT_X + COL_HP - 8.0 - after_name - 6.0;
                    after_name = text_at(&clip_text(off, w, TEXT_SIZE), after_name + 6.0, base, ENEMY_COLOR);
                }
                let (armour, held) = row_gear_text(&on_part(body, *id));
                if let Some(a) = armour {
                    let w = LEFT_X + COL_HP - 8.0 - after_name - 6.0;
                    text_at(&clip_text(&a, w, TEXT_SIZE), after_name + 6.0, base, ITEM_COLOR);
                }
                text_at(&format!("{}/{}", part.hp, part.max_hp()), LEFT_X + COL_HP, base, hp_color(part));
                let accepted = part.acceptance >= 1.0;
                let acc_color = if accepted { GOOD_COLOR } else { DIM_TEXT };
                if accept {
                    text_at(&acceptance_text(part), LEFT_X + COL_ACC, base, acc_color);
                }
                if part.category() == Category::Limb {
                    let tx = LEFT_X + COL_POS;
                    if live && mouse_in(tx, y, POS_TAG_W, ROW_H) {
                        draw_rectangle(tx - 2.0, y + 1.0, POS_TAG_W, ROW_H - 2.0, HOVER_COLOR);
                    }
                    text_at(&format!("[{}]", part.pos.name()), tx, base, TAG_COLOR);
                }
                let mut x = LEFT_X + COL_INFO;
                let info_end = LEFT_X + LEFT_W - 8.0;
                // A hand holding something shows that instead of its
                // own (unused) attack.
                if let Some(h) = &held {
                    x = text_at(&clip_text(h, info_end - x, TEXT_SIZE), x, base, ITEM_COLOR) + 14.0;
                }
                if !traits {
                    continue;
                }
                let tags = part.tags();
                if !tags.is_empty() && x < info_end {
                    x += super::super::keywords::draw_kw(
                        &clip_text(&tags.join(", "), info_end - x, TEXT_SIZE),
                        x,
                        base,
                        TEXT_SIZE,
                        GOOD_COLOR,
                    ) + 14.0;
                }
                if let (None, Some(atk)) = (&held, attack_text(part)) {
                    if x < info_end {
                        super::super::keywords::draw_kw(
                            &clip_text(&atk, info_end - x, TEXT_SIZE),
                            x,
                            base,
                            TEXT_SIZE,
                            ENEMY_COLOR,
                        );
                    }
                }
            }
        }
    }
    if top > 0 {
        text_at("^ more", LEFT_X + LEFT_W - 70.0, 30.0, DIM_TEXT);
    }
    if top + list_rows() < tree.len() {
        text_at("v more", LEFT_X + LEFT_W - 70.0, stats_top() - 4.0, DIM_TEXT);
    }
}

/// Draw the strip under the lists: the body's stats (`speed` and `vision`
/// are passed in, as statuses can change them; `carrying` is slots used out
/// of capacity, for the player) and its attacks.
pub(in crate::ui) fn draw_body_summary(body: &Body, speed: i32, vision: i32, carrying: Option<(usize, usize)>) {
    draw_line(MARGIN, stats_top(), screen_width() - MARGIN, stats_top(), 1.0, PANEL_BORDER);
    let mut y1 = stats_top() + 24.0;
    let mut stats = format!(
        "Speed {speed}    Evasion {}    Size {}    Head accuracy {:.0}    Vision {}",
        body.evasion(),
        body.size_class(),
        body.head_accuracy(),
        vision,
    );
    if let Some((used, capacity)) = carrying {
        stats.push_str(&format!("    Carrying {used}/{capacity}"));
    }
    // Elements: the net affinity, when the body has any.
    if let Some(aff) = affinity_text(&body.net_affinity()) {
        stats.push_str(&format!("    Affinity {aff}"));
    }
    if shows(Show::BodyStats) {
        super::super::keywords::draw_kw(&stats, LEFT_X, y1, TEXT_SIZE, TEXT_COLOR);
        y1 += ROW_H;
    }
    if !shows(Show::BodyAttacks) {
        return;
    }
    let mut y = y1;
    let indent = text_at("Attacks: ", LEFT_X, y, DIM_TEXT);
    let mut x = indent;
    let attacks = body.attacks();
    if attacks.is_empty() {
        text_at("none", x, y, DIM_TEXT);
    }
    for (n, a) in attacks.iter().enumerate() {
        let sep = if n + 1 < attacks.len() { ",   " } else { "" };
        // An elemental attack names its element after the damage.
        let el = crate::game::attack_element_of(body, a).map_or(String::new(), |e| format!(" {}", e.name()));
        let as_read = |text: &str| body.attack_text(a, text);
        let dmg = as_read(&format!("{}-{}{el}", a.damage.0, a.damage.1));
        let s = format!("{} ({}) acc {} dmg {dmg}{sep}", as_read(a.verb), a.source_name, a.accuracy);
        let w = text_width(&s);
        if x > indent && x + w > screen_width() - MARGIN {
            if y >= y1 + ROW_H {
                text_at("...", x, y, DIM_TEXT);
                break;
            }
            x = indent;
            y += ROW_H;
        }
        x = text_at(&s, x, y, TEXT_COLOR);
    }
}

/// One loose thing's name and numbers on its row. Text stops at `text_right`.
fn draw_loose_item(game: &Game, item: Loose, base: f32, name_w: f32, text_right: f32) {
    let clip_at = |text: &str, x: f32, base: f32, color: Color| {
        text_at(&clip_text(text, text_right - x, TEXT_SIZE), x, base, color);
    };
    match item {
        Loose::Gear { gear, .. } => {
            // Item generation: the name in its quality colour.
            let color = super::super::item_ui::gear_color(gear);
            text_at(&clip_text(&gear.label(), name_w, TEXT_SIZE), RIGHT_X + COL_R_NAME, base, color);
            // What it does where parts show mulch and HP (the right
            // column is narrow), then its durability.
            let sum_w = (COL_R_ATK - COL_R_MULCH - 8.0).min(text_right - RIGHT_X - COL_R_MULCH);
            let sum = clip_text(&gear_summary(gear), sum_w, TEXT_SIZE);
            text_at(&sum, RIGHT_X + COL_R_MULCH, base, ENEMY_COLOR);
            let durability = format!("{}/{}", gear.durability, gear.max_durability());
            clip_at(&durability, RIGHT_X + COL_R_ATK, base, durability_color(gear));
        }
        Loose::Consumable { c, .. } => {
            let name = clip_text(&game.lore.name(c), name_w, TEXT_SIZE);
            text_at(&name, RIGHT_X + COL_R_NAME, base, consumable_ui::consumable_color(game, c));
            clip_at(consumable_ui::kind_word(c), RIGHT_X + COL_R_MULCH, base, DIM_TEXT);
        }
        Loose::Keepsake(k) => {
            let color = if k == Keepsake::Summons { ALLY_COLOR } else { TEXT_COLOR };
            clip_at(k.name(), RIGHT_X + COL_R_NAME, base, color);
        }
        Loose::Part { part, .. } => {
            // Armour stays on a part that comes off a body.
            let worn: Vec<String> = part.worn().map(|a| a.label()).collect();
            let name = if worn.is_empty() {
                part.name().to_string()
            } else {
                format!("{} [{}]", part.name(), worn.join(", "))
            };
            text_at(&clip_text(&name, name_w, TEXT_SIZE), RIGHT_X + COL_R_NAME, base, ITEM_COLOR);
            // What mulching it would give, in place of its category.
            let m = format!("{} mulch", part.spare_mulch_value());
            clip_at(&m, RIGHT_X + COL_R_MULCH, base, MULCH_COLOR);
            let hp = format!("{}/{}", part.hp, part.max_hp());
            clip_at(&hp, RIGHT_X + COL_R_HP, base, hp_color(part));
            if let Some(atk) = attack_text(part) {
                clip_at(&atk, RIGHT_X + COL_R_ATK, base, ENEMY_COLOR);
            }
        }
    }
}
