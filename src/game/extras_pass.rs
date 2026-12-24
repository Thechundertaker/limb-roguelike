//! Extras pass (handoff/extras-pass-handoff.md, sections 3-5): the game
//! rules for the new extra effects. Each rule is hooked into shared code
//! with one call (marked "extras pass" there). All numbers come from the
//! extras' own data; nothing here adds a number of its own.
//!
//! - `ChargeInflict`: `bump_strike` calls `inflict_on_charge` on the charge's
//!   first hit (the one that gets `Charge`'s bonus); a charge status alone
//!   also makes a run-up a charge (`start_charge`).
//! - Elements (elemental damage handoff; the old `Fire` tag is now
//!   `PartDef::element`): contact with element e (`Game::element_contact`)
//!   is any landed attack of element e (`attack_element_of`: the attack's
//!   own element, or a bite of a head carrying an elemental biting extra,
//!   the hellhound maw; from `strike_with`), a status-only shot from an
//!   elemental part that hits (`elements_after_shot`), elemental thorns
//!   pricking an attacker (`after_melee`), a status an elemental extra puts
//!   on a melee attacker (`on_hit_effects`) or a charge status from one,
//!   and a status of element e: being given it (`inflict`) and every turn
//!   spent under it (`tick_banes`, which also stands for its tick).
//! - `ElementBane(N)` (ElementBane; the variant keeps its old name until the
//!   merge): its trigger element is the one that beats the body's
//!   strongest net element (`Body::bane_trigger`, live). Contact with the
//!   trigger sets `Part::fire_doused` (the shut-down counter) to N (at
//!   least) on every bane extra of the body; it counts down by one at the
//!   end of each of the body's turns (`end_turn_effects`) and is set back
//!   to N at the end of each turn the body is still under the trigger's
//!   status, so the extra is off while it lasts and for N turns after the
//!   last contact. While a bane part lives it also lowers the body's net
//!   affinity for the trigger by N (`Body::net_affinity`). A shut-down
//!   part's effects are filtered out where effects are gathered:
//!   `Part::working_effects`, used by `Body::active_effects` (every stat sum and
//!   reactive rule), `Body::effects_on`, `extra_protection`, `leap`,
//!   `own_effects`, `regrowth_d2` and status_fx's `effects` / `auras_on`.
//!   Its `ElementBane` itself stays. Not filtered (no fire-bane extra has
//!   them, and they hold state of their own): Hand, HeadBowl, AshHeart,
//!   ThievingCrop, Seal. Regrowth stumps: heads lost while shut down never
//!   regrow (the trigger seals the stump), pending heads wait meanwhile.
//! - `Conspicuous(N)`: `Game::sees` (creature sight) counts N more tiles
//!   against a body with it; line of sight is still needed.
//! - `Fragile(N)`: `reactive_soak` adds N to hits landing on the extra.
//! - `OnUse(Inflict)`: after a natural ranged shot from the part, a leap
//!   with the part's `Leap`, or rising from an ash heart, the body rolls
//!   the chance and gets the status (source: itself).
//! - `WhenStill(x)`: any inner effect applies while `Body::still` (mirrored
//!   from `Reactive::still` by `tick_reactive`).
//! - Negative armour adds damage and logs "N more damage through ...".

use super::*;
use crate::body::PartDef;
use crate::element::Element;
use crate::status::{Inflict, StatusKind};

/// Whether everything this part deals is fire: its element is Fire.
/// Only tests ask this now; the rules go by `attack_element_of`.
#[cfg_attr(not(test), allow(dead_code))]
pub fn is_fire_source(def: &PartDef) -> bool {
    def.attack_element() == Some(Element::Fire)
}

/// The element of `atk`, made by `body`: the attack's own element (the
/// source part's, also for a thrown part), or for a bite (melee head
/// attack) the element of a child extra whose effects are bites
/// (`BiteInflict`, or a `StrikeInflict` it lends the head: the hellhound
/// maw's head-bite rule). A weapon's, launcher's or thrown item's attack
/// has the item's element (`Gear::attack_element`, item generation).
pub fn attack_element_of(body: &Body, atk: &Attack) -> Option<Element> {
    if atk.weapon.is_some() {
        return atk.element;
    }
    if atk.element.is_some() {
        return atk.element;
    }
    let p = body.part(atk.source)?;
    if p.category() != Category::Head || atk.range.is_some() {
        return None;
    }
    body.children(p.id).into_iter().filter_map(|c| body.part(c)).find_map(|c| {
        let bites = c.extras().any(|e| matches!(e, ExtraEffect::BiteInflict(_))) || super::venom::lends_strike(c.def);
        if bites {
            c.def.attack_element()
        } else {
            None
        }
    })
}

/// Whether an effect is a downside (shown on its own "Downside" line): the
/// downside mechanics, and stat effects with negative values, also inside
/// `WhenHurt` / `WhenStill`.
pub fn counts_as_downside(e: ExtraEffect) -> bool {
    use ExtraEffect::*;
    match e {
        Conspicuous(_) | Fragile(_) | ElementBane(_) | OnUse(_) => true,
        Evasion(x) | Speed(x) | Accuracy(x) | RangedEvasion(x) | SmallEvasion(x) | Damage(x) => x < 0.0,
        Vision(x) | Regen(x) | Protection(x) | Carry(x) | Grip(x) | Armour(x) | TorsoArmour(x) | FirstHitArmour(x)
        | SharpProtection(x) => x < 0,
        WhenHurt(_, inner) | WhenStill(inner) => counts_as_downside(*inner),
        _ => false,
    }
}

/// "seen from 2 more tiles away": a downside's text without the
/// "downside: " the effect's own description starts with (the panel
/// labels the line instead).
fn downside_words(e: ExtraEffect) -> String {
    let d = e.describe();
    d.strip_prefix("downside: ").map_or(d.clone(), str::to_string)
}

impl PartDef {
    /// The part's effects for the info panel without its downsides, like
    /// `extra_text` (for an extra) or `describe_all` (for other parts).
    pub fn upside_text(&self) -> String {
        let ups: Vec<ExtraEffect> = self.extra.iter().copied().filter(|e| !counts_as_downside(*e)).collect();
        if self.category != Category::Extra {
            return ExtraEffect::describe_all(&ups);
        }
        let mut out = Vec::new();
        if !ups.is_empty() {
            out.push(self.describe_extra_effects(&ups));
        }
        if self.attack.is_some() {
            out.push("its attack joins every bump".to_string());
        }
        if let Some(r) = &self.ranged {
            out.push(format!("{} (fire with T)", r.describe_el(self.attack_element())));
        }
        if out.is_empty() {
            "no effect".to_string()
        } else {
            out.join(", ")
        }
    }

    /// The part's downsides for their own panel line, or None.
    pub fn downside_text(&self) -> Option<String> {
        let downs: Vec<String> =
            self.extra.iter().copied().filter(|e| counts_as_downside(*e)).map(downside_words).collect();
        (!downs.is_empty()).then(|| downs.join(", "))
    }
}

/// The statuses that carry an element (`StatusKind::element`).
const ELEMENT_STATUSES: [StatusKind; 5] =
    [StatusKind::Burning, StatusKind::Bleed, StatusKind::Muddy, StatusKind::Freezing, StatusKind::Rotting];

impl Part {
    /// The turns contact with the trigger element switches this part off
    /// for, if it is a bane extra.
    fn bane_turns(&self) -> Option<u32> {
        self.extras().find_map(|e| if let ExtraEffect::ElementBane(n) = e { Some(n) } else { None })
    }

    /// A bane extra shut down by its trigger element right now.
    pub fn is_shut_down(&self) -> bool {
        self.fire_doused > 0 && self.bane_turns().is_some()
    }

    /// The part's own effects that work right now: all of them, or only
    /// its `ElementBane` while shut down. Extras an organ gave the part
    /// (consumables, `OrganMods::extras`) count as its own.
    pub fn working_effects(&self) -> impl Iterator<Item = ExtraEffect> + '_ {
        let doused = self.is_shut_down();
        self.extras().filter(move |e| !doused || matches!(e, ExtraEffect::ElementBane(_)))
    }
}

impl Body {
    /// Extra tiles other creatures notice this body from.
    pub fn extra_notice_range(&self) -> i32 {
        (crate::body::extra_total!(self, Conspicuous) as i32).max(0)
    }

    /// Extra damage a hit on `part` takes because the part itself is
    /// fragile, if any.
    pub fn fragile_damage(&self, part: PartId) -> Option<i32> {
        let n: i32 =
            self.part(part)?.working_effects().map(|e| if let ExtraEffect::Fragile(x) = e { x } else { 0 }).sum();
        (n > 0).then_some(n)
    }

    /// Every working charge status, with its extra.
    pub fn charge_statuses(&self) -> Vec<(PartId, &'static str, Inflict)> {
        self.active_effects()
            .filter_map(|(p, e)| {
                if let ExtraEffect::ChargeInflict(i) = e {
                    Some((p.id, p.name(), super::element_fx::inflict_with_element(i, p.def)))
                } else {
                    None
                }
            })
            .collect()
    }

    /// Whether the body's regrowth stumps are shut down by their trigger.
    pub fn regrowth_shut_down(&self) -> bool {
        self.parts.iter().any(|p| p.is_shut_down() && p.extras().any(|e| matches!(e, ExtraEffect::RegrowHeads { .. })))
    }

    /// The part whose leap `Body::leap` uses.
    pub fn leaping_part(&self) -> Option<PartId> {
        let (r, t) = self.leap()?;
        self.parts.iter().find(|p| p.working_effects().any(|e| e == ExtraEffect::Leap(r, t))).map(|p| p.id)
    }
}

impl Actor {
    /// Shut-down bane extras for the sidebar and hover panel ("troll
    /// gland: shut down by metal (3 turns)"; the element is the body's
    /// trigger now).
    pub fn shut_down_lines(&self) -> Vec<String> {
        let by = self.body.bane_trigger().map_or(String::new(), |e| format!(" by {}", e.name()));
        self.body
            .parts
            .iter()
            .filter(|p| p.is_shut_down())
            .map(|p| format!("{}: shut down{by} ({})", p.name(), super::status_fx::turns_text(p.fire_doused)))
            .collect()
    }
}

impl Game {
    /// The most any body standing on `pos` (other than the looker `a`)
    /// adds to how far it can be seen from.
    pub(super) fn notice_range_at(&self, a: usize, pos: (i32, i32)) -> i32 {
        self.actors
            .iter()
            .enumerate()
            .filter(|(i, o)| *i != a && o.pos == pos)
            .map(|(_, o)| o.body.extra_notice_range())
            .max()
            .unwrap_or(0)
    }

    /// Whether `atk`, made by the actor at `att`, is a fire attack
    /// (`attack_element_of` is Fire). A fire gland or fox fire on a head
    /// makes its own shots fire, not the head's bites (review 3).
    #[cfg_attr(not(test), allow(dead_code))]
    pub fn attack_is_fire(&self, att: usize, atk: &Attack) -> bool {
        attack_element_of(&self.actors[att].body, atk) == Some(Element::Fire)
    }

    /// Hook in `strike_with` once an attack has landed (even for 0 or a
    /// hit that heals): an elemental attack is contact with its element
    /// for whoever it landed on.
    pub(super) fn elements_after_strike(&mut self, att_id: u32, def_id: u32, atk: &Attack) {
        let (Some(a), Some(d)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
        if let Some(e) = attack_element_of(&self.actors[a].body, atk) {
            self.element_contact(d, e);
        }
    }

    /// Element `e` touched the actor at `idx`: if `e` is the body's bane
    /// trigger (`Body::bane_trigger`), each of its bane extras stops for
    /// its N turns (or what it has left, if more). Logged when one shuts
    /// down. Called through `element_contact`.
    pub(crate) fn touch_bane(&mut self, idx: usize, e: Element) {
        if self.actors[idx].body.bane_trigger() != Some(e) {
            return;
        }
        let mut out: Vec<(&'static str, u32)> = Vec::new();
        for p in self.actors[idx].body.parts.iter_mut() {
            let Some(n) = p.bane_turns() else { continue };
            if p.fire_doused == 0 && n > 0 {
                out.push((p.name(), n));
            }
            p.fire_doused = p.fire_doused.max(n);
        }
        if self.unseen(idx) {
            return;
        }
        for (name, n) in out {
            self.message(format!(
                "{} is shut down by the {} and stops working ({n} turns).",
                self.actors[idx].owned(name),
                e.name()
            ));
        }
    }

    /// Hook in `inflict` once a status took: a status of element e
    /// landing is contact with e for the bane rule (being set burning shuts
    /// down a Metal body's banes). Idempotent with the `element_contact`
    /// call `inflict` makes for statuses.
    pub(super) fn bane_after_inflict(&mut self, victim: usize, i: Inflict) {
        if let Some(e) = i.kind.element() {
            self.touch_bane(victim, e);
        }
    }

    /// A status from the extra `part` of the actor at `src` took on the
    /// actor at `victim` (or its status-only shot hit): if the extra has an
    /// element, that is contact with it.
    pub(super) fn element_status_landed(&mut self, src: usize, part: PartId, victim: usize) {
        if let Some(e) = self.actors[src].body.part(part).and_then(|p| p.def.attack_element()) {
            self.element_contact(victim, e);
        }
    }

    /// The old name of `element_status_landed`, kept for the call in
    /// status_fx.rs (`on_hit_effects`); the merge may switch that call.
    pub(super) fn fire_status_landed(&mut self, src: usize, part: PartId, victim: usize) {
        self.element_status_landed(src, part, victim);
    }

    /// Hook at the end of each of an actor's turns: bane extras count
    /// down, and a body still under a status of its trigger element (say
    /// Bleeding on a troll, Burning on a Metal body) keeps them out for N
    /// more turns (each such turn is contact with it). Logged when one
    /// works again.
    pub(super) fn tick_banes(&mut self, id: u32) {
        let Some(idx) = self.index_of(id) else { return };
        if !self.actors[idx].body.parts.iter().any(|p| p.fire_doused > 0 || p.bane_turns().is_some()) {
            return;
        }
        let trigger = self.actors[idx].body.bane_trigger();
        let under = trigger.is_some_and(|t| {
            ELEMENT_STATUSES.iter().any(|k| k.element() == Some(t) && self.status_power(&self.actors[idx], *k) > 0)
        });
        let mut back: Vec<&'static str> = Vec::new();
        for p in self.actors[idx].body.parts.iter_mut() {
            let bane = p.bane_turns();
            let was = p.fire_doused;
            p.fire_doused = p.fire_doused.saturating_sub(1);
            if let (Some(n), true) = (bane, under) {
                p.fire_doused = p.fire_doused.max(n);
            }
            if was > 0 && p.fire_doused == 0 && bane.is_some() {
                back.push(p.name());
            }
        }
        if self.unseen(idx) {
            return;
        }
        for name in back {
            self.message(format!("{} works again.", self.actors[idx].owned(name)));
        }
    }

    /// Hook in `bump_strike` on a charge's first hit: each charge status
    /// (`ChargeInflict`) goes on the target, with its chance.
    pub(super) fn inflict_on_charge(&mut self, att_id: u32, def_id: u32) {
        let Some(att) = self.index_of(att_id) else { return };
        for (part, name, i) in self.actors[att].body.charge_statuses() {
            let (Some(att), Some(def)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
            let cause = self.cause(att, name);
            let source = self.actors[att].name();
            if self.inflict(def, i, source, &cause, None) {
                self.element_status_landed(att, part, def);
            }
        }
    }

    /// The body at `idx` used the extra `part`: each `OnUse` on it rolls
    /// and puts its status on the body itself.
    pub(super) fn apply_use_downside(&mut self, idx: usize, part: PartId) {
        let Some(p) = self.actors[idx].body.part(part) else { return };
        let name = p.name();
        let uses: Vec<Inflict> = p
            .working_effects()
            .filter_map(|e| {
                if let ExtraEffect::OnUse(i) = e {
                    Some(super::element_fx::inflict_with_element(i, p.def))
                } else {
                    None
                }
            })
            .collect();
        for i in uses {
            self.inflict_downside(idx, i, name);
        }
    }

    /// `apply_use_downside` for an extra already gone from the body (an ash heart
    /// that burned away as it was used).
    pub(super) fn apply_use_downside_of(&mut self, idx: usize, def: &'static PartDef) {
        for e in def.extra {
            if let ExtraEffect::OnUse(i) = *e {
                self.inflict_downside(idx, super::element_fx::inflict_with_element(i, def), def.name);
            }
        }
    }

    /// Scale a downside by the body's own affinity, roll its chance
    /// quietly (a miss, or a status it resists, is not news), then put the
    /// status on the body that used the extra, without scaling it twice.
    fn inflict_downside(&mut self, idx: usize, i: Inflict, extra: &'static str) {
        let Some(i) = self.scale_by_affinity(idx, i) else { return };
        if i.chance < 100 && !self.rng.percent(i.chance) {
            return;
        }
        let cause = self.cause(idx, extra);
        let source = self.actors[idx].name();
        self.inflict_scaled(idx, i.with_chance(100), source, &cause, None);
    }

    /// Hook at the end of `fire_natural`: a shot from an elemental part
    /// that hit (`hit`: the id it hit) is contact with its element, and the
    /// part's `OnUse` downside rolls for the shooter.
    pub(super) fn elements_after_shot(&mut self, att_id: u32, part: PartId, hit: Option<u32>) {
        let Some(att) = self.index_of(att_id) else { return };
        if let Some(v) = hit.and_then(|id| self.index_of(id)) {
            self.element_status_landed(att, part, v);
        }
        if self.state == RunState::Playing {
            if let Some(att) = self.index_of(att_id) {
                self.apply_use_downside(att, part);
            }
        }
    }

    /// Hook in `leap_to`: the leaping extra's `OnUse` downside.
    pub(super) fn leap_downside(&mut self, idx: usize) {
        if let Some(p) = self.actors[idx].body.leaping_part() {
            self.apply_use_downside(idx, p);
        }
    }

    // ---- For tests (src/tests/extras_pass_tests.rs) ----

    /// A bump by the actor at `att` on the one at `def` with its attack
    /// `i`, made as a charge (a straight run-up first) when `charge`.
    /// Returns the damage dealt, None on a miss.
    #[cfg(test)]
    pub fn test_bump(&mut self, att: usize, def: usize, i: usize, charge: bool) -> Option<i32> {
        self.actors[att].motion.run = if charge { super::strike_move::CHARGE_STEPS } else { 0 };
        let mut c = self.start_charge(att);
        let hp = |g: &Game| g.actors[def].body.all_hp().0;
        let before = hp(self);
        let len = self.log.len();
        self.bump_strike(att, def, i, &mut c);
        let landed = self.log[len..].iter().any(|l| l.contains(" for "));
        landed.then(|| before - hp(self))
    }

    /// One strike with attack `atk` at 100% to hit, aimed at `aim`.
    #[cfg(test)]
    pub fn test_strike(&mut self, att: usize, def: usize, atk: &Attack, aim: Option<PartId>) -> Option<i32> {
        self.strike(att, def, atk, aim, 100)
    }

    /// A copy of the random generator, for tests that check a rule spent
    /// no roll (src/tests/el_damage_tests.rs).
    #[cfg(test)]
    pub fn test_rng_copy(&self) -> crate::rng::Rng {
        self.rng.clone()
    }

    /// `inflict` for tests.
    #[cfg(test)]
    pub fn test_inflict(&mut self, victim: usize, i: Inflict) -> bool {
        self.inflict(victim, i, "test", "a test", None)
    }

    /// `apply_use_downside` for tests: the actor at `idx` used its extra `part`.
    #[cfg(test)]
    pub fn test_use_downside(&mut self, idx: usize, part: PartId) {
        self.apply_use_downside(idx, part);
    }

    /// `cut` for tests: sever (or destroy) a part of the actor at `idx`.
    #[cfg(test)]
    pub fn test_cut_part(&mut self, idx: usize, part: PartId, sever: bool) {
        self.cut(idx, part, "test", if sever { Cut::Sever } else { Cut::Destroy });
    }
}
