//! Eye for an eye (`ExtraEffect::EyeForAnEye`): when a melee blow takes a
//! part off a body that lives through it, the part that struck takes
//! `EYE_DAMAGE`, but never drops below 1 HP. With a held weapon that is the
//! hand. Shots, thorns and statuses don't set it off.
//!
//! Hooks: `rules_before_strike` and `rules_after_strike`.

use super::*;

/// Damage to the part that struck, whatever the blow was and whatever armour
/// it has. The first version gave the blow's own damage back, which Chig
/// found too strong (2026-12-24), so don't scale it up. GUESS.
pub const EYE_DAMAGE: i32 = 3;

/// What the rule notes about the body a melee blow is about to hit.
pub(super) struct EyeNote {
    /// The part that gives it the rule.
    by: &'static str,
    parts: usize,
}

impl Game {
    /// Before a blow: a note if the body it is aimed at would pay it back.
    pub(super) fn eye_before(&self, def: usize, atk: &Attack) -> Option<EyeNote> {
        if atk.range.is_some() {
            return None;
        }
        let body = &self.actors[def].body;
        let by = body.active_effects().find(|(_, e)| *e == ExtraEffect::EyeForAnEye).map(|(p, _)| p.name())?;
        Some(EyeNote { by, parts: body.parts.len() })
    }

    /// After the blow, by actor ids.
    pub(super) fn eye_after(&mut self, att_id: u32, def_id: u32, atk: &Attack, note: Option<EyeNote>) {
        let Some(note) = note.filter(|_| self.state == RunState::Playing) else { return };
        let (Some(att), Some(def)) = (self.index_of(att_id), self.index_of(def_id)) else { return };
        if self.actors[def].body.parts.len() >= note.parts {
            return;
        }
        let Some(part) = self.actors[att].body.part_mut(atk.source) else { return };
        let dmg = EYE_DAMAGE.min(part.hp - 1);
        if dmg <= 0 {
            return;
        }
        part.hp -= dmg;
        let name = part.name();
        let eye = status_fx::capitalised(&self.cause(def, note.by));
        let line = format!("{eye} takes an eye for an eye: {} {name} takes {dmg}.", self.owner(att));
        self.message(line);
        self.note_hit(att, Some(atk.source), HitKind::Hurt(dmg));
        self.note_limbs(att);
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::HUMAN_HAND;
    use crate::items::GREATSWORD;
    use crate::test_util::*;

    const MID: (i32, i32) = (25, 7);

    /// The player at `MID` beside a tough wolf that pays back blows.
    fn wolf_and_player() -> (Game, usize) {
        let mut g = bare_arena(1, MID);
        toughen(&mut g);
        let w = sturdy(&mut g, Species::Wolf, (26, 7));
        graft(&mut g, w, extra_with(ExtraEffect::EyeForAnEye), None);
        g.log.clear();
        (g, w)
    }

    fn a_leg(g: &Game, idx: usize) -> PartId {
        g.actors[idx].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id
    }

    /// The player's punch (or what the hand holds) for `damage`.
    fn blow(g: &Game, damage: i32) -> Attack {
        let mut atk = g.player().body.attacks()[player_attack(g, &HUMAN_HAND)].clone();
        atk.damage = (damage, damage);
        atk
    }

    fn hp(g: &Game, part: PartId) -> i32 {
        g.player().body.part(part).unwrap().hp
    }

    /// Hit the wolf's leg for more than it has, again if the torso throws
    /// itself in the way.
    fn take_a_leg(g: &mut Game, w: usize) {
        let (leg, atk) = (a_leg(g, w), blow(g, 20));
        g.actors[w].body.part_mut(leg).unwrap().hp = 1;
        for _ in 0..100 {
            g.strike(0, w, &atk, Some(leg), 100);
            if g.actors[w].body.part(leg).is_none() {
                return;
            }
        }
        panic!("the leg is still on: {:?}", g.log);
    }

    #[test]
    fn the_hand_that_takes_a_part_pays() {
        let (mut g, w) = wolf_and_player();
        let hand = blow(&g, 1).source;
        let before = hp(&g, hand);
        take_a_leg(&mut g, w);
        assert_eq!(hp(&g, hand), before - EYE_DAMAGE);
        assert!(logged(&g, "takes an eye for an eye: your human hand takes 3."), "{:?}", g.log);
    }

    #[test]
    fn a_blow_that_takes_nothing_costs_nothing() {
        let (mut g, w) = wolf_and_player();
        let (leg, atk) = (a_leg(&g, w), blow(&g, 5));
        let before = hp(&g, atk.source);
        g.strike(0, w, &atk, Some(leg), 100);
        assert_eq!(hp(&g, atk.source), before);
    }

    #[test]
    fn it_never_takes_the_last_hit_point() {
        let (mut g, w) = wolf_and_player();
        let hand = blow(&g, 1).source;
        g.actors[0].body.part_mut(hand).unwrap().hp = 2;
        take_a_leg(&mut g, w);
        assert_eq!(hp(&g, hand), 1);
        g.log.clear();
        take_a_leg(&mut g, w);
        assert_eq!(hp(&g, hand), 1);
        assert!(!logged(&g, "eye for an eye"), "{:?}", g.log);
    }

    #[test]
    fn a_held_weapon_costs_the_hand_that_holds_it() {
        let (mut g, w) = wolf_and_player();
        let hand = blow(&g, 1).source;
        let sword = crate::items::Gear::new(g.ids().next(), &GREATSWORD);
        g.actors[0].body.hold(hand, sword).expect("two free hands");
        let sword = blow(&g, 1);
        assert!(sword.weapon.is_some());
        let before = hp(&g, sword.source);
        take_a_leg(&mut g, w);
        assert_eq!(hp(&g, sword.source), before - EYE_DAMAGE);
    }

    #[test]
    fn shots_are_free() {
        let (mut g, w) = wolf_and_player();
        let (leg, mut shot) = (a_leg(&g, w), blow(&g, 20));
        shot.range = Some(crate::items::default_throw_range(1));
        let (before, parts) = (hp(&g, shot.source), g.actors[w].body.parts.len());
        g.actors[w].body.part_mut(leg).unwrap().hp = 1;
        while g.actors[w].body.parts.len() == parts {
            g.strike(0, w, &shot, Some(leg), 100);
        }
        assert_eq!(hp(&g, shot.source), before, "a shot");
    }

    #[test]
    fn the_dead_ask_for_nothing() {
        // On a seed where the torso doesn't take the blow for the head.
        let (g, hand, before) = find_seed(1..50, |seed| {
            let (mut g, w) = wolf_and_player();
            g.rng = Rng::new(seed);
            let (head, atk, id) = (heads(&g.actors[w].body)[0], blow(&g, 20), g.actors[w].id);
            let before = hp(&g, atk.source);
            g.actors[w].body.part_mut(head).unwrap().hp = 1;
            g.strike(0, w, &atk, Some(head), 100);
            g.actor(id).is_none().then_some((g, atk.source, before))
        });
        assert_eq!(hp(&g, hand), before);
    }

    #[test]
    fn a_player_with_the_rule_is_paid_back_too() {
        let mut g = bare_arena(1, MID);
        toughen(&mut g);
        graft(&mut g, 0, extra_with(ExtraEffect::EyeForAnEye), None);
        let w = sturdy(&mut g, Species::Wolf, (26, 7));
        let mut bite = g.actors[w].body.attacks()[0].clone();
        bite.damage = (100, 100);
        let hand = find(&g.player().body, &HUMAN_HAND);
        let before = g.actors[w].body.part(bite.source).unwrap().hp;
        let parts = g.player().body.parts.len();
        g.actors[0].body.part_mut(hand).unwrap().hp = 1;
        while g.player().body.parts.len() == parts {
            g.strike(w, 0, &bite, Some(hand), 100);
        }
        assert_eq!(g.actors[w].body.part(bite.source).unwrap().hp, before - EYE_DAMAGE, "{:?}", g.log);
    }
}
