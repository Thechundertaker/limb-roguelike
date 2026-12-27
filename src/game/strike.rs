//! One blow: whether it hits, where, and for how much.

use super::*;

impl Game {
    /// Record a combat event (dealt or took damage) for one part of an
    /// actor, telling the player when one of theirs grows its acceptance
    /// slot (at 50%) or becomes fully accepted.
    pub(super) fn note_event(&mut self, idx: usize, part: PartId) {
        let actor = &mut self.actors[idx];
        let had_slot: Vec<PartId> = actor.body.parts.iter().filter(|p| p.accepted_slot).map(|p| p.id).collect();
        let filled = actor.body.record_event(part);
        if !actor.is_player() {
            return;
        }
        let grew: Vec<PartId> =
            actor.body.parts.iter().filter(|p| p.accepted_slot && !had_slot.contains(&p.id)).map(|p| p.id).collect();
        for id in grew {
            let Some(p) = self.actors[idx].body.part(id) else { continue };
            let name = p.name();
            self.message(format!("Your {name} is half accepted: it grows an extra slot."));
            self.cue_own(Sound::Change(Change::HalfAccepted));
        }
        for id in filled {
            let Some(p) = self.actors[idx].body.part(id) else { continue };
            let name = p.name();
            if p.category() == Category::Appendage {
                self.message(format!("Your {name} is fully accepted: +10% efficiency."));
            } else {
                self.message(format!("Your {name} is fully accepted."));
            }
            self.cue_own(Sound::Change(Change::Accepted));
        }
    }
}

impl Game {
    /// Resolve one melee attack. `attack` indexes the attacker's
    /// `Body::attacks()`.
    pub(super) fn attack(&mut self, att: usize, def: usize, attack: usize, aim: Option<PartId>) {
        let Some(atk) = self.actors[att].body.attacks().into_iter().nth(attack) else { return };
        self.note_swing_speed(att, [&atk]); // item hits: Swift
        let chance = self.chance(&self.actors[att], &atk, &self.actors[def], aim);
        self.mark_attack(att);
        let before = self.melee_before(att, def);
        let ids = (self.actors[att].id, self.actors[def].id);
        let dealt = self.strike(att, def, &atk, aim, chance);
        self.after_melee(before, &atk, dealt);
        self.strike_twice(ids.0, ids.1, &atk, aim, chance);
        self.natural_sweep(ids.0, ids.1, &atk); // creature batch 2 (rulesa): sweep
        self.item_sweep(ids.0, ids.1, &atk); // item hits: scythe
    }

    /// Roll one attack at `chance` and apply the hit: armour, sever,
    /// blunt spillover, acceptance, destruction. Melee and ranged attacks
    /// both land here. Returns None on a miss, else the damage dealt (after
    /// armour).
    pub(crate) fn strike(
        &mut self,
        att: usize,
        def: usize,
        atk: &Attack,
        aim: Option<PartId>,
        chance: i32,
    ) -> Option<i32> {
        self.strike_with(att, def, atk, aim, chance, None)
    }

    /// `strike` with the hit roll already made when `rolled` is set (line
    /// of fire rolls a blocker's hit itself).
    pub(super) fn strike_with(
        &mut self,
        att: usize,
        def: usize,
        atk: &Attack,
        aim: Option<PartId>,
        chance: i32,
        rolled: Option<bool>,
    ) -> Option<i32> {
        if self.actors[def].at_ease() {
            return None; // no stray blow or shot reaches the Sergeant
        }
        let ids = (self.actors[att].id, self.actors[def].id);
        let at = self.actors[def].pos; // it may not live to be asked
        self.mark_fought(att); // review 3: no standing still this turn
        self.note_sworn_strike(att, atk.source);
        self.reveal_disguise(ids.0); // tier 3 batch: a rakshasa that attacks shows itself
        let statue = self.actors[def].rules.statue;
        let hive = self.hive_home(att, def);
        let calm = self.calm_room(&self.actors[att], &self.actors[def]);
        let prev = self.begin_item_strike(att, def, atk); // item hits: the striking item, Loud
        let notes = self.rules_before_strike(att, def, atk);
        let dealt = self.resolve_strike(att, def, atk, aim, chance, rolled);
        // Creature rules: burrow bonus, brood, swell, eye for an eye.
        self.rules_after_strike(ids.0, ids.1, atk, dealt, notes);
        // player stealth: disguise drops
        self.stealth_after_strike(ids.0, ids.1, dealt.is_some());
        // Hive: who hears it. Workshop: who wakes, also if the blow killed.
        if let Some(room) = hive.filter(|_| dealt.is_some_and(|d| d > 0)) {
            self.hive_alarm(room);
        }
        // Paradise: whose peace it breaks, also if the blow killed.
        if let Some(room) = calm.filter(|_| dealt.is_some()) {
            self.turn_room(room);
        }
        if statue && dealt.is_some() {
            self.wake_statues(at);
        }
        if dealt.is_some() {
            // tier 3 batch: ... and one that is hit (normally done in `resolve_strike`)
            self.reveal_disguise(ids.1);
            // Whoever is hit fights whoever hit it.
            self.provoke(ids.1, ids.0, atk.range.is_some());
            // allies: what you hit or what hit you
            self.ally_note_hit(ids.0, ids.1);
            // Extras pass: a fire attack douses the target's fire-bane extras.
            self.elements_after_strike(ids.0, ids.1, atk);
            // Creature rules: knockback, grabs, snatch, sticky hide.
            self.rules_after_hit(ids.0, ids.1, atk);
            // Item hits: bolas, net.
            self.item_after_landed_hit(ids.0, ids.1, atk);
        }
        // Creature batch 3: the blow's element counted for rise again.
        self.rules.rl3.blow = None;
        if let Some(d) = dealt {
            self.split_creature(ids.1, atk, d); // creature batch 3 oddities: a sharp hit splits an ooze
            self.hatch_when_struck(ids.1, d);
        }
        self.end_item_strike(prev);
        if dealt.is_some() && atk.damage.1 > 0 {
            self.spend_static_charge(ids.0, ids.1, at);
        }
        dealt
    }

    /// `strike` without the attacking part's on-hit effects.
    pub(super) fn resolve_strike(
        &mut self,
        att: usize,
        def: usize,
        atk: &Attack,
        aim: Option<PartId>,
        chance: i32,
        rolled: Option<bool>,
    ) -> Option<i32> {
        let player_attacking = self.actors[att].is_player();
        let att_name = self.actors[att].name();
        let def_owner = self.owner(def);
        let whose = |part: &str| format!("{def_owner} {part}");
        let subject = self.subject(att);
        let (verb, aimed) = self.attack_verbs(att, atk);
        let with = format!(" with {} {}", if player_attacking { "your" } else { "its" }, atk.source_name);

        if self.hesitates(att, def, atk) {
            return None;
        }
        if !rolled.unwrap_or_else(|| self.rng.percent(chance)) {
            let target = aim.and_then(|id| self.actors[def].body.part(id)).map(|p| whose(p.name()));
            let object = target.unwrap_or_else(|| self.object(def));
            let miss = if player_attacking { "miss" } else { "misses" };
            self.message(format!("{subject} {} {object}{with} and {miss} ({chance}%).", aimed));
            self.note_hit(def, None, HitKind::Miss);
            self.cue_blow(att, def, atk, atk.element, cues::Outcome::Miss);
            return None;
        }
        // Creature rules: a hit may pass through an incorporeal body.
        if self.rules_before_hit(att, def, atk) {
            self.cue_blow(att, def, atk, atk.element, cues::Outcome::Miss);
            return None;
        }
        // Item generation: a held shield or Deflecting gear stops a shot.
        if self.gear_blocks_shot(att, def, atk) {
            self.cue_blow(att, def, atk, atk.element, cues::Outcome::Shield);
            return None;
        }
        // Tier 3 batch: a rakshasa that is hit shows itself before the hit
        // lands, so one this hit kills dies as itself.
        let def_id = self.actors[def].id;
        self.reveal_disguise(def_id);

        let target = self.strike_target(att, def, atk, aim);
        // Reactive extras (group B): a decoy tail takes the hit, loose
        // skin and the like soak some of it.
        if self.shed_decoy(att, def, target) {
            return Some(0);
        }
        let dmg = self.strike_damage(att, def, atk, target);
        let element = self.strike_element(&self.actors[att], atk);
        self.rules.rl3.blow = element; // creature batch 3: a kill by it may stop rise again
        let hit = self.elem_hit_damage(def, element, dmg);
        // Not an attack meant to do no damage (a web).
        let (dmg, mends) = if atk.damage.1 > 0 { self.at_least(hit) } else { hit };
        let elem_word = element.map_or(String::new(), |e| format!(" {}", e.name()));
        if let (Some(e), Some(mends)) = (element, mends) {
            let part_name = self.actors[def].body.part(target).map_or("", |p| p.name());
            let owner = if self.actors[def].is_player() { "your" } else { "its" };
            self.message(format!("{subject} {verb} {}{with} ({chance}%).", whose(part_name)));
            self.note_hit(def, Some(target), HitKind::Mended(mends));
            self.cue_blow(att, def, atk, element, cues::Outcome::Landed);
            let line = self.elem_mend(def, target, e, mends, &format!("{owner} {part_name}"));
            self.message(line);
            return Some(0);
        }
        let body = &self.actors[def].body;
        let part = body.part(target).unwrap();
        let part_name = part.name();
        let max_hp = part.max_hp();

        // Sharp: a hit that gets through may cut a hurt part clean off.
        // Nothing carries over anywhere. A hit that armor stops (0 damage)
        // can't sever. GUESS.
        if atk.damage_type == DamageType::Sharp && dmg > 0 {
            let chance_sever = self.sever_chance(att, atk, &self.actors[def].body, target);
            if chance_sever > 0.0 && self.rng.range(1, 10_000) as f32 <= chance_sever * 100.0 {
                self.message(format!(
                    "{subject} {verb} {}{with} and the sever roll hits ({chance}% to hit, {chance_sever:.1}% to sever): sliced clean off!",
                    whose(part_name)
                ));
                self.note_hit(def, Some(target), HitKind::Severed);
                self.cue_blow(att, def, atk, element, cues::Outcome::Landed);
                self.cue_voice(def, Moment::Hurt);
                self.note_attack(att, atk);
                self.on_hit_effects(att, def, atk, target);
                let thief = self.thief_before_sever(att, def, target); // creature batch 3: limb thief
                self.cut(def, target, att_name, Cut::Sever);
                self.steal_limb(thief); // creature batch 3: limb thief
                return Some(dmg);
            }
        }

        let spill = self.blunt_spill(def, target, atk, dmg);
        let spill_text = self.spill_text(def, spill);
        self.message(format!(
            "{subject} {verb} {}{with} for {dmg}{elem_word}{spill_text} ({chance}%).",
            whose(part_name)
        ));
        self.note_hit(def, Some(target), HitKind::Hurt(dmg));
        // An attack meant to do no damage (a web, a sticky spit) isn't stopped.
        let stopped = dmg == 0 && atk.damage.1 > 0;
        self.cue_blow(att, def, atk, element, if stopped { cues::Outcome::Armour } else { cues::Outcome::Landed });
        self.corrode_gear(att, def, atk, target); // creature batch 3: a corroding bite eats armour
        self.spill_water_bowl(def, target);
        if dmg == 0 {
            return Some(0);
        }

        self.cue_cry(def, dmg, max_hp);
        self.actors[def].body.damage(target, dmg);
        self.note_attack(att, atk);
        self.note_event(def, target);
        if let Some((h, n)) = spill {
            self.actors[def].body.damage(h, n);
            self.note_event(def, h);
        }
        let dead = |g: &Game, id: PartId| g.actors[def].body.is_spent(id);
        if !dead(self, target) && !spill.is_some_and(|(h, _)| dead(self, h)) {
            self.note_limbs(def);
            self.shudder(def, target, spill.map(|(h, _)| h));
        }
        self.on_hit_effects(att, def, atk, target);
        // A part at 0 HP is destroyed (the player's limbs hold on longer,
        // `Body::is_spent`): no intact part, no mulch. Parts
        // beyond it fall off intact. If the blunt spillover destroys the
        // holder, a target that also hit 0 HP is destroyed with it.
        if let Some((h, _)) = spill.filter(|(h, _)| dead(self, *h)) {
            self.cut(def, h, att_name, Cut::Destroy);
        } else if dead(self, target) {
            let how = self.item_destroys_or_severs(att, def, target); // item hits: Severing
            self.cut(def, target, att_name, how);
        }
        Some(dmg)
    }

    /// Where it lands: the aimed part, or a random part weighted by
    /// size. A melee blow passes the player's disabled limbs by; a shot
    /// may still land on one.
    fn strike_target(&mut self, att: usize, def: usize, atk: &Attack, aim: Option<PartId>) -> PartId {
        let body = &self.actors[def].body;
        let in_reach = |p: &Part| atk.range.is_some() || !p.disabled;
        let aim = aim.filter(|id| body.part(*id).is_none_or(in_reach));
        let mut target = match aim {
            Some(id) => id,
            None => {
                let total: i32 = body.parts.iter().filter(|p| in_reach(p)).map(|p| p.def.size).sum();
                let mut roll = self.rng.range(1, total.max(1));
                body.parts
                    .iter()
                    .filter(|p| in_reach(p))
                    .find(|p| {
                        roll -= p.def.size;
                        roll <= 0
                    })
                    .map_or(target_fallback(body), |p| p.id)
            }
        };
        // The torso may throw itself in the way of any hit, aimed or not
        // (Chig, 2026-12-11). The chance is the torso's own `redirect`; a
        // hit on a head goes to the head's own torso at double the chance,
        // at most 95% (see `Body::redirect_for`).
        if let Some((torso, redirect)) = body.redirect_for(target) {
            if torso != target && self.rng.percent(redirect) {
                target = torso;
            }
        }
        // Tier 3 batch: a hit on a dullahan's head-holding hand may land
        // on the head it carries.
        target = self.hit_held_head(def, target);
        // creature batch 2 (rulesa): from inside a worm, only its segment is hit.
        if let Some(seg) = self.target_inside_worm(att, def) {
            target = seg;
        }
        target
    }

    /// The damage of a hit on `target` after armour, statuses and rot,
    /// before elements.
    fn strike_damage(&mut self, att: usize, def: usize, atk: &Attack, target: PartId) -> i32 {
        let soak = self.reactive_soak(def, target, atk);
        // creature batch 2 (rulesa): bone-crusher ignores some of every armour source.
        let armor = self.actors[def].body.protection(target)
            + soak
            + self.actors[def].body.typed_protection(target, atk.damage_type);
        let armor = armor - self.armour_pierced(att, atk, armor);
        let armor = self.armour_after_item_pierce(att, atk, armor); // item hits: ignore protection
        let from_items = self.item_bonus_damage(att, def, target, atk); // item hits: savage, banes...
        let bonus = from_items + self.fury_on_hit(att, atk); // boss gimmicks
        let roll = self.rng.range(atk.damage.0, atk.damage.1);
        let roll = self.fed_damage(&self.actors[att], &self.actors[def], roll);
        let dmg = (roll + bonus - armor).max(0);
        // weakened, exposed
        let dmg = self.damage_after_statuses(att, def, atk, dmg);
        // Elements: a rotting part takes more from every hit (with Exposed,
        // so not for a 0-0 attack), then the element multiplier.
        let dmg = if atk.damage.1 > 0 { dmg + self.rot_damage_bonus(def, target) } else { dmg };
        self.conqueror_damage(Some((att, atk)), def, target, dmg)
    }

    /// Blunt: the part the target hangs from takes 10% too (rounded up).
    /// A torso hanging from a head keeps the extra for itself, so blunt
    /// hits on the body don't keep wearing down the head, and a head
    /// with nothing to pass it to takes it as extra damage (Chig,
    /// 2026-12-11). Any other root part spills nowhere (GUESS).
    fn blunt_spill(&self, def: usize, target: PartId, atk: &Attack, dmg: i32) -> Option<(PartId, i32)> {
        let body = &self.actors[def].body;
        let part = body.part(target)?;
        let holder = body.holder_of(target).map(|(h, _)| h);
        let torso_on_head = part.category() == Category::Structural
            && holder.and_then(|h| body.part(h)).is_some_and(|h| h.category() == Category::Head);
        let root_head = holder.is_none() && part.category() == Category::Head;
        match (atk.damage_type, holder) {
            (DamageType::Blunt, _) if dmg > 0 && (torso_on_head || root_head) => Some((target, blunt_spillover(dmg))),
            (DamageType::Blunt, Some(h)) if dmg > 0 => Some((h, blunt_spillover(dmg))),
            _ => None,
        }
    }

    /// ", +2 to its torso", or nothing.
    fn spill_text(&self, def: usize, spill: Option<(PartId, i32)>) -> String {
        match spill {
            Some((h, n)) => {
                let name = self.actors[def].body.part(h).map_or("", |p| p.name());
                let owner = if self.actors[def].is_player() { "your" } else { "its" };
                format!(", +{n} to {owner} {name}")
            }
            None => String::new(),
        }
    }

    /// A landed hit's damage `dmg` after the element multiplier of the
    /// defender's net affinity (elemental damage handoff, section 4), with
    /// random rounding that rolls only on a fraction (`elem_scale`), so a
    /// neutral hit keeps the random sequence. Returns (damage, mends): at a
    /// multiplier of 0 or below the hit heals (`mends` is Some with the HP
    /// it heals, maybe 0) and the damage is 0.
    pub(crate) fn elem_hit_damage(&mut self, def: usize, element: Option<Element>, dmg: i32) -> (i32, Option<i32>) {
        let Some(e) = element else { return (dmg, None) };
        // Creature batch 3: an element-fed body heals instead.
        if let Some(heal) = self.feed_on_element(def, e, dmg) {
            return (0, Some(heal));
        }
        let mut mult = self.actors[def].body.net_affinity().damage_multiplier(e);
        // Item generation: Element-bane gear (+50% from its element).
        if mult > 0.0 {
            mult *= self.actors[def].body.gear_element_bane(e);
        }
        let v = self.elem_scale(dmg, mult);
        if mult <= 0.0 || v < 0 {
            (0, Some(-v.min(0)))
        } else {
            (v, None)
        }
    }

    /// A healing hit of element `e` (S >= 34) mends `amount` on the part
    /// `part` of the actor at `idx`, never above its max HP. Returns the
    /// log line, naming the part as `what` ("its claw"): "The fire mends
    /// its claw by 2.", or "..., but it is already whole." (the UI colours
    /// "The <element> mends").
    pub(crate) fn elem_mend(&mut self, idx: usize, part: PartId, e: Element, amount: i32, what: &str) -> String {
        let Some(p) = self.actors[idx].body.part_mut(part) else { return format!("The {} mends nothing.", e.name()) };
        let room = p.max_hp() - p.hp;
        let healed = amount.min(room).max(0);
        p.hp += healed;
        if idx != 0 {
            self.note_limbs(idx); // a knocked-out alien part works again; the player's wait for their turn's end
        }
        if room <= 0 {
            format!("The {} mends {what}, but it is already whole.", e.name())
        } else {
            format!("The {} mends {what} by {healed}.", e.name())
        }
    }

    /// Acceptance events for the part making an attack and any hands
    /// helping to hold its weapon.
    pub(super) fn note_attack(&mut self, att: usize, atk: &Attack) {
        if self.actors[att].body.part(atk.source).is_some() {
            self.note_event(att, atk.source);
        }
        for h in &atk.helpers {
            if self.actors[att].body.part(*h).is_some() {
                self.note_event(att, *h);
            }
        }
    }
}
