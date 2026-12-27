//! What statuses do as turns pass.

use super::super::alien_sounds::Strange;
use super::*;

impl Game {
    /// Hook at the start of an actor's turn: a stunned or sleeping actor
    /// loses it (logged). The caller still spends the turn's energy.
    /// A creature frozen solid (a timed Freezing at `FREEZE_POWER` or
    /// more) loses this turn, and the Freezing ends. Auras never freeze:
    /// aura Freezing only slows (`StatusKind::aura_detail`).
    pub(crate) fn loses_turn(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        let Some(s) = a.status.list.iter().find(|s| s.kind.loses_turns()) else {
            if a.status.power(StatusKind::Freezing) < FREEZE_POWER {
                return false;
            }
            self.actors[idx].status.remove(StatusKind::Freezing);
            self.actors[idx].status.recovering = true;
            let a = &self.actors[idx];
            let line = if a.is_player() {
                "You are frozen solid and lose a turn.".to_string()
            } else {
                format!("The {} is frozen solid and loses its turn.", a.name())
            };
            if !self.unseen(idx) {
                self.message(line);
            }
            return true;
        };
        let kind = s.kind;
        self.actors[idx].status.recovering = true;
        let a = &self.actors[idx];
        let line = if a.is_player() {
            format!("You are {} and lose a turn.", kind.adjective())
        } else {
            format!("The {} is {} and loses its turn.", a.name(), kind.adjective())
        };
        if !self.unseen(idx) {
            self.message(line);
        }
        true
    }

    /// Whether the player's next input only lets a turn pass: `loses_turn`,
    /// without losing it yet.
    pub(in crate::game) fn player_will_lose_turn(&self) -> bool {
        let a = &self.actors[0];
        let s = &a.status;
        a.energy >= ACT_THRESHOLD
            && (s.list.iter().any(|s| s.kind.loses_turns()) || s.power(StatusKind::Freezing) >= FREEZE_POWER)
    }

    /// Whether the actor at `idx` is a creature the player can't see
    /// right now. What creatures do to each other out of the player's
    /// sight is not logged (enemy AI handoff), and neither is what their
    /// statuses then do to them at the end of their turns.
    pub(in crate::game) fn unseen(&self, idx: usize) -> bool {
        idx != 0 && !self.sees(0, self.actors[idx].pos)
    }

    /// Hook in the scheduler: when the player is up but stunned or asleep,
    /// the turn passes by itself. Returns true if a turn was lost.
    pub(in crate::game) fn player_lost_turn(&mut self) -> bool {
        if self.state != RunState::Playing || self.actors[0].energy < ACT_THRESHOLD || !self.loses_turn(0) {
            return false;
        }
        self.pass_player_turn();
        true
    }

    /// A player turn that passes without input (stunned, asleep, or
    /// panicking): it costs a turn, counts for regeneration and reactive
    /// extras (stillness, for putting out flames) and the floor ticks.
    pub(super) fn pass_player_turn(&mut self) {
        self.acting = Some(PLAYER_ID);
        self.actors[0].energy -= TURN;
        self.tick_reactive(0);
        self.player_turns += 1;
        if self.player_turns.is_multiple_of(REGEN_TURNS) {
            self.regenerate_player();
        }
        self.end_turn_effects(PLAYER_ID);
        // Player abilities: upkeep only (a disguise wears), nothing fires.
        if self.state == RunState::Playing {
            self.tick_player_abilities(false);
        }
        // A lost turn is still a turn on the floor: followers keep
        // coming and the backfill timer keeps running.
        if self.state == RunState::Playing {
            self.tick_floor();
        }
    }

    /// Hook at the end of each of an actor's turns: poison and bleeding
    /// deal their damage, bursts (a shriek) go off, statuses lose a turn
    /// and natural attacks recharge. The actor may die. The turn is over
    /// after it: no actor is acting (`Game::acting`).
    pub(crate) fn end_turn_effects(&mut self, id: u32) {
        self.status_turn_end(id);
        // Whatever healed this turn may work again: the player's limbs, and
        // alien parts on anyone.
        if let Some(idx) = self.index_of(id) {
            self.note_limbs(idx);
        }
        self.acting = None;
    }

    pub(super) fn status_turn_end(&mut self, id: u32) {
        self.worn_gear_turn_end(id); // item generation: Regrowing, Draining, Rejecting, moulting armour
        self.tick_banes(id); // extras pass: fire-bane countdown
        self.tick_grips(id); // creature batch 2 (rulesa): grab and swallow
        self.tick_item_effects(id); // item hits: a net loses a turn
        for kind in [StatusKind::Poison, StatusKind::Bleed] {
            let Some(idx) = self.index_of(id) else { return };
            if self.state != RunState::Playing {
                return;
            }
            self.status_damage(idx, kind);
        }
        if let Some(idx) = self.index_of(id) {
            self.flourish_for_a_turn(idx); // consumables: Flourishing heals
        }
        match self.index_of(id) {
            Some(idx) if self.state == RunState::Playing => self.burn_for_a_turn(idx),
            _ => return,
        }
        let Some(idx) = self.index_of(id) else { return };
        if self.state == RunState::Playing {
            self.web_turn(idx); // Webs: a chance to tear free
            self.ember_turn(idx); // themed floors: standing on embers
        }
        // Recharge before bursts, so a cooldown of N fires again N turns
        // later; a shot fired during the turn shows N - 1 turns left after.
        self.actors[idx].status.tick_charges();
        self.bursts(idx, None);
        self.sync_numbed_part(idx); // the numb part may have been swapped out
        let numb = self.actors[idx].body.parts.iter().find(|p| p.numbed).map(|p| p.name());
        let gone = self.actors[idx].status.tick();
        self.sync_numbed_part(idx);
        // A status wearing off a creature out of sight is not news.
        if self.unseen(idx) {
            return;
        }
        for kind in gone {
            let a = &self.actors[idx];
            let line = match (a.is_player(), kind) {
                (true, StatusKind::Sleep) => "You wake up.".to_string(),
                (false, StatusKind::Sleep) => format!("The {} wakes up.", a.name()),
                (_, StatusKind::Numbed) => format!("{} is no longer numb.", a.owned(numb.unwrap_or("body"))),
                (true, k) => format!("You are no longer {}.", k.adjective()),
                (false, k) => format!("The {} is no longer {}.", a.name(), k.adjective()),
            };
            self.message(line);
        }
    }

    /// Poison or bleeding damage for one turn. Poison is spread over the
    /// body (`spread_poison`); bleeding hits the wounded part if it is
    /// still on, else the most hurt part (ties: the biggest). Armour doesn't
    /// help. GUESS.
    pub(super) fn status_damage(&mut self, idx: usize, kind: StatusKind) {
        let a = &self.actors[idx];
        let Some(s) = a.status.get(kind).filter(|s| !s.fresh) else { return };
        let (power, source) = (s.power, s.source);
        if kind == StatusKind::Poison {
            self.spread_poison(idx, power, source);
            return;
        }
        let body = &a.body;
        let wound = s.part.filter(|p| body.part(*p).is_some());
        let target = wound.or_else(|| body.parts.iter().max_by_key(|p| (p.max_hp() - p.hp, p.max_hp())).map(|p| p.id));
        let Some(target) = target else { return };
        let what = if kind == StatusKind::Poison { "Poison eats at" } else { "Blood runs from" };
        // One creature's poison at work in another out of the player's
        // sight makes no noise, like the bite that put it there. The
        // player's own poison is always reported (it may score a kill).
        let quiet = source != "you" && self.unseen(idx);
        self.wear_down(idx, target, power, source, what, quiet);
    }

    /// Flourishing for one turn (consumables, handoff section 6): `power`
    /// HP back on the most hurt part (ties: the biggest), never above its
    /// max. Like poison, not on the turn it landed in.
    pub(super) fn flourish_for_a_turn(&mut self, idx: usize) {
        let Some(s) = self.actors[idx].status.get(StatusKind::Flourishing).filter(|s| !s.fresh) else { return };
        let power = s.power;
        let body = &self.actors[idx].body;
        let Some(target) =
            body.parts.iter().filter(|p| p.can_mend()).max_by_key(|p| (p.max_hp() - p.hp, p.max_hp())).map(|p| p.id)
        else {
            return;
        };
        let quiet = self.unseen(idx);
        let whose = self.owner(idx);
        let Some(p) = self.actors[idx].body.part_mut(target) else { return };
        let healed = power.min(p.max_hp() - p.hp).max(0);
        p.hp += healed;
        let name = p.name();
        if healed > 0 && !quiet {
            self.message(format!("Flourishing mends {whose} {name} ({healed})."));
        }
    }

    /// Poison for one turn (handoff section 6): 1 damage to a random part
    /// (uniform, a part can be picked again, GUESS), `power` times. It never
    /// takes a part below 1 HP, unless the poison's element beats the
    /// part's element (a Wood poison can destroy an Earth part); a point
    /// that lands on a part already at 1 HP is lost. One log line a part.
    pub(super) fn spread_poison(&mut self, idx: usize, power: i32, source: &'static str) {
        let n = self.actors[idx].body.parts.len() as i32;
        if n == 0 || power <= 0 {
            return;
        }
        let mut hits: Vec<(PartId, i32)> = Vec::new();
        for _ in 0..power {
            let id = self.actors[idx].body.parts[self.rng.range(0, n - 1) as usize].id;
            match hits.iter_mut().find(|(p, _)| *p == id) {
                Some(h) => h.1 += 1,
                None => hits.push((id, 1)),
            }
        }
        let quiet = source != "you" && self.unseen(idx);
        let element = self.actors[idx].status.poison_element;
        // A lethal point can kill the owner and shift every later actor
        // down: go by id and look the owner up again for each part.
        let id = self.actors[idx].id;
        for (target, amount) in hits {
            if self.state != RunState::Playing {
                return;
            }
            let Some(idx) = self.index_of(id) else { return };
            let Some(p) = self.actors[idx].body.part(target) else { continue };
            let lethal = element.and_then(Element::beats).is_some_and(|b| Some(b) == p.def.element);
            self.rules.rl3.blow = element; // creature batch 3: rise again
            self.wear_down_spare(idx, target, amount, source, "Poison eats at", quiet, !lethal);
            self.rules.rl3.blow = None;
        }
    }

    /// `wear_down`, but with `spare` it never takes the part below 1 HP:
    /// the damage is cut to fit, and a part already at 1 HP takes none (no
    /// log line).
    #[allow(clippy::too_many_arguments)]
    pub(in crate::game) fn wear_down_spare(
        &mut self,
        idx: usize,
        target: PartId,
        power: i32,
        killer: &'static str,
        what: &str,
        quiet: bool,
        spare: bool,
    ) {
        let Some(p) = self.actors[idx].body.part(target) else { return };
        let power = if spare { power.min(p.hp - 1) } else { power };
        if power > 0 {
            self.wear_down(idx, target, power, killer, what, quiet);
        }
    }

    /// Damage a turn from something already on or in the actor (poison,
    /// flames, a grip): `power` to `target`, armour no help, destroying the
    /// part once it is spent (`Body::is_spent`; `killer` gets the blame). Logs "`what` your arm (2)."
    /// unless `quiet`, which hushes whatever follows from it too.
    pub(crate) fn wear_down(
        &mut self,
        idx: usize,
        target: PartId,
        power: i32,
        killer: &'static str,
        what: &str,
        quiet: bool,
    ) {
        if self.actors[idx].at_ease() {
            return;
        }
        let part_name = self.actors[idx].body.part(target).map_or("", |p| p.name());
        let whose = self.owner(idx);
        let was = self.mute;
        self.mute = was || quiet;
        self.message(format!("{what} {whose} {part_name} ({power})."));
        self.note_hit(idx, Some(target), HitKind::Hurt(power));
        if self.actors[idx].body.damage(target, power) {
            self.cut(idx, target, killer, Cut::Destroy);
        } else {
            self.note_limbs(idx);
        }
        self.mute = was;
    }

    /// Bursts (a harpy's shriek): off cooldown, with a hostile creature in
    /// range and in sight, every hostile creature that near gets the
    /// status. Free: it doesn't cost the turn. A stunned or sleeping
    /// creature can't. The player's go off by themselves only on
    /// Automatic; `key` names a keyed part kind to fire now instead. True if
    /// any went off.
    pub(in crate::game) fn bursts(&mut self, idx: usize, key: Option<&'static str>) -> bool {
        if self.actors[idx].status.list.iter().any(|s| s.kind.loses_turns()) {
            return false;
        }
        // The player's Automatic burst holds off swallowed or cocooned, and
        // while hiding (dug in or disguised): it would give them away.
        let me = &self.actors[0];
        if idx == 0
            && key.is_none()
            && (me.swallowed() || me.reactive.cocoon > 0 || me.rules.b2.buried || self.stealth.disguise.is_some())
        {
            return false;
        }
        let mut fired = false;
        // All the bursts of one part (an ink sac's cloud both distracts and
        // blinds) go off together on the part's one charge (review 3); the
        // longest cooldown among them sets the recharge.
        let id = self.actors[idx].id;
        let by_part: Vec<_> = self.actors[idx]
            .body
            .parts
            .iter()
            .filter(|p| key.map_or_else(|| self.ability_auto(id, p.def, AbilityKind::Burst), |k| p.def.name == k))
            .filter_map(|p| {
                let bursts: Vec<(i32, u32, Inflict)> = p
                    .working_effects()
                    .filter_map(|e| {
                        if let ExtraEffect::Burst(r, cd, i) = e {
                            Some((r, cd, inflict_with_element(i, p.def)))
                        } else {
                            None
                        }
                    })
                    .collect();
                (!bursts.is_empty()).then(|| (p.id, p.name(), burst_source(p), bursts))
            })
            .collect();
        for (part, name, source_name, bursts) in by_part {
            let me = self.actors[idx].pos;
            let hostiles = self.hostiles_of(idx);
            let reached: Vec<(Inflict, Vec<u32>)> = bursts
                .iter()
                .map(|&(radius, _, i)| {
                    let near = hostiles
                        .iter()
                        .filter(|h| {
                            distance(self.actors[**h].pos, me) <= radius
                                && self.map.line_of_sight(me, self.actors[**h].pos)
                        })
                        .map(|h| self.actors[*h].id)
                        .collect();
                    (i, near)
                })
                .collect();
            if reached.iter().all(|(_, near)| near.is_empty()) || self.actors[idx].status.charge(part, 1).0 == 0 {
                continue;
            }
            let cooldown = bursts.iter().map(|b| b.1).max().unwrap_or(0);
            self.actors[idx].status.use_charge(part, 1, cooldown);
            fired = true;
            let cause = self.cause(idx, name);
            let who = if self.actors[idx].is_player() {
                "You let out".to_string()
            } else {
                format!("The {} lets out", self.actors[idx].name())
            };
            // A burst that only reaches other creatures, from a creature
            // out of the player's sight, makes no noise.
            let was = self.mute;
            self.mute = was || (self.unseen(idx) && !reached.iter().any(|(_, near)| near.contains(&PLAYER_ID)));
            self.message(format!("{who} {}!", burst_noise(source_name)));
            self.cue_alien_part(idx, part, Strange::Reactor);
            let source = self.actors[idx].name();
            for (i, near) in reached {
                for id in near {
                    if let Some(v) = self.index_of(id) {
                        self.inflict(v, i, source, &cause, None);
                    }
                }
            }
            self.mute = was;
            // Player stealth: letting out a burst is attacking.
            if idx == 0 {
                self.drop_player_disguise();
            }
            // A key fires one part of that kind.
            if key.is_some() {
                break;
            }
        }
        fired
    }
}
