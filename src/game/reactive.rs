//! Reactive extras (roster batch 2, group B): the game rules for extras
//! that trigger when their body is hit, hits, kills, is hurt, or on a
//! timer. Body-side helpers are in `src/creatures/effects_b.rs`. Each hook
//! here is called from one spot in `game.rs` (strike, attack, the turn
//! loops). All numbers GUESS.

use super::*;
use crate::body::ExtraEffect;

/// Per-actor state for reactive extras, kept on `Actor::reactive`.
#[derive(Clone, Debug, Default, serde::Serialize, serde::Deserialize)]
#[serde(default)]
pub struct Reactive {
    /// Own turns finished.
    pub turn: u64,
    /// Where it stood when its last turn ended.
    pub last_pos: Option<(i32, i32)>,
    /// It did not move on its last turn (stone wings, spines).
    pub still: bool,
    /// The own turn (counted from 1) it last attacked on.
    pub attack_turn: Option<u64>,
    /// The own turn (counted from 1) it last made any attack on, melee or
    /// ranged, natural shots too (review 3): such a turn is not "standing
    /// still" for putting out flames, even without a step.
    pub fought_turn: Option<u64>,
    /// A hit has landed on it since its last turn ended (loose skin).
    pub hit_this_turn: bool,
    /// Turns left in a cocoon, unable to act.
    pub cocoon: u32,
    /// It has spun its one cocoon.
    pub cocoon_spun: bool,
}

/// What `Game::after_melee` needs from before the strike: the defender's
/// thorns (its body may be gone after a kill) and how many parts it had.
pub(super) struct MeleeBefore {
    att_id: u32,
    def_id: u32,
    def_name: &'static str,
    def_is_player: bool,
    def_parts: usize,
    /// (extra name, damage, sharp, element) for each thorns effect.
    thorns: Vec<(&'static str, i32, bool, Option<crate::element::Element>)>,
}

impl Actor {
    /// It made an attack of any kind (melee, ranged, a natural shot) on
    /// its latest turn.
    pub fn fought_last_turn(&self) -> bool {
        self.reactive.fought_turn == Some(self.reactive.turn)
    }

    /// It attacked on its latest turn.
    pub fn attacked_last_turn(&self) -> bool {
        self.reactive.attack_turn == Some(self.reactive.turn)
    }

    /// `part` is a head pulled in by a retracting neck: it can't be aimed
    /// at, because its owner didn't attack on its latest turn.
    pub fn head_retracted(&self, part: PartId) -> bool {
        self.body.has_retracting_neck(part) && !self.attacked_last_turn()
    }

    /// "Your loose skin" or "The badger's loose skin".
    pub(super) fn owned(&self, what: &str) -> String {
        if self.is_player() {
            format!("Your {what}")
        } else {
            format!("The {}'s {what}", self.name())
        }
    }

    /// Reactive states to show in the sidebar ("in a cocoon (2 turns)",
    /// "curling plates: +40% torso redirect").
    pub fn reactive_statuses(&self) -> Vec<String> {
        let r = &self.reactive;
        let mut out = Vec::new();
        if r.cocoon > 0 {
            out.push(format!("in a cocoon ({} left)", super::status_fx::turns_text(r.cocoon)));
        }
        let (hp, max) = self.body.total_hp();
        for p in &self.body.parts {
            let mut on: Vec<String> = Vec::new();
            for e in p.working_effects() {
                match e {
                    ExtraEffect::WhenHurt(pct, inner) if crate::creatures::below(hp, max, pct) => {
                        on.push(inner.describe())
                    }
                    ExtraEffect::WhenStill(inner) if r.still => on.push(format!("{} (still)", inner.describe())),
                    _ => {}
                }
            }
            if !on.is_empty() {
                out.push(format!("{}: {}", p.name(), on.join(", ")));
            }
        }
        if self.body.parts.iter().any(|p| self.head_retracted(p.id)) {
            out.push("head pulled in (can't be aimed at)".to_string());
        }
        out.extend(self.d2_statuses()); // group D2: regrowing heads
        out.extend(self.shut_down_lines()); // extras pass: doused extras
        out.extend(self.t3ai_statuses()); // t3ai: aiming, rallied, retreating
        out
    }
}

/// "Your x" -> "your x", for the middle of a sentence.
fn lower_first(s: &str) -> String {
    let mut c = s.chars();
    c.next().map_or(String::new(), |f| f.to_lowercase().chain(c).collect())
}

impl Game {
    /// The number of the turn `idx` is taking now, counted from 1.
    fn turn_now(&self, idx: usize) -> u64 {
        self.actors[idx].reactive.turn + 1
    }

    /// Note that `att` makes an attack of any kind this turn (melee or
    /// ranged): it is not standing still for putting out flames.
    pub(super) fn mark_fought(&mut self, att: usize) {
        self.actors[att].reactive.fought_turn = Some(self.turn_now(att));
    }

    /// Note that `att` attacks this turn (a retracting neck comes out).
    pub(super) fn mark_attack(&mut self, att: usize) {
        self.actors[att].reactive.attack_turn = Some(self.turn_now(att));
    }

    /// Why the player can't aim at `aim` on `def`, if they can't.
    pub(super) fn aim_refusal(&self, def: usize, aim: Option<PartId>) -> Option<String> {
        let a = &self.actors[def];
        // Creature batch 3: no head shots on a hollow body.
        if aim.is_some_and(|id| !super::grips_and_rising::aim_allowed_at(&a.body, id)) {
            return Some(format!("The {} is hollow: there is no head to aim at.", a.name()));
        }
        aim.filter(|id| a.head_retracted(*id))
            .map(|_| format!("The {} has pulled its head in; it only comes out when it attacks.", a.name()))
    }

    /// A hit on `target` that a decoy extra on it takes instead: the decoy
    /// drops off intact and the hit does nothing more. Returns true if so.
    pub(super) fn shed_decoy(&mut self, att: usize, def: usize, target: PartId) -> bool {
        let Some(decoy) = self.actors[def].body.decoy_on(target) else { return false };
        let name = self.actors[def].body.part(decoy).map_or("", |p| p.name());
        let line = format!("{} twists into the way and takes the hit.", self.actors[def].owned(name));
        self.message(line);
        let killer = self.actors[att].name();
        self.cut(def, decoy, killer, Cut::Sever);
        true
    }

    /// Damage taken off a landed hit on `target` by reactive extras (loose
    /// skin on the first hit each turn, acid membrane against sharp hits,
    /// stone wings while still), each logged. Marks the defender as hit
    /// this turn. Negative soaks add damage: negative armour (a wraith
    /// shroud) and a fragile extra taking the hit (extras pass).
    pub(super) fn reactive_soak(&mut self, def: usize, target: PartId, atk: &Attack) -> i32 {
        let a = &self.actors[def];
        let first = !a.reactive.hit_this_turn;
        let mut soaks: Vec<(&'static str, i32)> = Vec::new();
        // `WhenStill(Armour)` comes through `active_effects` as `Armour`
        // while the body is still (`Body::still`).
        for (p, e) in a.body.active_effects() {
            match e {
                ExtraEffect::FirstHitArmour(x) if first => soaks.push((p.name(), x)),
                ExtraEffect::Armour(x) => soaks.push((p.name(), x)),
                _ => {}
            }
        }
        if let Some(x) = a.body.fragile_damage(target) {
            soaks.push((a.body.part(target).map_or("", |p| p.name()), -x));
        }
        if atk.damage_type == DamageType::Sharp {
            for (id, e) in a.body.effects_on(target) {
                if let ExtraEffect::SharpProtection(x) = e {
                    soaks.push((a.body.part(id).map_or("", |p| p.name()), x));
                }
            }
        }
        let lines: Vec<String> = soaks
            .iter()
            .map(|(name, x)| {
                if *x < 0 {
                    format!("{} more damage through {}.", -x, lower_first(&a.owned(name)))
                } else {
                    format!("{x} damage soaked by {}.", lower_first(&a.owned(name)))
                }
            })
            .collect();
        self.actors[def].reactive.hit_this_turn = true;
        for l in lines {
            self.message(l);
        }
        soaks.iter().map(|(_, x)| x).sum()
    }

    /// Note what an incoming melee attack needs to know afterwards.
    pub(super) fn melee_before(&self, att: usize, def: usize) -> MeleeBefore {
        let d = &self.actors[def];
        let thorns = d
            .body
            .active_effects()
            .filter_map(|(p, e)| match e {
                ExtraEffect::Thorns { damage, sharp } => Some((p.name(), damage, sharp, p.def.attack_element())),
                _ => None,
            })
            .collect();
        MeleeBefore {
            att_id: self.actors[att].id,
            def_id: d.id,
            def_name: d.name(),
            def_is_player: d.is_player(),
            def_parts: d.body.parts.len(),
            thorns,
        }
    }

    /// After a melee attack: thorns prick the attacking part, then sharp
    /// hits that dealt damage heal a lifestealer, and kills or torn-off
    /// parts feed a feeder.
    pub(super) fn after_melee(&mut self, before: MeleeBefore, atk: &Attack, dealt: Option<i32>) {
        let Some(dealt) = dealt else { return };
        // Thorns: only bare body parts touch them, not held weapons.
        if atk.weapon.is_none() {
            for (extra, damage, sharp, element) in &before.thorns {
                if self.state != RunState::Playing {
                    return;
                }
                let Some(att) = self.index_of(before.att_id) else { return };
                self.prick(att, atk.source, &before, extra, *damage, *sharp, *element);
                // Elements: elemental thorns (ember skin) are contact with
                // their element.
                if let Some(e) = *element {
                    if let Some(att) = self.index_of(before.att_id) {
                        self.element_contact(att, e);
                    }
                }
            }
        }
        // Item generation: Thorned gear on the defender.
        self.gear_thorns(before.att_id, before.def_id, atk);
        if self.state != RunState::Playing {
            return;
        }
        let Some(att) = self.index_of(before.att_id) else { return };
        let body = &self.actors[att].body;
        let mut heals: Vec<(&'static str, i32)> = Vec::new();
        let (killed, torn) = match self.index_of(before.def_id).map(|d| &self.actors[d].body) {
            None => (true, false),
            Some(b) => (!b.is_alive(), b.parts.len() < before.def_parts),
        };
        for (p, e) in body.active_effects() {
            match e {
                ExtraEffect::Lifesteal(x) if dealt > 0 && atk.damage_type == DamageType::Sharp => {
                    heals.push((p.name(), x))
                }
                ExtraEffect::Feed(x) if killed || torn => heals.push((p.name(), x)),
                _ => {}
            }
        }
        for (extra, x) in heals {
            self.heal_logged(att, x, extra);
        }
    }

    /// Thorns on the defender hurt the part `source` of `att` that touched
    /// them: `damage` less the part's armour, then (elemental thorns) the
    /// element multiplier of the attacker's net affinity, like a hit
    /// (`elem_hit_damage`; at 0 or below they heal the part instead).
    /// Sharp thorns may sever it.
    #[allow(clippy::too_many_arguments)]
    fn prick(
        &mut self,
        att: usize,
        source: PartId,
        before: &MeleeBefore,
        extra: &str,
        damage: i32,
        sharp: bool,
        element: Option<crate::element::Element>,
    ) {
        let a = &self.actors[att];
        if a.body.part(source).is_none() {
            return;
        }
        let dmg = (damage - a.body.protection(source)).max(0);
        let (dmg, mends) = self.elem_hit_damage(att, element, dmg);
        let a = &self.actors[att];
        let Some(part) = a.body.part(source) else { return };
        let sever = alien_parts::sever_chance_on(&a.body, part);
        let whose = a.owned(part.name());
        let owner =
            if before.def_is_player { format!("your {extra}") } else { format!("the {}'s {extra}", before.def_name) };
        let killer = before.def_name;
        if let (Some(e), Some(mends)) = (element, mends) {
            let line = self.elem_mend(att, source, e, mends, &lower_first(&whose));
            self.message(line);
            return;
        }
        let elem_word = element.map_or(String::new(), |e| format!(" {}", e.name()));
        if sharp && dmg > 0 && sever > 0.0 && self.rng.range(1, 10_000) as f32 <= sever * 100.0 {
            self.message(format!(
                "{whose} is sliced clean off by {owner} ({dmg}{elem_word} damage, {sever:.1}% to sever)!"
            ));
            self.cut(att, source, killer, Cut::Sever);
            return;
        }
        self.message(format!("{whose} takes {dmg}{elem_word} from {owner}."));
        if dmg == 0 {
            return;
        }
        if self.actors[att].body.damage(source, dmg) {
            self.cut(att, source, killer, Cut::Destroy);
        } else {
            self.note_limbs(att);
        }
    }

    /// Heal `amount` HP on `idx` (most hurt part first) and log it with
    /// the extra that did it. Returns the HP healed.
    pub(crate) fn heal_logged(&mut self, idx: usize, amount: i32, extra: &str) -> i32 {
        let body = &mut self.actors[idx].body;
        let before = body.all_hp().0;
        body.regenerate(amount);
        let healed = body.all_hp().0 - before;
        if healed > 0 {
            let a = &self.actors[idx];
            let line = if a.is_player() {
                format!("You heal {healed} HP ({extra}).")
            } else {
                format!("The {} heals {healed} HP ({extra}).", a.name())
            };
            // A creature healing out of the player's sight makes no noise.
            if !self.unseen(idx) {
                self.message(line);
            }
            self.note_limbs(idx);
        }
        healed
    }

    /// Heal `amount` HP on `idx` (most hurt part first) for a hit of its own,
    /// and log it with `what` did it ("Your fangs").
    pub(crate) fn heal_for_hit(&mut self, idx: usize, amount: i32, what: &str) {
        let body = &mut self.actors[idx].body;
        // A disabled limb's HP below 0 counts too, unlike in `all_hp`.
        let hp = |b: &Body| b.parts.iter().map(|p| p.hp).sum::<i32>();
        let before = hp(body);
        body.regenerate(amount);
        let healed = hp(body) - before;
        if healed > 0 {
            let whom = if self.actors[idx].is_player() { "you" } else { "it" };
            self.message(format!("{what} heals {whom} {healed} HP."));
            self.note_limbs(idx);
        }
    }

    /// At the start of `idx`'s turn: whether it spends the turn in a
    /// cocoon. A body with a cocoon extra that is low enough spins one now
    /// (once), which takes this turn.
    pub(super) fn cocoon_skips(&mut self, idx: usize) -> bool {
        let a = &self.actors[idx];
        if a.reactive.cocoon > 0 {
            return true;
        }
        if a.reactive.cocoon_spun {
            return false;
        }
        let spin = a.body.active_effects().find_map(|(p, e)| match e {
            ExtraEffect::Cocoon(pct, turns)
                if a.body.below_hp(pct) && self.ability_auto(a.id, p.def, AbilityKind::Cocoon) =>
            {
                Some((p.name(), turns))
            }
            _ => None,
        });
        let Some((extra, turns)) = spin else { return false };
        let line = if a.is_player() {
            format!("You spin a cocoon ({extra}): helpless for {turns} turns, then you heal.")
        } else {
            format!("The {} spins a cocoon ({extra}): helpless for {turns} turns, then it heals.", a.name())
        };
        let r = &mut self.actors[idx].reactive;
        r.cocoon = turns;
        r.cocoon_spun = true;
        self.message(line);
        true
    }

    /// At the end of each of `idx`'s own turns: count the turn, note
    /// whether it stood still, reset the first-hit rule, heal timed
    /// regeneration and count down a cocoon (healing half the missing HP
    /// when it opens).
    pub(crate) fn tick_reactive(&mut self, idx: usize) {
        let a = &mut self.actors[idx];
        let r = &mut a.reactive;
        r.turn += 1;
        r.still = r.last_pos == Some(a.pos);
        a.body.still = r.still; // extras pass: `WhenStill` in body stat sums
        r.last_pos = Some(a.pos);
        r.hit_this_turn = false;
        let turn = r.turn;
        let still = r.still;
        let regen: Vec<(&'static str, i32)> = a
            .body
            .active_effects()
            .filter_map(|(p, e)| match e {
                ExtraEffect::RegenEvery(x, k) if turn.is_multiple_of(k.max(1) as u64) => Some((p.name(), x)),
                // fantastic_b2: a treant's deep roots heal only while it stood still.
                ExtraEffect::WhenStill(ExtraEffect::RegenEvery(x, k))
                    if still && turn.is_multiple_of((*k).max(1) as u64) =>
                {
                    Some((p.name(), *x))
                }
                _ => None,
            })
            .collect();
        for (extra, x) in regen {
            self.heal_logged(idx, x, extra);
        }
        let r = &mut self.actors[idx].reactive;
        if r.cocoon > 0 {
            r.cocoon -= 1;
            if r.cocoon == 0 {
                let (hp, max) = self.actors[idx].body.all_hp();
                let who =
                    if idx == 0 { "You break".to_string() } else { format!("The {} breaks", self.actors[idx].name()) };
                self.message(format!("{who} out of the cocoon."));
                self.heal_logged(idx, (max - hp) / 2, "cocoon");
            }
        }
    }
}
