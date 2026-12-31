//! Keys and clicks on the body screen.

use super::*;

impl BodyScreen {
    pub(super) fn take_input(&mut self, game: &Game) -> ScreenResult {
        if let Some(result) = self.popup_input(game).or_else(|| self.screen_keys(game)) {
            return result;
        }
        let tree = self.tree(game);
        if tree.is_empty() {
            return ScreenResult::Stay;
        }
        self.selected = self.selected.min(tree.len() - 1);
        let loose = loose_things(game);
        if self.focus.find(&loose).is_none() {
            self.focus = Focus::Body;
        }
        if !self.focus.is_consumable() {
            self.picking = false;
        }
        if self.picking() {
            return self.update_picking(game, &tree);
        }
        // The wheel over the right column scrolls the loose-part list.
        let total = right_lines(game, &loose).len();
        self.right_top = clamp_scroll(self.right_top, total, right_rows());
        let wheel = mouse_wheel().1;
        if wheel != 0.0 && mouse_in(RIGHT_X - 10.0, LIST_TOP, right_w() + 10.0 + MARGIN, stats_top() - LIST_TOP) {
            self.right_top = scroll_by(self.right_top, -(wheel.signum() as i32), total, right_rows());
        }
        // Moving the body selection with the keyboard shows that part again,
        // except while focused gear waits for a part to go on.
        if let Some(nav) = nav_key() {
            if !self.focus.is_gear() {
                self.focus = Focus::Body;
            }
            self.navigate(game, &tree, nav);
            return ScreenResult::Stay;
        }
        if let Some(result) = self.command_keys(game, &tree, &loose) {
            return result;
        }

        let mut chosen = letter_pressed().and_then(letter_to_index).filter(|&i| i < loose.len());
        if shift_down() {
            if let Some(i) = chosen {
                // Only spare parts can be mulched.
                if let Loose::Part { source, .. } = loose[i] {
                    return ScreenResult::Act(Action::MulchPart { source });
                }
                return ScreenResult::Stay;
            }
        }
        let lines = right_lines(game, &loose);
        if is_mouse_button_pressed(MouseButton::Right) {
            if let Some(RightLine::Item(i)) = self.right_line_under_mouse(&lines) {
                if let Loose::Part { source, .. } = loose[*i] {
                    return ScreenResult::Act(Action::MulchPart { source });
                }
            }
        }

        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(result) = self.click_body(game, &tree, &loose) {
                return result;
            }
            if let Some(RightLine::Item(i)) = self.right_line_under_mouse(&lines) {
                if index_to_letter(*i).is_some() {
                    // First click shows its stats; a second one grafts or
                    // equips.
                    let key = loose[*i].key();
                    if self.focus == Focus::Loose(key) {
                        chosen = Some(*i);
                    } else {
                        self.focus = Focus::Loose(key);
                        return ScreenResult::Stay;
                    }
                }
            }
        }
        chosen.map_or(ScreenResult::Stay, |i| self.choose(game, &tree, loose[i]))
    }

    /// Input for whatever is open over the screen, if anything is.
    fn popup_input(&mut self, game: &Game) -> Option<ScreenResult> {
        if let Some(p) = self.pending {
            return Some(self.update_pending(game, p));
        }
        if let Some(asked) = self.confirm_removal {
            return Some(self.update_confirm_removal(game, asked));
        }
        if let Some(menu) = &mut self.slot_menu {
            let (result, keep) = menu.update(game);
            if !keep {
                self.slot_menu = None;
            }
            return Some(result);
        }
        None
    }

    /// Changing the view and closing the screen.
    fn screen_keys(&mut self, game: &Game) -> Option<ScreenResult> {
        if is_key_pressed(KeyCode::Tab) {
            if shift_down() {
                self.show(&game.player().body, self.view.next());
                return Some(ScreenResult::Stay);
            }
            return Some(ScreenResult::Close);
        }
        if is_mouse_button_pressed(MouseButton::Left) {
            if let Some(view) = slot_view::tab_under_mouse() {
                self.show(&game.player().body, view);
                return Some(ScreenResult::Stay);
            }
        }
        if is_key_pressed(KeyCode::Escape) {
            // Esc first cancels picking a part for an organ, then lets go
            // of focused gear (picking where to put it) or a consumable,
            // then closes.
            if self.press_escape() {
                return Some(ScreenResult::Stay);
            }
            return Some(ScreenResult::Close);
        }
        None
    }

    /// Keys that act on the selected row or the focused thing.
    fn command_keys(&mut self, game: &Game, tree: &[TreeRow], loose: &[Loose]) -> Option<ScreenResult> {
        if is_key_pressed(KeyCode::G) {
            return Some(ScreenResult::Act(Action::PickUp));
        }
        if is_key_pressed(KeyCode::E) && !shift_down() {
            return Some(self.press_use(game));
        }
        if is_key_pressed(KeyCode::T) {
            return Some(flip(game, &tree[self.selected].row));
        }
        let focused = self.focus.find(loose);
        let body = &game.player().body;
        let sel_part = row_part(tree, self.selected);
        let on = sel_part.map(|id| on_part(body, id)).unwrap_or_default();
        let picked = sel_part.and_then(|id| on.get(self.gear_pick(id).min(on.len().saturating_sub(1))));
        let shift = shift_down();
        if shift && is_key_pressed(KeyCode::H) {
            return Some(ScreenResult::Act(Action::HealAll));
        }
        if let BodyRow::EmptySlot { holder, slot, .. } = tree[self.selected].row {
            if is_key_pressed(KeyCode::N) {
                return Some(ScreenResult::Act(Action::GrowPart { holder, slot }));
            }
        }
        if let Some(result) = sel_part.and_then(|id| self.part_keys(game, id, on.len())) {
            return Some(result);
        }
        if is_key_pressed(KeyCode::U) {
            if let Some(o) = picked {
                return Some(ScreenResult::Act(Action::Unequip { gear: o.gear }));
            }
            return Some(ScreenResult::Stay);
        }
        if is_key_pressed(KeyCode::D) {
            // The focused carried item first, else the selected part's gear.
            if let Some(thing) = focused.and_then(|(_, l)| l.drop_thing()) {
                return Some(ScreenResult::Act(Action::Drop { thing }));
            }
            if let Some(o) = picked {
                return Some(ScreenResult::Act(Action::Drop { thing: Thing::Equipped(o.gear) }));
            }
            return Some(ScreenResult::Stay);
        }
        None
    }

    /// Keys that act on the selected part, which uses `gear` pieces of gear.
    fn part_keys(&mut self, game: &Game, id: PartId, gear: usize) -> Option<ScreenResult> {
        let body = &game.player().body;
        if is_key_pressed(KeyCode::H) {
            return Some(ScreenResult::Act(Action::HealPart { part: id }));
        }
        if is_key_pressed(KeyCode::N) {
            if body.cheapest_slot_cost(id).is_some() {
                self.slot_menu = Some(SlotMenu::new(id));
                return Some(ScreenResult::Stay);
            }
            // Appendages and extras can't grow slots: let the game
            // say so rather than open an empty menu.
            return Some(ScreenResult::Act(Action::GrowSlot { part: id, kind: Category::Limb }));
        }
        if is_key_pressed(KeyCode::P) {
            return Some(ScreenResult::Act(Action::UpgradePart { part: id }));
        }
        if is_key_pressed(KeyCode::Delete) {
            return Some(self.ask_removal(game, Removal::CutOff, id));
        }
        if shift_down() && is_key_pressed(KeyCode::U) {
            return Some(self.ask_removal(game, Removal::Detach, id));
        }
        if let Some(n) = digit_pressed().filter(|&n| n < gear) {
            self.gear_pick = Some((id, n));
            return Some(ScreenResult::Stay);
        }
        None
    }

    /// Ask before a part comes off. A refused one (the last head) goes to the
    /// game, which says why.
    fn ask_removal(&mut self, game: &Game, removal: Removal, part: PartId) -> ScreenResult {
        if !removal.allowed(game, part) {
            return ScreenResult::Act(removal.action(part));
        }
        self.confirm_removal = Some((removal, part));
        ScreenResult::Stay
    }

    /// A click on your body, if it landed there.
    fn click_body(&mut self, game: &Game, tree: &[TreeRow], loose: &[Loose]) -> Option<ScreenResult> {
        let body = &game.player().body;
        let focused = self.focus.find(loose);
        let targets = focused_targets(game, focused);
        if let Some((i, arrow, place)) = self.body_under_mouse(game, tree) {
            let row = &tree[i].row;
            let on_tag =
                self.view == View::List && mouse_in(LEFT_X + COL_POS, row_top(i, self.selected), POS_TAG_W, ROW_H);
            self.selected = i;
            if arrow {
                self.toggle(game, tree, i);
                return Some(ScreenResult::Stay);
            }
            if is_limb_row(game, row) && on_tag {
                self.focus = Focus::Body;
                return Some(flip(game, row));
            }
            // Focused gear goes on a highlighted part when it is clicked.
            if let (Some((source, targets)), Some(on)) = (&targets, row_part(tree, i)) {
                if targets.contains(&on) {
                    return Some(ScreenResult::Act(Action::Equip { source: *source, on }));
                }
            }
            self.focus = Focus::Body;
            // A place in the gear picture picks its gear, as a digit
            // does: its stats show, and U and D act on it.
            if let (View::Gear, Some(id)) = (self.view, row_part(tree, i)) {
                let slot = place.and_then(|n| slot_view::gear_slots(body, id).into_iter().nth(n));
                self.gear_pick = slot.filter(|s| s.gear.is_some()).map(|s| (id, s.pick));
            }
            return Some(ScreenResult::Stay);
        }
        None
    }

    /// A loose thing was picked by its letter or a second click: graft,
    /// compare or equip it, or show it.
    fn choose(&mut self, game: &Game, tree: &[TreeRow], thing: Loose) -> ScreenResult {
        match thing {
            Loose::Part { source, part } => match pick(&tree[self.selected].row, source, part.id) {
                Pick::Act(action) => return ScreenResult::Act(action),
                Pick::Compare(p) => self.pending = Some(p),
            },
            Loose::Gear { source, gear } => {
                match equip_on(row_part(tree, self.selected), &game.equip_targets(source)) {
                    Some(on) => return ScreenResult::Act(Action::Equip { source, on }),
                    // Nowhere obvious: show it and where it can go.
                    None => self.focus = Focus::Loose(LooseKey::Gear(gear.id)),
                }
            }
            // A consumable's letter only shows it: E uses it. A keepsake is
            // used on the stairs.
            l @ (Loose::Consumable { .. } | Loose::Keepsake(_)) => self.focus = Focus::Loose(l.key()),
        }
        ScreenResult::Stay
    }
}
