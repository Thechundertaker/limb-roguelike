//! Carrying out the player's actions.

use super::*;

impl Game {
    /// Carry out a player action. Returns false if it was not possible, in
    /// which case no time passes and a message may explain why.
    pub fn player_act(&mut self, action: Action) -> bool {
        let (before, lines) = (self.player_turns, self.log.len());
        self.hits.clear();
        self.cues.clear();
        let head_was_low = self.last_head_low();
        self.turn_under_way = before + 1;
        let acted = self.act(action);
        self.changes += u64::from(acted);
        self.settle_alien_fight();
        self.count_alien_parts();
        self.turn_under_way = 0;
        if self.player_turns == before {
            // No time passed: what was said belongs to the turn before.
            self.log_turns.iter_mut().skip(lines).for_each(|t| *t = before);
        }
        self.note_sightings();
        self.note_special_rooms();
        if !head_was_low && self.state == RunState::Playing && self.last_head_low() {
            self.cue_warning(cues::Warning::LastHead);
        }
        if self.tutorial.is_some() {
            self.tutorial_tick(action, acted);
        }
        acted
    }

    pub(super) fn act(&mut self, action: Action) -> bool {
        if self.state != RunState::Playing {
            return false;
        }
        if let Some(done) = self.answer_first(action) {
            return done;
        }
        // A stunned or sleeping player's input only lets the turn pass.
        if self.player_lost_turn() {
            self.run_until_player_ready();
            // The view may have changed while the turn passed (a head
            // lost, a shove).
            self.update_fov();
            return true;
        }
        if self.hail_by(action) || self.try_console(action) {
            return true;
        }
        self.sync_abilities();
        let before = self.actors[0].pos;
        let floors = (self.depth, self.theme);
        let provoked = self.provoke_by(action);
        self.acting = Some(PLAYER_ID);
        let cost = match self.player_action_cost(action) {
            Ok(Some(cost)) => cost,
            Ok(None) => {
                self.acting = None;
                // Free action (moving a limb) may still loosen a grip.
                self.settle_player();
                return true;
            }
            Err(why) => {
                self.acting = None;
                if let Some(id) = provoked {
                    self.stand_easy(id);
                }
                if !why.is_empty() {
                    self.refuse(why);
                }
                return false;
            }
        };
        if let Some(id) = provoked {
            self.fight_the_sergeant(id);
        }
        self.settle_player();
        // Whoever kills the last alien doesn't bleed to death that same turn.
        self.settle_alien_fight();
        self.settle_terrain();
        self.update_fov();
        self.reveal_hidden_near(); // creature batch 2: burrowers and mimics next to anyone come out
                                   // tier 3 batch: rakshasa disguise
        self.reveal_disguises_near_player();
        // Arriving on a new floor is not a step: no run-up carries over.
        if (self.depth, self.theme) == floors {
            self.track_motion(0, before);
            self.strike_leavers(PLAYER_ID, before);
        }
        self.notice_theft(); // Paradise: whose treasure was that
        self.actors[0].energy -= cost;
        // A turn of the player's own: they may be frozen solid again.
        self.actors[0].status.recovering = false;
        let mut turns = (cost / TURN).max(1) as u64;
        let mut turn = 0;
        while turn < turns {
            turn += 1;
            self.player_turns += 1;
            if self.player_turns.is_multiple_of(REGEN_TURNS) {
                self.regenerate_player();
            }
            self.rules_tick(0); // creature rules: reactive, heads, moult, risers, swell
            if self.state == RunState::Playing {
                self.end_turn_effects(PLAYER_ID);
            }
            if self.state == RunState::Playing {
                // An Automatic ability may take more turns (a stitch).
                turns += self.tick_player_abilities(true);
            }
            if self.state == RunState::Playing {
                self.tick_floor();
            }
        }
        self.settle_terrain();
        self.run_until_player_ready();
        self.settle_terrain();
        self.update_fov();
        self.reveal_disguises_near_player(); // tier 3 batch: rakshasa disguise
        self.check_t3_notice(); // a creature may have grown into tier 3
        self.sync_abilities();
        // In a cocoon the player can't act: the turns pass by themselves.
        if self.state == RunState::Playing && self.cocoon_skips(0) {
            return self.act(Action::Wait);
        }
        true
    }

    /// Do the action's effect; Ok(Some(cost)) for timed actions, Ok(None)
    /// for free ones, Err(message) if impossible.
    pub(super) fn player_action_cost(&mut self, action: Action) -> Result<Option<i32>, String> {
        // Abilities (O2): a natural shot on Automatic replaces a bump or a wait.
        let action = self.auto_shot(&action).unwrap_or(action);
        // player stealth: dug in, any action but a wait bursts you out.
        if let Some(r) = self.dug_in_refuses_player(&action) {
            return r;
        }
        // creature batch 2 (rulesa): held, or inside a worm.
        if let Some(r) = self.grab_refuses_player(&action) {
            return r;
        }
        // Item hits: netted, no steps.
        if let Some(r) = self.net_refuses_player(&action) {
            return r;
        }
        // Item generation: pinned by a shot, no steps this turn.
        if let Some(r) = self.pin_refuses_player(&action) {
            return r;
        }
        // Webs: caught in one, no steps.
        if let Some(r) = self.web_refuses_player(&action) {
            return r;
        }
        // A conqueror's leash: no steps out of its reach.
        if let Some(r) = self.leash_refuses_player(&action) {
            return r;
        }
        // Item generation: nothing takes a cursed item off.
        if let Some(why) = self.curse_refusal(&action) {
            return Err(why);
        }
        match action {
            Action::CutOff { part } => self.cut_off_own_part(part),
            Action::Detach { part } => self.detach_own_part(part),
            Action::Offer { give, to } => self.offer(give, to).map(|_| Some(special_rooms::OFFER_COST)),
            Action::Operate(operation) => self.operate(operation),
            Action::Wait => Ok(Some(TURN)),
            // Dealt with in `act`, before the turn.
            Action::AnswerAliens { .. } => Ok(None),
            Action::Descend => self.descend(None, 0).map(|_| Some(TURN)),
            Action::DescendTo(way) => self.descend(Some(way), 0).map(|_| Some(TURN)),
            Action::DescendFed { boss, level } => self.descend(Some(Way::Boss(boss)), level).map(|_| Some(TURN)),
            Action::TakePick { part } => self.take_pick(part).map(|_| None),
            Action::Leap { dx, dy } => self.player_leap(dx, dy).map(|_| Some(TURN)),
            Action::WallStep { dx, dy } => self.player_wall_step(dx, dy).map(|_| Some(TURN)),
            Action::CallStar { at } => self.player_calls_star(at).map(|_| Some(TURN)),
            Action::Ability { part, kind } => self.use_ability(part, kind),
            Action::Use { source, part } => self.use_consumable(source, part).map(|_| Some(consume::USE_COST)),
            Action::Move(dx, dy) => self.step_or_bump(dx, dy),
            Action::Attack { target, attack, aim } => self.aimed_attack(target, attack, aim),
            Action::PickUp => self.pick_up(),
            Action::Graft { holder, slot, source } => self.graft(holder, slot, source),
            Action::Replace { part, source } => self.swap_part(part, source),
            Action::SetLimbPos { part, pos } => self.set_limb_pos(part, pos),
            Action::HealPart { part } => self.heal_part(part),
            Action::GrowSlot { part, kind } => self.buy_slot(part, kind),
            Action::HealAll => self.heal_every_part(),
            Action::GrowPart { holder, slot } => self.grow_part(holder, slot),
            Action::UpgradePart { part } => self.evolve_part(part),
            Action::Equip { source, on } => {
                // Item generation: Quick-loading makes loading free.
                let cost = self.equip_cost(source, on, EQUIP_COST);
                self.equip(source, on).map(|_| (cost > 0).then_some(cost))
            }
            Action::Reload => self.reload_launcher().map(|_| Some(TURN)),
            Action::MakeAmmo { launcher } => self.make_ammo(launcher).map(|_| Some(TURN)),
            Action::Unequip { gear } => self.unequip(gear),
            Action::Drop { thing } => self.drop_thing(thing),
            Action::Shoot { shot, target } => self.shoot(shot, target).map(|_| Some(SHOOT_COST)),
            Action::MulchPart { source } => self.mulch_part(source),
        }
    }
}

impl Game {
    /// What comes of an action while something holds the player where they
    /// stand (a grip, a net, a pin, a web): `why` for a step, a leap or the
    /// stairs, None for anything else, which works as usual.
    pub(super) fn refuse_to_leave(&self, action: &Action, why: String) -> Option<Result<Option<i32>, String>> {
        match *action {
            Action::Move(dx, dy) => {
                let me = self.player().pos;
                let to = (me.0 + dx, me.1 + dy);
                // A bump, or a wall that says so itself.
                (self.actor_at(to).is_none() && self.can_step(0, to)).then_some(Err(why))
            }
            Action::Leap { .. }
            | Action::WallStep { .. }
            | Action::Descend
            | Action::DescendTo(_)
            | Action::DescendFed { .. } => Some(Err(why)),
            _ => None,
        }
    }

    /// The player-facing refusal if `part` does not fit the type of the
    /// player's slot (`holder`, `slot`), or None if it fits (or there is no
    /// such slot, which `attach` reports).
    pub(super) fn slot_mismatch(&self, holder: PartId, slot: usize, part: &Part) -> Option<String> {
        let kind = self.player().body.slot_kind(holder, slot)?;
        if kind == part.category() {
            return None;
        }
        let holder_name = self.player().body.part(holder).map_or("", |p| p.name());
        Some(format!(
            "You can't: that slot on your {holder_name} only takes {}, and the {} is {}.",
            kind.with_article(),
            part.name(),
            part.category().with_article()
        ))
    }

    /// Remove a loose part from the inventory or the player's tile.
    pub(super) fn take_source(&mut self, source: Source) -> Result<Part, String> {
        let part = self.take_source_inner(source)?;
        // A seal can't be grafted (Chig). None should ever lie loose, but
        // if one does it crumbles when handled.
        if part.never_drops() {
            return Err(format!("The {} crumbles to dust in your grip.", part.name()));
        }
        Ok(part)
    }

    pub(super) fn take_source_inner(&mut self, source: Source) -> Result<Part, String> {
        match source {
            Source::Inventory(i) => {
                if i < self.inventory.len() {
                    Ok(self.inventory.remove(i))
                } else {
                    Err("You don't have that.".to_string())
                }
            }
            Source::Floor(i) => {
                let idx = nth_at(&self.floor, self.player().pos, i).ok_or("That isn't here.")?;
                Ok(self.floor.remove(idx).1)
            }
        }
    }

    /// Undo `take_source` after a refused graft.
    pub(super) fn return_source(&mut self, source: Source, part: Part) {
        match source {
            Source::Inventory(i) => self.inventory.insert(i.min(self.inventory.len()), part),
            Source::Floor(_) => self.floor.push((self.player().pos, part)),
        }
    }

    /// Put a part removed from the player into the inventory if they can
    /// carry it, or on the floor.
    pub(super) fn stash(&mut self, part: Part) {
        if self.carried() < self.capacity() {
            self.inventory.push(part);
        } else {
            let pos = self.player().pos;
            self.floor.push((pos, part));
        }
    }

    /// The player heals 1 HP, plus any regeneration extras, every
    /// `REGEN_TURNS` turns.
    pub(super) fn regenerate_player(&mut self) {
        let body = &mut self.actors[0].body;
        body.regenerate(1 + body.regen_bonus());
    }
}
