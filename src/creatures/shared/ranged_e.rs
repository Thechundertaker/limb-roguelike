//! Group E: natural ranged parts and the creatures built around them
//! (enemy AI and ranged handoff, section 6, 2026-12-15), split by creature
//! group. This file keeps the shared `*_e` ranged helpers and `body_e`, the kappa's water spout
//! and the shots the giant tarantula's hairs and the porcupine's quills
//! gained (those two parts stay in `bugs` and `mundane`; their shots are
//! `HAIR_FLICK` and `QUILL_VOLLEY` here). The five species are in
//! `arthropods_ranged` (giant bolas spider, giant pistol shrimp),
//! `mundane_ranged` (spitting cobra, llama) and `beasts_ranged`
//! (thunderbird). The rules are the existing natural ranged ones in
//! `game::status_fx`. Every number is a GUESS.

use crate::body::*;
use crate::element::Element;
use crate::items::RangeDef;
use crate::status::{Inflict, StatusKind::*};
use Category::{Extra as X, Structural as S};
use LimbPos::Lower;

// ---- Local helpers (the shared part and body helpers are in `creatures::parts`) ----

/// Natural shots lose this much hit chance per tile past the first, like
/// group C's. GUESS.
const SHOT_FALLOFF_E: f32 = 5.0;

/// A natural shot out to `max` tiles. `damage` (0, 0) carries only its
/// status.
#[allow(clippy::too_many_arguments)] // reads like the handoff table
pub(crate) const fn shot_e(
    verb: &'static str,
    damage: (i32, i32),
    size: i32,
    kind: DamageType,
    max: i32,
    charges: u32,
    recharge: u32,
    inflict: Option<Inflict>,
) -> NaturalRanged {
    NaturalRanged {
        verb,
        damage,
        size,
        kind,
        range: RangeDef { min: 1, max, falloff: SHOT_FALLOFF_E },
        charges,
        recharge,
        inflict,
    }
}

/// An extra that is only its shot (and any effects of its own).
pub(crate) const fn shooter_e(
    name: &'static str,
    max_hp: i32,
    ranged: NaturalRanged,
    effects: &'static [ExtraEffect],
) -> PartDef {
    PartDef {
        name,
        category: Category::Extra,
        max_hp,
        size: 1,
        ranged: Some(ranged),
        extra: effects,
        point_bonus: 0.0,
        ..BLANK
    }
}

/// Head (0), torso (1), `legs` on the torso with their end pieces, then
/// extras on the head (0) or the torso (1).
pub(crate) fn body_e(
    ids: &mut IdGen,
    head: &'static PartDef,
    torso: &'static PartDef,
    legs: &[(&'static PartDef, Option<&'static PartDef>)],
    extras: &[(&'static PartDef, usize)],
) -> Body {
    let mut spec = vec![(head, None, Lower), (torso, Some(0), Lower)];
    spec.extend(legs.iter().map(|(leg, _)| (*leg, Some(1), Lower)));
    for (i, (_, end)) in legs.iter().enumerate() {
        if let Some(end) = end {
            spec.push((*end, Some(2 + i), Lower));
        }
    }
    spec.extend(extras.iter().map(|(def, at)| (*def, Some(*at), Lower)));
    build(ids, &spec)
}

/// A head that holds the body and one extra.
pub(crate) const HEAD_SLOTS_E: &[Category] = &[S, X];

// ---- Shots added to parts of existing creatures ----

/// Giant tarantula, on its urticating hairs (`bugs::URTICATING_HAIRS`):
/// a flicked cloud of hairs, 2 tiles, -2 accuracy for 3 turns, every 6
/// turns. GUESS.
pub const HAIR_FLICK: NaturalRanged =
    shot_e("flick", (0, 0), 1, DamageType::Blunt, 2, 1, 6, Some(Inflict::new(AccuracyDown, 2, 3)));
/// Porcupine, on its quills (`mundane::QUILLS`): 3 tiles, 1-2 sharp,
/// three volleys, regrown 10 turns after the last. GUESS.
pub const QUILL_VOLLEY: NaturalRanged = shot_e("shoot", (1, 2), 1, DamageType::Sharp, 3, 3, 10, None);

/// Torso extra: kappa. A jet of water that shoves what it hits: 3 tiles,
/// 1-2 element-only water, knocks the target back 1 tile, every 5 turns.
/// GUESS.
pub static WATER_SPOUT: PartDef = PartDef {
    element: Some(Element::Water),
    ..shooter_e(
        "water spout",
        2,
        shot_e("douse", (1, 2), 1, DamageType::Elemental, 3, 1, 5, None),
        &[ExtraEffect::Knockback(1)],
    )
};

#[cfg(test)]
mod tests {
    use super::*;
    use crate::creatures::arthropods_ranged::*;
    use crate::creatures::beasts_ranged::*;
    use crate::creatures::mundane_ranged::*;
    use crate::creatures::{bugs, mundane};
    use crate::game::{Action, Game, Shot, Species};
    use crate::status::StatusKind;

    const NEW_SPECIES: [(Species, &PartDef); 5] = [
        (Species::SpittingCobra, &SPITTING_FANGS),
        (Species::GiantBolasSpider, &BOLAS),
        (Species::GiantPistolShrimp, &PISTOL_CLAW),
        (Species::Llama, &CUD_POUCH),
        (Species::Thunderbird, &STORM_CREST),
    ];

    fn human_game(seed: u64) -> Game {
        let mut g = Game::arena(seed);
        let b = human(g.ids());
        g.set_player_body(b);
        g.actors.truncate(1);
        g.enemy_gear_chance = 0;
        g.actors[0].pos = (3, 4);
        g
    }

    /// One enemy `dx` tiles east that can't die and won't act.
    fn sturdy(g: &mut Game, species: Species, dx: i32) -> u32 {
        let id = g.place_only_enemy(species, (3 + dx, 4));
        for p in g.actors[1].body.parts.iter_mut() {
            p.hp = 100_000;
        }
        g.actors[1].energy = -1_000_000;
        id
    }

    fn graft(g: &mut Game, def: &'static PartDef) -> PartId {
        let torso = g.player().body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_TORSO)).unwrap().id;
        let part = Part::new(g.ids().next(), def, Lower);
        g.actors[0].body.add(part, Some(torso))
    }

    fn logged(g: &Game, needle: &str) -> bool {
        g.log.iter().any(|l| l.contains(needle))
    }

    #[test]
    fn the_new_shots_read_as_the_handoff_lists_them() {
        let d = |def: &PartDef| def.extra_text();
        assert_eq!(d(&SPITTING_FANGS), "spit: 3 tiles, -3 accuracy for 4 turns, every 6 turns (fire with T)");
        assert_eq!(d(&BOLAS), "sling: 4 tiles, -40 speed for 3 turns, every 5 turns (fire with T)");
        assert_eq!(d(&PISTOL_CLAW), "downside: seen from 3 more tiles away, snap: 3 tiles, 2-3 blunt + water, 30%: stunned for 1 turn, every 5 turns (fire with T)");
        assert_eq!(d(&CUD_POUCH), "spit: 3 tiles, -2 accuracy for 3 turns, every 6 turns (fire with T)");
        assert_eq!(
            d(&STORM_CREST),
            "downside: each use, you: -3 vision, -2 accuracy for 2 turns, blast: 5 tiles, 3-6 lightning, 25%: stunned for 1 turn, every 6 turns (fire with T)"
        );
        assert_eq!(
            d(&bugs::URTICATING_HAIRS),
            "melee attackers take 1 damage, flick: 2 tiles, -2 accuracy for 3 turns, every 6 turns (fire with T)"
        );
        assert_eq!(
            d(&mundane::QUILLS),
            "melee attackers take 2 sharp damage, -10 speed, shoot: 3 tiles, 1-2 sharp, 3 shots, regrow in 10 turns (fire with T)"
        );
        assert_eq!(
            d(&WATER_SPOUT),
            "its hits knock the target back 1 tile, douse: 3 tiles, 1-2 water, every 5 turns (fire with T)"
        );
    }

    #[test]
    fn every_new_part_is_in_the_catalogue_with_a_fair_value() {
        for (_, def) in NEW_SPECIES {
            assert!(part_index(def).is_some(), "{}", def.name);
            assert!(def.point_value() >= 1.5, "{}: a ranged extra beats a plain one", def.name);
        }
        assert!(part_index(&WATER_SPOUT).is_some());
        // 1.5 plus its size-1 Water affinity (0.15, unrounded per part).
        assert!((WATER_SPOUT.point_value() - 1.65).abs() < 1e-4);
        assert_eq!(bugs::URTICATING_HAIRS.point_value(), 2.0);
        assert_eq!(mundane::QUILLS.point_value(), 2.0); // 1.5 before review 3's thorns bonus
        let mut ids = IdGen::default();
        for (s, _) in NEW_SPECIES {
            for p in &s.body(&mut ids).parts {
                assert!(part_index(p.def).is_some(), "{} is missing from ALL_PARTS", p.def.name);
            }
        }
    }

    #[test]
    fn each_new_species_builds_with_its_shot() {
        let mut ids = IdGen::default();
        for (s, def) in NEW_SPECIES {
            let b = s.body(&mut ids);
            let part = b.parts.iter().find(|p| std::ptr::eq(p.def, def)).unwrap_or_else(|| panic!("{}", s.name()));
            let shots = b.ranged_attacks();
            assert_eq!(shots.len(), 1, "{}", s.name());
            assert_eq!(shots[0].source, part.id);
            assert_eq!(shots[0].range.unwrap().max, def.ranged.as_ref().unwrap().range.max);
            assert!(!b.attacks().is_empty(), "{} can fight up close too", s.name());
            assert_eq!(b.intelligence_tier(), 1, "{}: an ordinary animal head", s.name());
        }
        assert_eq!(
            NEW_SPECIES.map(|(s, _)| (s.key(), s.tier(), s.glyph())),
            [
                ("cobra", 2, 'c'),
                ("bolas-spider", 2, 's'),
                ("pistol-shrimp", 2, 's'),
                ("llama", 1, 'l'),
                ("thunderbird", 4, 'T')
            ]
        );
    }

    #[test]
    fn the_changed_creatures_have_their_shots() {
        let mut ids = IdGen::default();
        for (s, def) in [
            (Species::GiantTarantula, &bugs::URTICATING_HAIRS),
            (Species::Porcupine, &mundane::QUILLS),
            (Species::Kappa, &WATER_SPOUT),
        ] {
            let b = s.body(&mut ids);
            let part = b.parts.iter().find(|p| std::ptr::eq(p.def, def)).unwrap().id;
            assert!(b.ranged_attacks().iter().any(|a| a.source == part), "{}", s.name());
        }
        // The thorns still work: the effects are untouched.
        assert_eq!(mundane::QUILLS.extra, &[ExtraEffect::Thorns { damage: 2, sharp: true }, ExtraEffect::Speed(-10.0)]);
        assert_eq!(bugs::URTICATING_HAIRS.extra, &[ExtraEffect::Thorns { damage: 1, sharp: false }]);
    }

    #[test]
    fn a_spitting_cobra_blinds_you_from_range_then_recharges() {
        let mut g = human_game(5);
        let id = g.place_only_enemy(Species::SpittingCobra, (6, 4));
        let mut hit = false;
        for _ in 0..60 {
            g.actors[0].status.list.clear();
            g.player_act(Action::Wait);
            g.actors[0].pos = (3, 4);
            if let Some(e) = g.actors.iter_mut().find(|a| a.id == id) {
                e.pos = (6, 4);
            }
            if g.player().status.has(StatusKind::AccuracyDown) {
                hit = true;
                break;
            }
        }
        assert!(hit, "{:?}", g.log);
        assert!(logged(&g, "spitting cobra's spitting fangs (-3 accuracy, 4 turns)"), "{:?}", g.log);
        let cobra = g.actor(id).unwrap();
        let fangs = cobra.body.parts.iter().find(|p| std::ptr::eq(p.def, &SPITTING_FANGS)).unwrap().id;
        assert_eq!(cobra.status.charge(fangs, 1).0, 0, "the spit is recharging");
    }

    #[test]
    fn a_porcupine_has_three_volleys_then_regrows_them() {
        let mut g = human_game(6);
        let id = sturdy(&mut g, Species::Rat, 3);
        // The porcupine's own quills, grafted: 3 shots, then 10 turns.
        let quills = graft(&mut g, &mundane::QUILLS);
        let label = |g: &Game| g.shot_options().into_iter().find(|o| o.shot == Shot::Natural(quills)).unwrap().label;
        assert_eq!(label(&g), "shoot (quills) (3 left)");
        for _ in 0..3 {
            assert!(g.player_act(Action::Shoot { shot: Shot::Natural(quills), target: id }), "{:?}", g.log);
        }
        let opt = g.shot_options().into_iter().find(|o| o.shot == Shot::Natural(quills)).unwrap();
        assert_eq!(g.shot_chance(&opt.attack, id), Err("Recharging (9 turns).".to_string()));
        assert!(!g.player_act(Action::Shoot { shot: Shot::Natural(quills), target: id }));
        for _ in 0..10 {
            g.player_act(Action::Wait);
        }
        assert_eq!(label(&g), "shoot (quills) (3 left)");
        // And on the porcupine itself the same part carries the same shot.
        let r = Species::Porcupine.body(&mut IdGen::default());
        let part = r.parts.iter().find(|p| std::ptr::eq(p.def, &mundane::QUILLS)).unwrap();
        let shot = part.def.ranged.as_ref().unwrap();
        assert_eq!((shot.charges, shot.recharge, shot.damage, shot.range.max), (3, 10, (1, 2), 3));
    }

    #[test]
    fn a_porcupine_enemy_spends_its_three_volleys() {
        let mut g = human_game(7);
        let id = g.place_only_enemy(Species::Porcupine, (6, 4));
        let quills = g.actor(id).unwrap().body.parts.iter().find(|p| std::ptr::eq(p.def, &mundane::QUILLS)).unwrap().id;
        let mut emptied = false;
        for _ in 0..12 {
            g.player_act(Action::Wait);
            g.actors[0].pos = (3, 4);
            for p in g.actors[0].body.parts.iter_mut() {
                p.hp = p.def.max_hp;
            }
            let Some(e) = g.actors.iter_mut().find(|a| a.id == id) else { break };
            e.pos = (6, 4);
            if e.status.charge(quills, 3) == (0, 10) || e.status.charge(quills, 3).0 == 0 {
                emptied = true;
                break;
            }
        }
        assert!(emptied, "{:?}", g.log);
        assert_eq!(g.log.iter().filter(|l| l.contains("with its quills")).count(), 3, "{:?}", g.log);
    }

    #[test]
    fn the_kappas_water_spout_knocks_its_target_back() {
        let mut g = human_game(8);
        let spout = graft(&mut g, &WATER_SPOUT);
        let id = sturdy(&mut g, Species::Rat, 2);
        let mut pushed = false;
        for _ in 0..200 {
            if g.player_act(Action::Shoot { shot: Shot::Natural(spout), target: id }) {
                if g.actor(id).unwrap().pos == (6, 4) {
                    pushed = true;
                    break;
                }
            } else {
                g.player_act(Action::Wait);
            }
            g.actors[1].pos = (5, 4);
        }
        assert!(pushed, "{:?}", g.log);
        assert!(logged(&g, "You knock the rat back 1 tile."), "{:?}", g.log);
        // The kappa carries the spout on its shell.
        let k = Species::Kappa.body(&mut IdGen::default());
        let part = k.parts.iter().find(|p| std::ptr::eq(p.def, &WATER_SPOUT)).unwrap().id;
        let (holder, _) = k.holder_of(part).unwrap();
        assert_eq!(k.part(holder).unwrap().def.name, "kappa shell torso");
    }

    #[test]
    fn the_player_grafts_and_fires_each_new_part() {
        for (n, (s, def)) in NEW_SPECIES.into_iter().enumerate() {
            let mut g = human_game(20 + n as u64);
            let part = graft(&mut g, def);
            let id = sturdy(&mut g, Species::Rat, 2);
            let r = def.ranged.as_ref().unwrap();
            let opt = g
                .shot_options()
                .into_iter()
                .find(|o| o.shot == Shot::Natural(part))
                .unwrap_or_else(|| panic!("{}", s.name()));
            assert_eq!(opt.label, format!("{} ({})", r.verb, def.name));
            assert!(g.shot_chance(&opt.attack, id).is_ok());
            assert!(g.player_act(Action::Shoot { shot: Shot::Natural(part), target: id }), "{:?}", g.log);
            assert!(logged(&g, def.name), "{:?}", g.log);
            // One charge each: it now recharges for `recharge` turns.
            assert!(!g.player_act(Action::Shoot { shot: Shot::Natural(part), target: id }));
            for _ in 0..r.recharge {
                g.player_act(Action::Wait);
            }
            assert!(g.player_act(Action::Shoot { shot: Shot::Natural(part), target: id }), "{}: {:?}", s.name(), g.log);
        }
    }

    #[test]
    fn a_grafted_bolas_slows_what_it_hits() {
        let mut g = human_game(30);
        let bolas = graft(&mut g, &BOLAS);
        let id = sturdy(&mut g, Species::Rat, 2);
        let mut slowed = false;
        for _ in 0..100 {
            if !g.player_act(Action::Shoot { shot: Shot::Natural(bolas), target: id }) {
                g.player_act(Action::Wait);
            }
            if g.actor(id).unwrap().status.power(StatusKind::Slow) == 40 {
                slowed = true;
                break;
            }
        }
        assert!(slowed, "{:?}", g.log);
    }
}
