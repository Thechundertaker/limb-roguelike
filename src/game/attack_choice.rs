//! Hit chances, attack previews and the blows of a bump.

use super::*;

impl Game {
    /// Evasion including the speed gap: 1 evasion per 10 points of speed the
    /// defender has over the attacker (GUESS from the design doc), less
    /// `MUDDY_EVASION` a point of Muddy on the defender.
    pub fn effective_evasion(&self, attacker: &Actor, defender: &Actor) -> i32 {
        let mud = crate::status::MUDDY_EVASION * self.status_power(defender, crate::status::StatusKind::Muddy);
        defender.body.evasion() - mud + (self.actor_speed(defender) - self.actor_speed(attacker)) / 10
    }

    /// Chance for one attack to land. Aiming at a part uses that part's size
    /// instead of the whole creature's.
    pub fn chance(&self, attacker: &Actor, attack: &Attack, defender: &Actor, aim: Option<PartId>) -> i32 {
        let size = aim.and_then(|id| defender.body.part(id)).map_or(defender.body.size_class(), |p| p.def.size);
        let mut evasion = self.effective_evasion(attacker, defender);
        if attack.range.is_some() {
            evasion += defender.body.ranged_evasion();
        }
        if attacker.body.size_class() <= 1 {
            evasion += defender.body.small_evasion();
        }
        // creature batch 2: +2 on the first strike out of a burrow.
        let accuracy = attack.accuracy - self.accuracy_penalty(attacker) + self.burst_accuracy_bonus(attacker);
        let accuracy = accuracy + self.item_accuracy_bonus(attacker, attack, defender); // item hits: flail vs shield
        let accuracy = accuracy + self.fed_accuracy(attacker, defender);
        hit_chance(accuracy, evasion, size, attack.size)
    }

    /// Every attack `attacker` has against `defender`, with hit chances for
    /// an unaimed swing.
    pub fn attack_previews(&self, attacker: &Actor, defender: &Actor) -> Vec<AttackPreview> {
        attacker
            .body
            .attacks()
            .into_iter()
            .map(|a| {
                let chance = self.chance(attacker, &a, defender, None);
                AttackPreview { attack: a, chance }
            })
            .collect()
    }

    /// Average damage `atk` (made by `attacker`) does to `defender`
    /// before the hit roll: its average damage times the element
    /// multiplier of the defender's net affinity (elemental damage handoff,
    /// section 10). Armour is ignored, as before. Below 0 when the hit
    /// would heal. In a fight that drags on it is at least `least_damage`.
    /// Rolls nothing. The AI's "damage vs this defender"
    /// helper, so creatures pick their better element.
    pub fn damage_vs(&self, attacker: &Actor, defender: &Actor, atk: &Attack) -> f32 {
        let avg = atk.average_damage();
        let hit = match self.strike_element(attacker, atk) {
            Some(e) => avg * defender.body.net_affinity().damage_multiplier(e),
            None => avg,
        };
        match self.least_damage() {
            least @ 1.. if atk.damage.1 > 0 => hit.max(least as f32),
            _ => hit,
        }
    }

    /// Expected damage of each preview against `defender` (`damage_vs`
    /// times the hit chance in percent), in preview order.
    pub fn preview_values(&self, attacker: &Actor, defender: &Actor, previews: &[AttackPreview]) -> Vec<f32> {
        previews.iter().map(|p| self.damage_vs(attacker, defender, &p.attack) * p.chance as f32).collect()
    }

    /// Index of the attack with the best expected damage against
    /// `defender` (with its element multiplier, `damage_vs`).
    pub fn best_attack(&self, attacker: &Actor, defender: &Actor) -> Option<usize> {
        let previews = self.attack_previews(attacker, defender);
        let values = self.preview_values(attacker, defender, &previews);
        values.iter().enumerate().max_by(|(_, a), (_, b)| a.total_cmp(b)).map(|(i, _)| i)
    }

    /// The attacks a bump makes, as indices into the attacker's
    /// `Body::attacks()`, in the order they are rolled (playtest notes
    /// 2026-12-11): every upper limb attacks, plus half the lower limbs
    /// rounded down (3 legs: 1 joins). Each limb uses the best attack on it
    /// (an appendage on it, or the limb itself), and the lower limbs that
    /// join are the ones with the best attacks. Limbs with no attack sit it
    /// out. Each head's best attack (a bite, a headbutt) always joins too
    /// (Chig, 2026-12-11; every head, not just the best, since batch 3). GUESS: if nothing joins (say hands sitting
    /// straight on a headless torso), the body makes its single best attack
    /// instead.
    pub fn bump_attacks(&self, attacker: &Actor, defender: &Actor) -> Vec<usize> {
        let body = &attacker.body;
        let previews = self.attack_previews(attacker, defender);
        let values = self.preview_values(attacker, defender, &previews);
        let expected = |i: usize| values[i];
        // The limb each attack belongs to: the attacking part itself if it
        // is a limb, else the limb it sits on.
        let limb_of = |src: PartId| -> Option<PartId> {
            let part = body.part(src)?;
            if part.category() == Category::Limb {
                return Some(src);
            }
            body.parent(src).filter(|l| l.category() == Category::Limb).map(|l| l.id)
        };
        // Best attack per limb, keeping body order.
        let mut per_limb: Vec<(PartId, usize)> = Vec::new();
        for (i, p) in previews.iter().enumerate() {
            let Some(limb) = limb_of(p.attack.source) else { continue };
            match per_limb.iter_mut().find(|(l, _)| *l == limb) {
                Some(entry) if expected(i) > expected(entry.1) => entry.1 = i,
                Some(_) => {}
                None => per_limb.push((limb, i)),
            }
        }
        let is_upper = |limb: PartId| body.part(limb).is_some_and(|l| l.pos == LimbPos::Upper);
        let lower_count = body
            .parts
            .iter()
            .filter(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower && p.works())
            .count();
        let mut out: Vec<usize> = per_limb.iter().filter(|(l, _)| is_upper(*l)).map(|(_, i)| *i).collect();
        let mut lower: Vec<usize> = per_limb.iter().filter(|(l, _)| !is_upper(*l)).map(|(_, i)| *i).collect();
        // Best lower attacks first; a stable sort keeps body order on ties.
        lower.sort_by(|a, b| expected(*b).total_cmp(&expected(*a)));
        out.extend(lower.into_iter().take(lower_count / 2));
        // group D2: every head's best attack joins (a cerberus bites three
        // times).
        out.extend(self.head_attacks_d2(body, &previews, &values));
        // group A: every extra's own attack joins too (tusks, horns, a tail).
        let extra = |src: PartId| body.part(src).is_some_and(|p| p.category() == Category::Extra);
        out.extend(previews.iter().enumerate().filter(|(_, p)| extra(p.attack.source)).map(|(i, _)| i));
        // Player abilities: a one-shot part on Disabled, or keyed and not armed, sits out.
        // So does one that an oath bars.
        let sits_out = |i: usize| {
            let part = previews[i].attack.source;
            self.bump_skips_part(attacker, part) || self.oath_bars(attacker, part)
        };
        out.retain(|i| !sits_out(*i));
        if out.is_empty() {
            out.extend(self.best_attack(attacker, defender).filter(|i| !sits_out(*i)));
        }
        out
    }

    /// Make every attack of a bump (`bump_attacks`), each rolling its own
    /// hit and target. Stops early if the defender dies.
    pub(super) fn bump(&mut self, att: usize, def: usize) -> bool {
        let attacks = self.bump_attacks(&self.actors[att], &self.actors[def]);
        if attacks.is_empty() {
            return false;
        }
        let (att_id, def_id) = (self.actors[att].id, self.actors[def].id);
        // Indices can shift if a part changes, so follow the attacking part.
        let sources: Vec<PartId> = {
            let all = self.actors[att].body.attacks();
            self.note_swing_speed(att, attacks.iter().map(|i| &all[*i])); // item hits: Swift
            attacks.iter().map(|i| all[*i].source).collect()
        };
        // group A: a charge adds to the first hit; a knockback ends the bump.
        let mut charge = self.start_charge(att);
        for src in sources {
            if self.state != RunState::Playing {
                break;
            }
            let (Some(a), Some(d)) = (self.index_of(att_id), self.index_of(def_id)) else { break };
            let Some(i) = self.actors[a].body.attacks().iter().position(|x| x.source == src) else { continue };
            if !self.bump_strike(a, d, i, &mut charge) {
                break;
            }
        }
        true
    }
}
