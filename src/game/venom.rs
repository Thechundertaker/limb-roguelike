//! Roster batch 3, group D1 rules: venom. A part whose own attack carries
//! `ExtraEffect::StrikeInflict` (a stinger, a scorpion's tail) puts the
//! status on whatever that attack hits. Hooked from `on_hit_effects`
//! (group C), so it fires only on melee hits that did damage.

use super::element_fx::inflict_with_element;
use super::*;
use crate::body::PartDef;
use crate::creatures::effects_a::own_effects;
use crate::status::Inflict;

/// Whether an extra lends its `StrikeInflict` to the part it grows on:
/// it has no attack of its own to carry it.
pub(crate) fn lends_strike(def: &PartDef) -> bool {
    def.category == Category::Extra
        && def.attack.is_none()
        && def.extra.iter().any(|e| matches!(e, ExtraEffect::StrikeInflict(_)))
}

impl Game {
    /// Hook in `on_hit_effects`: the attacking part's own venom.
    pub(super) fn inflict_by_strike(&mut self, att: usize, def: usize, atk: &Attack, target: PartId) {
        // A weapon held in the part is not the part's own attack: a knife
        // in a venomous or burning hand carries neither (consistency
        // audit, finding 45).
        if atk.range.is_some() || atk.weapon.is_some() {
            return;
        }
        let body = &self.actors[att].body;
        let Some((name, own)) = body.part(atk.source).map(|p| (p.name(), p.def)) else { return };
        let source = self.actors[att].name();
        let mut lent: Vec<(&'static str, Inflict)> = Vec::new();
        for e in own_effects(body, atk.source) {
            if let ExtraEffect::StrikeInflict(i) = e {
                lent.push((name, inflict_with_element(i, own)));
            }
        }
        // An extra with no attack of its own lends its `StrikeInflict` to
        // the part it grows on (the hellhound maw: only the head that has
        // it bites with fire, not every head on the body).
        for c in body
            .children(atk.source)
            .into_iter()
            .filter_map(|c| body.part(c))
            .filter(|c| lends_strike(c.def) && !c.is_shut_down())
        {
            for e in c.extras() {
                if let ExtraEffect::StrikeInflict(i) = e {
                    lent.push((c.name(), inflict_with_element(i, c.def)));
                }
            }
        }
        for (name, i) in lent {
            let cause = self.cause(att, name);
            self.inflict(def, i, source, &cause, Some(target));
        }
    }
}

#[cfg(test)]
mod tests {
    use super::*;
    use crate::body::HUMAN_TORSO;
    use crate::creatures::effects_d1::{SCORPION_PINCER, SCORPION_TAIL, VENOM_STINGER};
    use crate::status::StatusKind;
    use crate::test_util::{human_game, logged, sturdy_east};

    /// One enemy next to the player that can't die and won't act.
    fn sturdy(g: &mut Game, species: Species) -> u32 {
        sturdy_east(g, species, 1)
    }

    fn attack_from(g: &Game, idx: usize, def: &'static crate::body::PartDef) -> Attack {
        let body = &g.actors[idx].body;
        let src = body.parts.iter().find(|p| std::ptr::eq(p.def, def)).unwrap().id;
        body.attacks().into_iter().find(|a| a.source == src).unwrap()
    }

    fn player_torso(g: &Game) -> PartId {
        g.player().body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_TORSO)).unwrap().id
    }

    #[test]
    fn a_wasp_sting_poisons_but_its_bite_does_not() {
        let mut g = human_game(1);
        sturdy(&mut g, Species::GiantWasp);
        let torso = player_torso(&g);
        let bite = g.actors[1].body.attacks().into_iter().find(|a| a.verb == "bite").unwrap();
        g.on_hit_effects(1, 0, &bite, torso);
        assert!(!g.player().status.has(StatusKind::Poison), "a bite carries no venom");
        let sting = attack_from(&g, 1, &VENOM_STINGER);
        g.on_hit_effects(1, 0, &sting, torso);
        let s = g.player().status.get(StatusKind::Poison).unwrap();
        assert_eq!((s.power, s.turns, s.source), (1, 3, "giant wasp"));
        assert!(
            logged(&g, "You are poisoned by the giant wasp's venom stinger (1 damage a turn, 3 turns)."),
            "{:?}",
            g.log
        );
    }

    #[test]
    fn a_scorpion_tail_poisons_harder_and_its_pincers_not_at_all() {
        let mut g = human_game(2);
        sturdy(&mut g, Species::GiantScorpion);
        let torso = player_torso(&g);
        let pinch = attack_from(&g, 1, &SCORPION_PINCER);
        g.on_hit_effects(1, 0, &pinch, torso);
        assert!(!g.player().status.has(StatusKind::Poison));
        let sting = attack_from(&g, 1, &SCORPION_TAIL);
        g.on_hit_effects(1, 0, &sting, torso);
        assert_eq!(g.player().status.power(StatusKind::Poison), 2);
        // A ranged copy of the sting (not that it has one) carries nothing.
        g.actors[0].status.list.clear();
        let mut thrown = sting.clone();
        thrown.range = Some(RangeDef { min: 1, max: 6, falloff: 0.0 });
        g.on_hit_effects(1, 0, &thrown, torso);
        assert!(!g.player().status.has(StatusKind::Poison));
    }

    // An extra with no attack lends its `StrikeInflict` to the part it
    // grows on, and to no other: one cerberus head bites with fire.
    #[test]
    fn only_the_cerberus_head_with_the_hellhound_maw_sets_alight() {
        use crate::creatures::mutation_extras::HELLHOUND_MAW;
        assert!(lends_strike(&HELLHOUND_MAW));
        assert!(!lends_strike(&VENOM_STINGER), "a stinger carries its own");
        let burn = HELLHOUND_MAW
            .extra
            .iter()
            .find_map(|e| if let ExtraEffect::StrikeInflict(i) = e { Some(*i) } else { None })
            .unwrap();
        assert_eq!((burn.kind, burn.power, burn.chance), (StatusKind::Burning, 1, 35));
        assert_eq!(
            HELLHOUND_MAW.extra_text(),
            "hits of the part it grows on: 35%: burning (1 damage a turn, stand still to put out) for 2 turns"
        );
        let mut g = human_game(4);
        sturdy(&mut g, Species::Cerberus);
        let torso = player_torso(&g);
        let body = &g.actors[1].body;
        let maw = body.parts.iter().find(|p| std::ptr::eq(p.def, &HELLHOUND_MAW)).unwrap().id;
        let head = body.parent(maw).unwrap().id;
        let bites: Vec<Attack> = body.attacks().into_iter().filter(|a| a.verb == "bite").collect();
        assert_eq!(bites.len(), 3);
        for bite in &bites {
            let mut burned = 0;
            for _ in 0..200 {
                g.actors[0].status.list.clear();
                g.on_hit_effects(1, 0, bite, torso);
                burned += g.player().status.has(StatusKind::Burning) as i32;
            }
            if bite.source == head {
                assert!((40..=100).contains(&burned), "about 35% of 200: {burned}");
            } else {
                assert_eq!(burned, 0, "another head's bite is no fire");
            }
        }
        assert!(logged(&g, "the cerberus's hellhound maw"), "{:?}", g.log);
        // With the maw gone the head bites like the others.
        g.actors[1].body.sever(maw);
        g.actors[0].status.list.clear();
        for bite in &bites {
            for _ in 0..100 {
                g.on_hit_effects(1, 0, bite, torso);
            }
        }
        assert!(!g.player().status.has(StatusKind::Burning));
    }

    #[test]
    fn a_player_with_a_stinger_poisons_what_it_stings() {
        let mut g = human_game(3);
        let b = crate::creatures::bugs::giant_wasp(g.ids());
        g.set_player_body(b);
        sturdy(&mut g, Species::Rat);
        let sting = attack_from(&g, 0, &VENOM_STINGER);
        let target = g.actors[1].body.parts[1].id;
        g.on_hit_effects(0, 1, &sting, target);
        assert_eq!(g.actors[1].status.power(StatusKind::Poison), 1);
        assert!(logged(&g, "The rat is poisoned by your venom stinger"), "{:?}", g.log);
    }

    #[test]
    fn fire_ants_poison_in_a_real_fight() {
        // The hook runs from `strike`: let a fire ant bump the player.
        let poisoned = (0..20).any(|seed| {
            let mut g = human_game(100 + seed);
            g.place_only_enemy(Species::GiantFireAnt, (4, 4));
            for _ in 0..6 {
                g.player_act(Action::Wait);
            }
            logged(&g, "poisoned by the giant fire ant's venom stinger")
        });
        assert!(poisoned);
    }
}
