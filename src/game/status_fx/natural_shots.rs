//! On-hit effects and natural ranged attacks.

use super::*;

impl Game {
    /// Hook in `strike` once a hit has done damage (before any part comes
    /// off): sleepers wake, bites and blows pass on statuses, and a root
    /// scream goes off on the first hit.
    pub(in crate::game) fn on_hit_effects(&mut self, att: usize, def: usize, atk: &Attack, target: PartId) {
        self.wake_sleeper(def);
        let by_head = self.actors[att].body.part(atk.source).is_some_and(|p| p.category() == Category::Head);
        self.inflict_by_strike(att, def, atk, target);
        self.element_status_on_hit(att, def, atk, target);
        self.item_on_hit(att, def, atk, target); // item hits: on-hit affixes, leeching, bleeding edge
        if atk.range.is_none() {
            let (att_src, def_src) = (self.actors[att].name(), self.actors[def].name());
            for (part, name, e) in effects(&self.actors[att].body) {
                if let ExtraEffect::BiteInflict(i) = e {
                    if by_head && atk.damage_type == DamageType::Sharp {
                        let i = self.inflict_from_part(att, part, i);
                        let cause = self.cause(att, name);
                        self.inflict(def, i, att_src, &cause, Some(target));
                    }
                }
            }
            for (part, name, e) in effects(&self.actors[def].body) {
                let i = match e {
                    ExtraEffect::OnBitten(i) if by_head => i,
                    ExtraEffect::OnStruck(i) => i,
                    _ => continue,
                };
                let i = self.inflict_from_part(def, part, i);
                let cause = self.cause(def, name);
                if self.inflict(att, i, def_src, &cause, None) {
                    self.fire_status_landed(def, part, att); // extras pass: a fire extra's status
                }
            }
        }
        for (part, name, e) in effects(&self.actors[def].body) {
            let ExtraEffect::ScreamWhenHit(i) = e else { continue };
            if self.actors[def].status.spent.contains(&part) {
                continue;
            }
            self.actors[def].status.spent.push(part);
            let i = self.inflict_from_part(def, part, i);
            self.message(format!("{} lets out a terrible scream!", self.actors[def].owned(name)));
            let cause = self.cause(def, name);
            let source = self.actors[def].name();
            let me = self.actors[def].pos;
            for h in self.hostiles_of(def) {
                if distance(self.actors[h].pos, me) <= 1 {
                    self.inflict(h, i, source, &cause, None);
                }
            }
        }
    }

    // ---- Natural ranged attacks ----

    /// Why `who` can't use the natural ranged `attack` right now (it is
    /// recharging), or None. None for attacks that aren't natural.
    pub fn natural_unready(&self, who: &Actor, attack: &Attack) -> Option<String> {
        if attack.weapon.is_some() {
            return None;
        }
        let r = natural_def(&who.body, attack.source)?;
        // Player abilities: a carried rock fires a recharging boulder hurl.
        if self.boulder_hurl_has_rock(who, attack.source) {
            return None;
        }
        let (ammo, cooldown) = who.status.charge(attack.source, r.charges);
        (ammo == 0).then(|| format!("Recharging ({}).", turns_text(cooldown)))
    }

    /// " (2 left)", " (ready in 3)" or "" for a natural ranged part, for
    /// menu labels.
    pub fn charge_note(&self, who: &Actor, part: PartId) -> String {
        let Some(r) = natural_def(&who.body, part) else { return String::new() };
        match who.status.charge(part, r.charges) {
            (0, cd) => format!(" (ready in {cd})"),
            (n, _) if r.charges > 1 => format!(" ({n} left)"),
            _ => String::new(),
        }
    }

    /// Fire the natural ranged attack of part `part` of the actor at `att`
    /// at the actor at `def`. The caller checks range and sight. A shot
    /// with damage strikes like any other; a status-only shot (a web)
    /// rolls to hit the same way. A hit passes on the shot's status.
    pub(crate) fn fire_natural(&mut self, att: usize, def: usize, part: PartId) -> Result<(), String> {
        // Creature batch 3: a telekinesis part flings what lies near.
        if let Some(done) = self.fire_telekinesis(att, def, part) {
            return done;
        }
        let r = natural_def(&self.actors[att].body, part).ok_or("You can't make that shot.")?;
        self.load_carried_rock(att, part); // player abilities: boulder hurl reload
        let attack = self.actors[att]
            .body
            .ranged_attacks()
            .into_iter()
            .find(|a| a.source == part && a.weapon.is_none())
            .ok_or("You can't make that shot.")?;
        if let Some(why) = self.natural_unready(&self.actors[att], &attack) {
            return Err(why);
        }
        let d = distance(self.actors[att].pos, self.actors[def].pos);
        let chance =
            ranged_chance(self.chance(&self.actors[att], &attack, &self.actors[def], None), r.range.falloff, d);
        self.actors[att].status.use_charge(part, r.charges, r.recharge);
        self.mark_fought(att); // review 3: a shot is no standing still
        let att_id = self.actors[att].id;
        let source = self.actors[att].name();
        let cause = self.cause(att, attack.source_name);
        // Line of fire: a creature in the way may take the shot instead.
        let hit_id = if r.damage.1 > 0 {
            let (victim, dealt) = self.fly_at(att, def, &attack, chance);
            dealt.map(|_| victim)
        } else {
            let (victim, hit, chance) = match self.intercept(att, def, &attack) {
                Some((b, c)) => {
                    self.note_in_the_way(b);
                    (b, true, c)
                }
                None => (def, self.rng.percent(chance), chance),
            };
            let player = self.actors[att].is_player();
            let subject = self.subject(att);
            let object = self.object(victim);
            let verb = if player { attack.verb.to_string() } else { third_person(attack.verb) };
            let how = match (hit, player) {
                (true, true) => "hit",
                (true, false) => "hits",
                (false, true) => "miss",
                (false, false) => "misses",
            };
            let its = if player { "your" } else { "its" };
            self.message(format!(
                "{subject} {} {object} with {its} {} and {how} ({chance}%).",
                toward(&verb),
                attack.source_name
            ));
            self.cue_shot(att, &attack);
            self.cue_blow(
                att,
                victim,
                &attack,
                attack.element,
                if hit { cues::Outcome::Landed } else { cues::Outcome::Miss },
            );
            let victim_id = self.actors[victim].id;
            if hit {
                self.provoke(victim_id, att_id, true);
            }
            hit.then_some(victim_id)
        };
        if let (Some(i), Some(v)) = (r.inflict, hit_id.and_then(|id| self.index_of(id))) {
            if let Some(a) = self.index_of(att_id) {
                let i = self.inflict_from_part(a, part, i);
                self.inflict(v, i, source, &cause, None);
            }
        }
        // Extras pass: a fire shot that hit is a fire hit; each use may put
        // the extra's own downside status on the shooter.
        self.elements_after_shot(att_id, part, hit_id);
        self.rules_after_shot(att_id, part, hit_id); // creature rules: tongue pull, hex, swell
        Ok(())
    }

    /// Next to its target, a creature bites (bumps) instead of shooting
    /// whenever its bump is worth at least as much as the shot (Chig
    /// 2026-12-16: "if a melee is better than a ranged attack it should do
    /// that always"). Both sides are expected damage this turn: the bump's
    /// attacks (`bump_attacks`) times their hit chances, against the shot's
    /// average damage plus the status it carries (valued in damage by the
    /// extras point formula's `StatusRates`) times its hit chance.
    pub(crate) fn melee_beats_shot(&self, idx: usize, t: usize, shot: &Attack, inflict: Option<Inflict>) -> bool {
        let (me, target) = (&self.actors[idx], &self.actors[t]);
        if distance(me.pos, target.pos) != 1 {
            return false;
        }
        let previews = self.attack_previews(me, target);
        let melee: f32 = self
            .bump_attacks(me, target)
            .iter()
            .map(|i| self.damage_vs(me, target, &previews[*i].attack) * previews[*i].chance as f32 / 100.0)
            .sum();
        if melee <= 0.0 {
            return false;
        }
        let rates = crate::creatures::points::StatusRates::DEFAULT;
        let status = inflict.map_or(0.0, |i| crate::creatures::points::pt_inflict_value(&i, &rates));
        let hit = self.chance(me, shot, target, None) as f32 / 100.0;
        melee >= (self.damage_vs(me, target, shot) + status) * hit
    }

    /// Fire a natural ranged attack at the actor at `t` when one is ready
    /// and `t` is in range and in sight. A status-only shot isn't wasted
    /// on a target that already has that status for 2 or more turns. True
    /// if it fired (the turn is used).
    pub(in crate::game) fn enemy_try_ranged(&mut self, idx: usize, t: usize) -> bool {
        // Creature batch 3: telekinesis, when something lies within reach.
        if self.enemy_telekinesis(idx, t) {
            return true;
        }
        let me = &self.actors[idx];
        let target = &self.actors[t];
        let d = distance(me.pos, target.pos);
        if d > self.actor_vision(me) || !self.map.line_of_sight(me.pos, target.pos) {
            return false;
        }
        for atk in me.body.ranged_attacks().into_iter().filter(|a| a.weapon.is_none()) {
            let Some(r) = natural_def(&me.body, atk.source) else { continue };
            if !r.range.contains(d) || self.natural_unready(me, &atk).is_some() {
                continue;
            }
            let pointless = r.damage.1 == 0
                && r.inflict
                    .is_some_and(|i| target.status.get(i.kind).is_some_and(|s| s.turns >= 2 && s.power >= i.power));
            if pointless || self.melee_beats_shot(idx, t, &atk, r.inflict) {
                continue;
            }
            return self.fire_natural(idx, t, atk.source).is_ok();
        }
        false
    }
}
