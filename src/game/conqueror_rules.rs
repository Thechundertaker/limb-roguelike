//! What the conquerors' special parts do (`body::ConquerorRule`): each works
//! against whoever fights its owner until the part breaks, and against the
//! owner from then on (Chig). Here are the rules on damage, steps and strikes;
//! `claimed_limbs` and `bombardment` hold the two that act by themselves.
//!
//! The log says in plain words what a rule does the first time it acts, and
//! when it turns.
//!
//! Hooks: `note_limbs` (a part broke), `strike_damage` and `harm_part`
//! (`conqueror_damage`), `rules_before_strike`, `rules_after_strike`,
//! `rules_tick`, `strike_with`, `bump_attacks`, `aimed_attack`, `shoot` and
//! `shot_ready` (the oath), `player_action_cost` (the leash).

use super::*;
use crate::body::ConquerorRule as Rule;
use crate::body::RuleSide;

/// Part of the damage a siege spine takes off the other parts, and adds once
/// broken (Chig: a third).
const SHIELD_SHARE: f32 = 1.0 / 3.0;
/// How far a leash lets its owner's enemy go (Chig).
pub const LEASH_TILES: i32 = 3;
/// A broken leash trips its owner every so many of its turns (Chig).
pub const TRIP_EVERY: u64 = 4;
/// Every so many hits, a mirror plate passes one on (Chig).
pub const MIRROR_EVERY: u32 = 3;

/// A conqueror's rule state (`ActorRules::conqueror`).
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct ConquerorState {
    /// The rules the log has explained.
    told: Vec<Rule>,
    /// The rules that have turned, as the log has told.
    turned: Vec<Rule>,
    /// The player's limbs that its hand has claimed (`claimed_limbs`).
    pub(super) claimed: Vec<PartId>,
    /// Hits its mirror plate has counted.
    mirrored: u32,
    /// The player's turn at which its beacon next calls (`bombardment`).
    pub(super) next_shelling: Option<u64>,
}

/// Which part an actor under an oath struck with, and in which of its turns.
#[derive(Clone, Copy, Debug, serde::Serialize, serde::Deserialize)]
pub struct SwornStrike {
    part: PartId,
    turn: u64,
}

/// What the rules note before a strike, for `conqueror_after_strike`.
pub(super) struct ConquerorNote {
    /// The defender's limbs that were down already, if the blow is a claiming
    /// hand's.
    limbs_down: Option<Vec<PartId>>,
}

/// What the log says when a rule turns on its owner.
fn turns_on_owner(rule: Rule) -> &'static str {
    match rule {
        Rule::Claims => "Your limbs are yours again, and the hand strikes its own body.",
        Rule::Bombards => "From now on the ship fires at its owner.",
        Rule::Shields => "Hits on the rest of the body do a third more from now on.",
        Rule::Executes => "Hits on its own badly hurt parts do double from now on.",
        Rule::Leashes => "From now on it trips its owner.",
        Rule::TakesTribute => "From now on you heal by half the damage you do.",
        Rule::BindsByOath => "Now it is its owner that can't attack with the same part two turns in a row.",
        Rule::Mirrors => "From now on every third hit on you hurts its owner too.",
    }
}

impl Game {
    /// Say what a rule of the actor at `idx` does, the first time it acts.
    pub(super) fn tell_rule(&mut self, idx: usize, rule: Rule, line: String) {
        let told = &mut self.actors[idx].rules.conqueror.told;
        if !told.contains(&rule) {
            told.push(rule);
            self.message(line);
        }
    }

    /// "The Xnth's leash tendril", for the part of the actor at `idx` with
    /// this rule.
    pub(super) fn conqueror_part_name(&self, idx: usize, rule: Rule) -> String {
        let part = self.actors[idx].body.conqueror_part(rule).map_or("", |(p, _)| p.def.name);
        status_fx::capitalised(&self.cause(idx, part))
    }

    /// Whoever has this rule against the actor at `idx`, and whom the rule
    /// works for.
    fn conqueror_against(&self, idx: usize, rule: Rule) -> Option<(usize, RuleSide)> {
        let who = &self.actors[idx];
        let against = |(i, a): (usize, &Actor)| {
            let side = a.body.conqueror_side(rule)?;
            self.hostile(a, who).then_some((i, side))
        };
        self.actors.iter().enumerate().skip(1).find_map(against)
    }

    /// Hook in `note_limbs` for a creature: tell of the special parts that
    /// have broken, and let go of what they held.
    pub(super) fn note_broken_parts(&mut self, idx: usize) {
        let state = &self.actors[idx].rules.conqueror;
        let broken = self.actors[idx].body.parts.iter().filter(|p| p.broken).filter_map(Part::conqueror_rule);
        let new: Vec<Rule> = broken.filter(|r| !state.turned.contains(r)).collect();
        for rule in new {
            self.actors[idx].rules.conqueror.turned.push(rule);
            let what = self.conqueror_part_name(idx, rule);
            self.message(format!("{what} breaks for good. {}", turns_on_owner(rule)));
            self.cue_warning(cues::Warning::Status);
            if rule == Rule::Claims {
                self.release_claimed(idx);
            }
        }
    }

    // ---- Damage: siege spine, executioner's arm ----

    /// Hook in `strike_damage` and `harm_part`: a hit's damage after the siege
    /// spine and the executioner's arm. `by` is whose blow it is, if it is one.
    pub(super) fn conqueror_damage(
        &mut self,
        by: Option<(usize, &Attack)>,
        def: usize,
        target: PartId,
        dmg: i32,
    ) -> i32 {
        let dmg = self.shielded_damage(def, target, dmg);
        if dmg < 1 || !self.is_badly_hurt(def, target) {
            return dmg;
        }
        let own = self.actors[def].body.conqueror_side(Rule::Executes) == Some(RuleSide::Enemy);
        let arm = by.filter(|(att, atk)| {
            let part = self.actors[*att].body.conqueror_part(Rule::Executes);
            part.is_some_and(|(p, side)| side == RuleSide::Owner && p.id == atk.source)
        });
        if let Some((att, _)) = arm {
            let what = self.conqueror_part_name(att, Rule::Executes);
            self.tell_rule(att, Rule::Executes, format!("{what} hits twice as hard on parts below half their HP."));
        }
        dmg * if own { 2 } else { 1 } * if arm.is_some() { 2 } else { 1 }
    }

    fn shielded_damage(&mut self, def: usize, target: PartId, dmg: i32) -> i32 {
        let Some((spine, side)) = self.actors[def].body.conqueror_part(Rule::Shields).map(|(p, s)| (p.id, s)) else {
            return dmg;
        };
        if dmg < 1 || spine == target {
            return dmg;
        }
        let share = match side {
            RuleSide::Owner => 1.0 - SHIELD_SHARE,
            RuleSide::Enemy => 1.0 + SHIELD_SHARE,
        };
        if side == RuleSide::Owner {
            let what = self.conqueror_part_name(def, Rule::Shields);
            self.tell_rule(def, Rule::Shields, format!("{what} takes a third off every hit on its other parts."));
        }
        (dmg as f32 * share).round() as i32
    }

    fn is_badly_hurt(&self, idx: usize, part: PartId) -> bool {
        self.actors[idx].body.part(part).is_some_and(|p| p.hp * 2 < p.max_hp())
    }

    // ---- Strikes: claiming hand, tribute gland, mirror plate ----

    pub(super) fn conqueror_before_strike(&self, att: usize, def: usize, atk: &Attack) -> ConquerorNote {
        let hand = self.actors[att].body.conqueror_part(Rule::Claims);
        let claims = hand.is_some_and(|(p, side)| side == RuleSide::Owner && p.id == atk.source);
        ConquerorNote { limbs_down: (claims && def == 0).then(|| self.actors[def].body.limbs_down()) }
    }

    /// After every strike, by actor ids. `dealt` is None for a miss.
    pub(super) fn conqueror_after_strike(&mut self, att_id: u32, def_id: u32, dealt: Option<i32>, note: ConquerorNote) {
        let Some(dealt) = dealt.filter(|d| *d > 0) else { return };
        if let Some(down) = note.limbs_down {
            self.claim_limbs(att_id, &down);
        }
        self.pay_tribute(att_id, def_id, dealt);
        self.mirror_hit(att_id, def_id, dealt);
    }

    /// The attacker's own gland heals it; the defender's broken one heals the
    /// attacker.
    fn pay_tribute(&mut self, att_id: u32, def_id: u32, dealt: i32) {
        let side = |who: u32| self.actor(who).and_then(|a| a.body.conqueror_side(Rule::TakesTribute));
        let (own, broken) = (side(att_id) == Some(RuleSide::Owner), side(def_id) == Some(RuleSide::Enemy));
        let Some(a) = self.index_of(att_id).filter(|_| own || broken) else { return };
        let before = self.actors[a].body.total_hp().0;
        self.actors[a].body.regenerate(dealt / 2);
        let healed = self.actors[a].body.total_hp().0 - before;
        self.note_limbs(a);
        if healed < 1 {
            return;
        }
        if own {
            let what = self.conqueror_part_name(a, Rule::TakesTribute);
            self.message(format!("{what} drinks what it spilled: it heals {healed} HP."));
            let line = "It heals by half the damage its owner does to you.".to_string();
            self.tell_rule(a, Rule::TakesTribute, line);
        } else if a == 0 {
            self.message(format!("The broken tribute gland pays you instead: you heal {healed} HP."));
        }
    }

    /// Every third hit on the owner of a mirror plate falls on the attacker as
    /// well; once the plate is broken, every third hit by the owner on it.
    fn mirror_hit(&mut self, att_id: u32, def_id: u32, dealt: i32) {
        let has = |who: u32, side| {
            let body = self.actor(who).map(|a| &a.body);
            body.and_then(|b| b.conqueror_side(Rule::Mirrors)) == Some(side)
        };
        let owner = if has(def_id, RuleSide::Owner) {
            def_id
        } else if has(att_id, RuleSide::Enemy) {
            att_id
        } else {
            return;
        };
        let Some(o) = self.index_of(owner) else { return };
        let state = &mut self.actors[o].rules.conqueror;
        state.mirrored += 1;
        if !state.mirrored.is_multiple_of(MIRROR_EVERY) {
            return;
        }
        let what = self.conqueror_part_name(o, Rule::Mirrors);
        if owner == def_id {
            let line = format!("{what} throws every third hit back at whoever dealt it.");
            self.tell_rule(o, Rule::Mirrors, line);
        }
        let source = self.actors[o].name();
        let Some(v) = self.index_of(att_id) else { return };
        let Some(part) = self.working_part_by_size(v, &[]) else { return };
        let verb = if owner == def_id { "throws the hit back at" } else { "turns the hit on" };
        self.harm_part(v, part, None, dealt, source, &format!("{what} {verb}"), false);
    }

    /// A part of the actor at `idx` that works, by size, but for those in
    /// `spared`.
    pub(super) fn working_part_by_size(&mut self, idx: usize, spared: &[PartId]) -> Option<PartId> {
        let parts: Vec<(PartId, i32)> = self.actors[idx]
            .body
            .parts
            .iter()
            .filter(|p| !p.disabled && p.hp > 0 && !spared.contains(&p.id))
            .map(|p| (p.id, p.def.size.max(1)))
            .collect();
        let total: i32 = parts.iter().map(|(_, size)| size).sum();
        if total < 1 {
            return None;
        }
        let mut roll = self.rng.range(1, total);
        let hit = parts.into_iter().find(|(_, size)| {
            roll -= size;
            roll <= 0
        });
        hit.map(|(id, _)| id)
    }

    // ---- The oath crown ----

    /// Whether an oath binds the actor: its enemy's crown, or its own broken
    /// one.
    fn under_oath(&self, idx: usize) -> bool {
        self.actors[idx].body.conqueror_side(Rule::BindsByOath) == Some(RuleSide::Enemy)
            || self.conqueror_against(idx, Rule::BindsByOath).is_some_and(|(_, side)| side == RuleSide::Owner)
    }

    /// Hook in `strike_with`: remember what a part under oath struck with.
    pub(super) fn note_sworn_strike(&mut self, idx: usize, part: PartId) {
        if !self.under_oath(idx) {
            return;
        }
        let turn = self.turns_of(&self.actors[idx]);
        let sworn = &mut self.actors[idx].rules.sworn_strikes;
        sworn.retain(|s| s.turn + 1 >= turn && s.part != part);
        sworn.push(SwornStrike { part, turn });
        if let Some((o, RuleSide::Owner)) = self.conqueror_against(idx, Rule::BindsByOath).filter(|_| idx == 0) {
            let what = self.conqueror_part_name(o, Rule::BindsByOath);
            let line = format!("{what} binds you: you can't attack with the same part two turns in a row.");
            self.tell_rule(o, Rule::BindsByOath, line);
        }
    }

    /// Whether the actor may not attack with this part now: it did so last
    /// turn, and an oath binds it.
    pub(super) fn oath_bars(&self, who: &Actor, part: PartId) -> bool {
        let now = self.turns_of(who);
        who.rules.sworn_strikes.iter().any(|s| s.part == part && s.turn + 1 == now)
            && self.index_of(who.id).is_some_and(|i| self.under_oath(i))
    }

    /// Why the player can't attack with this part now, if an oath bars it.
    pub(super) fn oath_refusal(&self, part: PartId) -> Option<String> {
        let name = self.player().body.part(part)?.name();
        self.oath_bars(self.player(), part)
            .then(|| format!("The oath crown binds you: your {name} attacked last turn."))
    }

    /// Why a bump of the player's comes to nothing.
    pub(super) fn no_bump_reason(&self) -> String {
        let attacks = self.player().body.attacks();
        if attacks.iter().any(|a| self.oath_bars(self.player(), a.source)) {
            return "The oath crown binds you: everything you could attack with attacked last turn.".to_string();
        }
        "You have nothing to attack with.".to_string()
    }

    // ---- The leash tendril ----

    /// Hook in `player_action_cost`: on a leash, no step leads further from
    /// its owner than `LEASH_TILES`. It takes hold once the player is that
    /// near.
    pub(super) fn leash_refuses_player(&mut self, action: &Action) -> Option<Result<Option<i32>, String>> {
        let (o, _) = self.conqueror_against(0, Rule::Leashes).filter(|(_, side)| *side == RuleSide::Owner)?;
        let (me, owner) = (self.player().pos, self.actors[o].pos);
        if distance(me, owner) > LEASH_TILES {
            return None;
        }
        let to = match *action {
            Action::Move(dx, dy) => {
                let to = (me.0 + dx, me.1 + dy);
                (self.actor_at(to).is_none() && self.can_step(0, to)).then_some(to)
            }
            Action::Leap { dx, dy } => {
                let (range, _) = self.leap_wait(self.player())?;
                self.leap_landing(dx, dy, range)
            }
            Action::WallStep { dx, dy } => self.behind_wall(0, (dx.signum(), dy.signum())),
            _ => None,
        }?;
        if distance(to, owner) <= LEASH_TILES {
            return None;
        }
        let what = self.conqueror_part_name(o, Rule::Leashes);
        Some(Err(format!("{what} holds you: you can't get more than {LEASH_TILES} tiles away.")))
    }

    fn tick_leash(&mut self, idx: usize) {
        let a = &self.actors[idx];
        let trips = a.body.conqueror_side(Rule::Leashes) == Some(RuleSide::Enemy);
        if trips && self.turns_of(a).is_multiple_of(TRIP_EVERY) {
            self.actors[idx].energy -= TURN;
            let line = format!("The broken leash trips {}: it loses a turn.", self.object(idx));
            self.message(line);
        }
    }

    /// Hook at the end of each of an actor's own turns. The last of them, as
    /// it may be the actor's end.
    pub(super) fn tick_conqueror(&mut self, idx: usize) {
        if idx == 0 || self.state != RunState::Playing {
            return;
        }
        self.tick_leash(idx);
        self.tick_claims(idx);
    }

    /// Sidebar lines for what binds the player now.
    pub(super) fn conqueror_lines(&self) -> Vec<String> {
        let mut out = Vec::new();
        for (i, a) in self.actors.iter().enumerate().skip(1) {
            let body = &self.player().body;
            let limbs = a.rules.conqueror.claimed.iter().filter_map(|id| body.part(*id));
            out.extend(limbs.map(|p| format!("Your {} fights for {}", p.name(), self.object(i))));
            let owner = |rule| a.body.conqueror_side(rule) == Some(RuleSide::Owner) && self.hostile(a, self.player());
            if owner(Rule::Leashes) && distance(a.pos, self.player().pos) <= LEASH_TILES {
                out.push(format!("On a leash: {LEASH_TILES} tiles at most"));
            }
            if owner(Rule::BindsByOath) {
                out.push("Under oath: no part attacks two turns in a row".to_string());
            }
        }
        out
    }
}

#[cfg(test)]
mod tests;
