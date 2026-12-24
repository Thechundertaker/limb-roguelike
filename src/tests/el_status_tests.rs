//! Elemental damage build, status agent (handoff sections 5 and 6): Muddy,
//! Freezing, Rotting, clearing by the destructive cycle, affinity scaling
//! of statuses and auras, and poison spread with its 1-HP floor.

use crate::body::{Category, ExtraEffect, PartId};
use crate::element::Element;
use crate::game::{Action, Game, Species, ACT_THRESHOLD, PLAYER_ID};
use crate::status::{Inflict, StatusKind, FREEZE_POWER};
use crate::test_util::{elemented, extra_with, give, graft, human_game, logged, sturdy_east};

/// Give the actor at `idx` raw affinity `size` for `e` (its first part
/// becomes an `e` part of that size; it was the only element on it).
fn attune(g: &mut Game, idx: usize, e: Element, size: i32) {
    let p = &mut g.actors[idx].body.parts[0];
    p.def = elemented(p.def, e, size);
}

fn hp_sum(g: &Game, idx: usize) -> i32 {
    g.actors[idx].body.parts.iter().map(|p| p.hp).sum()
}

fn inflict(g: &mut Game, idx: usize, i: Inflict) -> bool {
    g.inflict(idx, i, "test", "the test", None)
}

// ---- Muddy ----

#[test]
fn muddy_takes_speed_and_evasion() {
    let mut g = human_game(1);
    sturdy_east(&mut g, Species::Rat, 1);
    let base_speed = g.actor_speed(&g.actors[1]);
    let base_eva = g.effective_evasion(&g.actors[0], &g.actors[1]);
    give(&mut g, 1, StatusKind::Muddy, 2, 3);
    assert_eq!(g.actor_speed(&g.actors[1]), base_speed - 20);
    // The lost speed counts through the speed gap, plus 2 from the mud.
    let gap = (base_speed - 20 - g.actor_speed(&g.actors[0])) / 10;
    let eva = g.actors[1].body.evasion();
    assert_eq!(g.effective_evasion(&g.actors[0], &g.actors[1]), eva - 2 + gap);
    assert_eq!(base_eva, eva + (base_speed - g.actor_speed(&g.actors[0])) / 10);
    assert_eq!(StatusKind::Muddy.detail(2).unwrap(), "-20 speed, -2 evasion");
}

// ---- Freezing ----

#[test]
fn freezing_stacks_to_frozen_loses_a_turn_then_ends() {
    let mut g = human_game(2);
    let base = g.actor_speed(g.player());
    let chill = Inflict::new(StatusKind::Freezing, 1, 3);
    assert!(inflict(&mut g, 0, chill));
    assert!(inflict(&mut g, 0, chill));
    assert_eq!(g.player().status.power(StatusKind::Freezing), 2, "reapplying adds power");
    assert_eq!(g.actor_speed(g.player()), base - 20);
    assert!(!logged(&g, "freeze solid"));
    assert!(inflict(&mut g, 0, chill));
    assert_eq!(g.player().status.power(StatusKind::Freezing), FREEZE_POWER);
    assert!(logged(&g, "You freeze solid!"), "{:?}", g.log);
    // The next turn is lost, then the Freezing is gone.
    g.actors[0].energy = ACT_THRESHOLD;
    g.player_act(Action::Wait);
    assert!(logged(&g, "You are frozen solid and lose a turn."), "{:?}", g.log);
    assert_eq!(g.player_turns, 1, "the input only passed the frozen turn");
    assert!(!g.player().status.has(StatusKind::Freezing));
    assert_eq!(g.actor_speed(g.player()), base);
    assert!(!g.loses_turn(0));
}

#[test]
fn a_creature_frozen_solid_loses_its_turn() {
    let mut g = human_game(3);
    sturdy_east(&mut g, Species::Rat, 1);
    give(&mut g, 1, StatusKind::Freezing, 2, 3);
    assert!(!g.loses_turn(1), "power 2 only slows");
    give(&mut g, 1, StatusKind::Freezing, 1, 3);
    assert!(g.loses_turn(1));
    assert!(logged(&g, "The rat is frozen solid and loses its turn."));
    assert!(!g.actors[1].status.has(StatusKind::Freezing));
}

// ---- Rotting ----

#[test]
fn rotting_adds_damage_to_the_struck_part_and_blocks_mulch() {
    let mut g = human_game(4);
    let parts: Vec<PartId> = g.player().body.parts.iter().map(|p| p.id).collect();
    let (rot, other) = (parts[1], parts[2]);
    assert!(g.inflict(0, Inflict::new(StatusKind::Rotting, 2, 3), "test", "the test", Some(rot)));
    assert_eq!(g.rot_damage_bonus(0, rot), 2);
    assert_eq!(g.rot_damage_bonus(0, other), 0);
    assert!(g.rot_blocks_mulch(0, rot));
    assert!(!g.rot_blocks_mulch(0, other));
    g.actors[0].status.list.clear();
    assert_eq!(g.rot_damage_bonus(0, rot), 0);
    assert!(!g.rot_blocks_mulch(0, rot));
}

#[test]
fn rotting_from_a_spray_rots_some_part() {
    let mut g = human_game(5);
    assert!(inflict(&mut g, 0, Inflict::new(StatusKind::Rotting, 1, 3)));
    let part = g.player().status.get(StatusKind::Rotting).unwrap().part.expect("a rotting part");
    assert!(g.player().body.part(part).is_some());
    assert_eq!(g.rot_damage_bonus(0, part), 1);
}

// ---- Clearing by the destructive cycle ----

#[test]
fn the_beating_element_clears_each_status() {
    let pairs = [
        (Element::Water, StatusKind::Burning),
        (Element::Fire, StatusKind::Bleed),
        (Element::Metal, StatusKind::Rotting),
        (Element::Wood, StatusKind::Muddy),
        (Element::Earth, StatusKind::Freezing),
    ];
    for (clearer, kind) in pairs {
        let mut g = human_game(6);
        give(&mut g, 0, kind, 1, 5);
        // Every other element leaves it alone.
        for e in Element::ALL.into_iter().filter(|e| *e != clearer) {
            g.element_contact(0, e);
            assert!(g.player().status.has(kind), "{e:?} must not clear {kind:?}");
        }
        g.element_contact(0, clearer);
        assert!(!g.player().status.has(kind), "{clearer:?} clears {kind:?}");
        let line = format!("The {} clears it: you are no longer {}.", clearer.name(), kind.adjective());
        assert!(logged(&g, &line), "{:?}", g.log);
    }
}

#[test]
fn an_elemental_poison_is_cleared_like_its_element() {
    let mut g = human_game(7);
    assert!(inflict(&mut g, 0, Inflict::new(StatusKind::Poison, 1, 5).with_element(Element::Wood)));
    assert_eq!(g.player().status.poison_element, Some(Element::Wood));
    g.element_contact(0, Element::Fire);
    assert!(g.player().status.has(StatusKind::Poison));
    g.element_contact(0, Element::Metal);
    assert!(!g.player().status.has(StatusKind::Poison));
    assert_eq!(g.player().status.poison_element, None);
    // A plain poison has no element to be beaten.
    give(&mut g, 0, StatusKind::Poison, 1, 5);
    for e in Element::ALL {
        g.element_contact(0, e);
    }
    assert!(g.player().status.has(StatusKind::Poison));
}

#[test]
fn a_landing_status_clears_what_its_element_beats() {
    let mut g = human_game(8);
    give(&mut g, 0, StatusKind::Bleed, 1, 5);
    assert!(inflict(&mut g, 0, Inflict::new(StatusKind::Burning, 1, 3)));
    assert!(!g.player().status.has(StatusKind::Bleed), "fire clears bleeding");
    assert!(g.player().status.has(StatusKind::Burning));
}

// ---- Affinity scaling ----

#[test]
fn affinity_scales_power_turns_and_chance() {
    let mut g = human_game(9);
    // Fire 32 resists metal: x0.5 (27% for the first 9 points on the
    // status curve, then 1% a point: 50% off).
    attune(&mut g, 0, Element::Fire, 32);
    let bleed = Inflict::new(StatusKind::Bleed, 4, 6);
    let got = g.scale_by_affinity(0, bleed).unwrap();
    assert_eq!((got.power, got.turns, got.chance), (2, 3, 50));
    // ... and is weak to water: x1.5.
    let chill = Inflict::new(StatusKind::Freezing, 2, 4).with_chance(50);
    let got = g.scale_by_affinity(0, chill).unwrap();
    assert_eq!((got.power, got.turns, got.chance), (3, 6, 75));
    // Same element is neutral; non-elemental statuses are untouched.
    let burn = Inflict::new(StatusKind::Burning, 3, 3);
    assert_eq!(g.scale_by_affinity(0, burn), Some(burn));
    let slow = Inflict::new(StatusKind::Slow, 50, 3);
    assert_eq!(g.scale_by_affinity(0, slow), Some(slow));
    // An elemental poison scales by its own element.
    let rot_poison = Inflict::new(StatusKind::Poison, 4, 4).with_element(Element::Metal);
    assert_eq!(g.scale_by_affinity(0, rot_poison).map(|i| i.power), Some(2));
}

#[test]
fn a_fraction_rolls_and_a_neutral_body_does_not() {
    let mut g = human_game(10);
    let bleed = Inflict::new(StatusKind::Bleed, 1, 3);
    let before = g.rng_state();
    assert_eq!(g.scale_by_affinity(0, bleed), Some(bleed));
    assert_eq!(g.rng_state(), before, "no roll for a neutral body");
    // Fire 5 vs metal: x0.8 (5 + 4.5 + 4 + 3.5 + 3 = 20% off). Power 1 ->
    // 0 or 1 by chance; turns 5 -> 4.
    attune(&mut g, 0, Element::Fire, 5);
    let mut whole = 0;
    let mut none = 0;
    for _ in 0..200 {
        match g.scale_by_affinity(0, Inflict::new(StatusKind::Bleed, 1, 5)) {
            Some(i) => {
                assert_eq!((i.power, i.turns, i.chance), (1, 4, 80));
                whole += 1;
            }
            None => none += 1,
        }
    }
    assert!((130..190).contains(&whole) && none > 10, "{whole} kept, {none} rounded away");
}

#[test]
fn no_status_at_a_multiplier_of_zero_or_below() {
    // The status curve reaches 100% off at 82 points (27% at 9, then 1%
    // a point); statuses never heal, they just can't take.
    for size in [90, 120] {
        let mut g = human_game(11);
        attune(&mut g, 0, Element::Fire, size);
        let bleed = Inflict::new(StatusKind::Bleed, 5, 5);
        assert_eq!(g.scale_by_affinity(0, bleed), None);
        assert!(!inflict(&mut g, 0, bleed));
        assert!(!g.player().status.has(StatusKind::Bleed));
        assert!(logged(&g, "The test can't take hold: you resist metal."), "{:?}", g.log);
    }
}

// ---- Auras ----

#[test]
fn auras_scale_with_the_victims_affinity() {
    let mut g = human_game(12);
    sturdy_east(&mut g, Species::Rat, 1);
    graft(&mut g, 1, extra_with(ExtraEffect::Aura(2, Inflict::new(StatusKind::Muddy, 2, 1))), None);
    assert_eq!(g.status_power(g.player(), StatusKind::Muddy), 2);
    // Wood beats earth: x0.72, 1.44 rounds to 1.
    attune(&mut g, 0, Element::Wood, 10);
    assert_eq!(g.status_power(g.player(), StatusKind::Muddy), 1);
    assert_eq!(g.auras_on(g.player())[0].1, 1);
    // Fire feeds earth: x1.28, 2.56 rounds to 3.
    attune(&mut g, 0, Element::Fire, 10);
    assert_eq!(g.status_power(g.player(), StatusKind::Muddy), 3);
    // At x0 (82 points or more) the aura does nothing and isn't listed.
    attune(&mut g, 0, Element::Wood, 90);
    assert_eq!(g.status_power(g.player(), StatusKind::Muddy), 0);
    assert!(g.auras_on(g.player()).is_empty());
    assert!(g.status_lines(g.player()).is_empty());
}

#[test]
fn a_burning_aura_scales_too() {
    let burn_hp = |size: i32| {
        let mut g = human_game(13);
        sturdy_east(&mut g, Species::Rat, 1);
        graft(&mut g, 1, extra_with(ExtraEffect::Aura(2, Inflict::new(StatusKind::Burning, 4, 1))), None);
        for p in g.actors[0].body.parts.iter_mut() {
            p.hp = 1000;
        }
        if size > 0 {
            attune(&mut g, 0, Element::Water, size);
            g.actors[0].body.parts[0].hp = 1000;
        }
        let before = hp_sum(&g, 0);
        g.end_turn_effects(PLAYER_ID);
        before - hp_sum(&g, 0)
    };
    assert_eq!(burn_hp(0), 4);
    // Water beats fire: x0.5 at 32 points, then nothing at x0 (82+).
    assert_eq!(burn_hp(32), 2);
    assert_eq!(burn_hp(90), 0);
}

// ---- Poison spread ----

#[test]
fn poison_spreads_over_the_body() {
    let mut g = human_game(14);
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = 1000;
    }
    let before = hp_sum(&g, 0);
    give(&mut g, 0, StatusKind::Poison, 6, 3);
    g.end_turn_effects(PLAYER_ID);
    assert_eq!(hp_sum(&g, 0), before - 6);
    let hurt = g.player().body.parts.iter().filter(|p| p.hp < 1000).count();
    assert!(hurt >= 2, "spread over {hurt} parts: {:?}", g.log);
}

#[test]
fn poison_never_takes_a_part_below_one_hp() {
    let mut g = human_game(15);
    let n = g.player().body.parts.len();
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = 1;
    }
    give(&mut g, 0, StatusKind::Poison, 50, 3);
    g.end_turn_effects(PLAYER_ID);
    assert_eq!(g.player().body.parts.len(), n);
    assert!(g.player().body.parts.iter().all(|p| p.hp == 1));
    assert!(g.state == crate::game::RunState::Playing);
}

#[test]
fn a_poison_whose_element_beats_the_part_destroys_it() {
    // An Earth part on a rat, every part at 1 HP. A Water poison (earth
    // beats water) and a plain one spare it; a Wood poison destroys it.
    let run = |element: Option<Element>| {
        let mut g = human_game(16);
        sturdy_east(&mut g, Species::Rat, 1);
        let leg = g.actors[1].body.parts.iter().position(|p| p.category() == Category::Limb).unwrap();
        let p = &mut g.actors[1].body.parts[leg];
        p.def = elemented(p.def, Element::Earth, p.def.size);
        let leg = p.id;
        for p in g.actors[1].body.parts.iter_mut() {
            p.hp = 1;
        }
        let n = g.actors[1].body.parts.len();
        give(&mut g, 1, StatusKind::Poison, 200, 3);
        g.actors[1].status.poison_element = element;
        let id = g.actors[1].id;
        g.end_turn_effects(id);
        let rat = g.actor(id).expect("the rat lives");
        (rat.body.part(leg).is_some(), rat.body.parts.len() < n, rat.body.parts.iter().all(|p| p.hp == 1))
    };
    assert_eq!(run(None), (true, false, true));
    assert_eq!(run(Some(Element::Water)), (true, false, true));
    let (leg_on, _, rest_at_one) = run(Some(Element::Wood));
    assert!(!leg_on, "the wood poison destroys the earth leg");
    assert!(rest_at_one, "the other parts stay at 1 HP");
}
