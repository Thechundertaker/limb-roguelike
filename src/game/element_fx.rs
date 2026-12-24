//! Elemental damage hub (handoff/elemental-damage-build-handoff.md).
//! The shared entry points the damage, status and bane rules meet at.

use super::*;
use crate::body::PartDef;
use crate::element::{scale_round, Element};
use crate::status::{Inflict, StatusKind};

/// The base chance that a landed hit of an element puts that element's
/// bad status on the target (Chig 2026-12-19). Scaled by the target's
/// affinity like any elemental status. GUESS.
pub const ELEMENT_STATUS_CHANCE: i32 = 15;
/// That status's power. GUESS.
pub const ELEMENT_STATUS_POWER: i32 = 2;
/// That status's turns. GUESS.
pub const ELEMENT_STATUS_TURNS: i32 = 3;
/// The turns a lightning hit numbs a part for: a little longer than the
/// others (Chig, 2026-12-21).
pub const NUMBED_TURNS: i32 = 4;

/// The status a landed hit of element `e` may put on (`ELEMENT_STATUS_CHANCE`):
/// the element's bad status. Numbed has no power.
pub fn element_hit_status(e: Element) -> Inflict {
    let (power, turns) = match e {
        Element::Lightning => (0, NUMBED_TURNS),
        _ => (ELEMENT_STATUS_POWER, ELEMENT_STATUS_TURNS),
    };
    Inflict::new(StatusKind::bad_of(e), power, turns).with_chance(ELEMENT_STATUS_CHANCE)
}

impl Game {
    /// Something of element `e` touched the actor at `idx`: a landed hit
    /// (even for 0), thorns, a status of that element landing, or a tick
    /// of one. Clears the statuses `e` beats (handoff section 5) and shuts
    /// down bane extras keyed to `e` (section 3).
    pub(crate) fn element_contact(&mut self, idx: usize, e: Element) {
        self.clear_statuses_beaten_by(idx, e);
        self.touch_bane(idx, e);
    }

    /// `value` times `mult`, with the fraction rounded up by a random roll
    /// (handoff section 4). Rolls only when there is a fraction, so values
    /// that need no rounding leave the random sequence alone.
    pub(crate) fn elem_scale(&mut self, value: i32, mult: f32) -> i32 {
        let rng = &mut self.rng;
        scale_round(value, mult, |pct| rng.range(1, 100) <= pct)
    }

    /// Hook in `on_hit_effects`: a landed hit whose attack carries an
    /// element may put that element's status on the target
    /// (`element_hit_status`), its chance, power and turns scaled by the
    /// target's affinity. Skipped when the attack already carries its own
    /// inflict of that status (frost fur, a fire gland's shot): only the
    /// part's own rolls, and when the target already has the status. A
    /// missed roll is quiet, so the log doesn't fill
    /// with near misses.
    pub(crate) fn element_status_on_hit(&mut self, att: usize, def: usize, atk: &Attack, target: PartId) {
        let Some(e) = super::extras_pass::attack_element_of(&self.actors[att].body, atk) else { return };
        let i = element_hit_status(e);
        if self.attack_carries(att, atk, i.kind) {
            return;
        }
        // Never onto a target that already has it: Freezing adds up, and
        // a pack of water biters could keep a creature frozen solid for
        // good (fuzz test, seed 5). The status runs out, then may come
        // again.
        if self.actors[def].status.has(i.kind) {
            return;
        }
        let Some(i) = self.scale_by_affinity(def, i) else { return };
        if !self.rng.percent(i.chance) {
            return;
        }
        let source = self.actors[att].name();
        let cause = format!("the {} hit", e.name());
        self.inflict_scaled(def, Inflict { chance: 100, ..i }, source, &cause, Some(target));
    }

    /// Whether `atk` (made by the actor at `att`) brings its own inflict of
    /// `kind`: the source part's strike venom or one lent by a child extra,
    /// a bite extra on a head bite, or a natural shot's own status.
    fn attack_carries(&self, att: usize, atk: &Attack, kind: StatusKind) -> bool {
        let body = &self.actors[att].body;
        let Some(src) = body.part(atk.source) else { return false };
        if atk.weapon.is_some() {
            return false;
        }
        if atk.range.is_some() {
            return src.def.ranged.as_ref().and_then(|r| r.inflict).is_some_and(|i| i.kind == kind);
        }
        let is = |e: &ExtraEffect| match e {
            ExtraEffect::StrikeInflict(i) | ExtraEffect::BiteInflict(i) => i.kind == kind,
            _ => false,
        };
        if src.extras().any(|e| is(&e)) {
            return true;
        }
        let bite = src.category() == Category::Head && atk.damage_type == DamageType::Sharp;
        body.children(src.id)
            .into_iter()
            .filter_map(|c| body.part(c))
            .any(|c| c.extras().any(|e| is(&e)) && (bite || super::venom::lends_strike(c.def)))
            || (bite
                && body
                    .parts
                    .iter()
                    .any(|p| p.extras().any(|e| matches!(e, ExtraEffect::BiteInflict(i) if i.kind == kind))))
    }
}

/// `i` as dealt by part `def`: a poison with no element of its own takes
/// the part's attack element (a Wood poison, handoff section 6). Every
/// inflict call site with a source part runs its status through this, so
/// the data only has to element the part. Other statuses are untouched.
pub(crate) fn inflict_with_element(i: Inflict, def: &PartDef) -> Inflict {
    match def.attack_element() {
        Some(e) if i.kind == StatusKind::Poison && i.element.is_none() => i.with_element(e),
        _ => i,
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::{self, HUMAN_HAND};
    use crate::test_util::{human_game, sturdy_east};

    /// The player's hand made of element `e`, and its punch.
    fn elemental_punch(g: &mut Game, e: Element) -> (Attack, PartId) {
        let body = &mut g.actors[0].body;
        let hand = body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_HAND)).unwrap().id;
        body.replace_def(hand, body::elemented(&HUMAN_HAND, e));
        let atk = g.actors[0].body.attacks().into_iter().find(|a| a.source == hand).unwrap();
        let target = g.actors[1].body.parts[0].id;
        (atk, target)
    }

    /// How often `n` landed hits of `atk` put `kind` on the enemy.
    fn landed(g: &mut Game, atk: &Attack, target: PartId, kind: StatusKind, n: u32) -> u32 {
        let mut count = 0;
        for _ in 0..n {
            g.actors[1].status.list.clear();
            g.on_hit_effects(0, 1, atk, target);
            count += g.actors[1].status.has(kind) as u32;
        }
        count
    }

    #[test]
    fn an_elemental_hit_sometimes_puts_on_its_status() {
        let mut g = human_game(5);
        sturdy_east(&mut g, crate::game::Species::Rat, 1);
        let (atk, target) = elemental_punch(&mut g, Element::Fire);
        let n = landed(&mut g, &atk, target, StatusKind::Burning, 2000);
        // 15% of 2000 is 300.
        assert!((230..=370).contains(&n), "{n}");
        let s = {
            g.actors[1].status.list.clear();
            while !g.actors[1].status.has(StatusKind::Burning) {
                g.on_hit_effects(0, 1, &atk, target);
            }
            g.actors[1].status.get(StatusKind::Burning).unwrap()
        };
        assert_eq!((s.power, s.turns), (ELEMENT_STATUS_POWER, ELEMENT_STATUS_TURNS));
        // A neutral punch never does.
        let mut g = human_game(5);
        sturdy_east(&mut g, crate::game::Species::Rat, 1);
        let hand = g.actors[0].body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_HAND)).unwrap().id;
        let plain = g.actors[0].body.attacks().into_iter().find(|a| a.source == hand).unwrap();
        let target = g.actors[1].body.parts[0].id;
        assert_eq!(landed(&mut g, &plain, target, StatusKind::Burning, 500), 0);
    }

    #[test]
    fn a_lightning_hit_numbs_and_metal_bleeds() {
        let mut g = human_game(6);
        sturdy_east(&mut g, crate::game::Species::Rat, 1);
        let (atk, target) = elemental_punch(&mut g, Element::Lightning);
        assert!(landed(&mut g, &atk, target, StatusKind::Numbed, 400) > 20);
        let mut g = human_game(6);
        sturdy_east(&mut g, crate::game::Species::Rat, 1);
        let (atk, target) = elemental_punch(&mut g, Element::Metal);
        assert!(landed(&mut g, &atk, target, StatusKind::Bleed, 400) > 20);
    }

    #[test]
    fn a_resisting_target_takes_it_less_often() {
        let mut g = human_game(7);
        sturdy_east(&mut g, crate::game::Species::Rat, 1);
        let (atk, target) = elemental_punch(&mut g, Element::Fire);
        let neutral = landed(&mut g, &atk, target, StatusKind::Burning, 2000);
        // Water beats fire: a water body resists burning.
        let torso = g.actors[1].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap();
        let (id, def) = (torso.id, torso.def);
        g.actors[1].body.replace_def(id, crate::body::organ_variant(def, Some(Element::Water), 9));
        let resisted = landed(&mut g, &atk, target, StatusKind::Burning, 2000);
        assert!(resisted < neutral, "{resisted} vs {neutral}");
    }
}
