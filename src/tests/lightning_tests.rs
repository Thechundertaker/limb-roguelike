//! Lightning's statuses (handoff/lightning-statuses-build-handoff.md):
//! Numbed (one part goes dead), Static charge (the next hits deal more
//! and jump) and the lightning potions.

use crate::body::{self, Category, LimbPos, PartId, HUMAN_ARM, HUMAN_FOOT, HUMAN_HAND, HUMAN_HEAD, HUMAN_LEG};
use crate::consumables::{Consumable, PotionKind};
use crate::element::Element;
use crate::game::{Action, ConsumableSource, Cut, Game, RunState, Species, PLAYER_ID};
use crate::items::GREATSWORD;
use crate::status::{Inflict, StatusKind, STATIC_HITS, STATIC_POWER, STATIC_TURNS};
use crate::test_util::{all_of, bare_arena, find, human_game, index, logged, par_seeds, spawn, sturdy, tough, toughen};

fn numb(g: &mut Game, idx: usize, part: PartId, turns: i32) {
    assert!(g.inflict(idx, Inflict::new(StatusKind::Numbed, 0, turns), "test", "the test", Some(part)));
    assert_eq!(numbed(g, idx), vec![part]);
}

fn numbed(g: &Game, idx: usize) -> Vec<PartId> {
    g.actors[idx].body.parts.iter().filter(|p| p.numbed).map(|p| p.id).collect()
}

fn charge(g: &mut Game, idx: usize) {
    assert!(g.inflict(
        idx,
        Inflict::new(StatusKind::StaticCharge, STATIC_POWER, STATIC_TURNS),
        "test",
        "the test",
        None
    ));
}

fn uses(g: &Game, idx: usize) -> u32 {
    g.actors[idx].status.get(StatusKind::StaticCharge).map_or(0, |s| s.uses)
}

fn hp(g: &Game, id: u32) -> i32 {
    g.actors[index(g, id)].body.parts.iter().map(|p| p.hp).sum()
}

// ---- Numbed ----

#[test]
fn a_numbed_hand_makes_no_attack_and_the_other_does() {
    let mut g = human_game(1);
    let hands = all_of(&g.player().body, &HUMAN_HAND);
    let before = g.player().body.attacks().len();
    numb(&mut g, 0, hands[0], 4);
    let b = &g.player().body;
    assert!(b.attacks().iter().all(|a| a.source != hands[0]));
    assert!(b.attacks().iter().any(|a| a.source == hands[1]));
    assert_eq!(b.attacks().len(), before - 1);
    assert_eq!(b.hands(), vec![hands[1]]);
    assert!(logged(&g, "is numbed by the test (4 turns)."), "{:?}", g.log);
    let name = b.part(hands[0]).unwrap().name();
    assert!(g.status_lines(g.player()).iter().any(|l| l.harmful && l.text == format!("Numbed ({name}, 4 turns)")));
}

#[test]
fn a_numbed_hand_keeps_its_weapon_but_cant_swing_it() {
    let mut g = human_game(2);
    let hands = all_of(&g.player().body, &HUMAN_HAND);
    let sword = crate::items::Gear::new(g.ids().next(), &GREATSWORD);
    let id = sword.id;
    g.actors[0].body.hold(hands[0], sword).unwrap();
    let grip = g.player().body.grip_with(id).unwrap().hands.clone();
    assert_eq!(grip.len(), 2, "both hands on it");
    // The helper hand counts too.
    for h in grip {
        numb(&mut g, 0, h, 4);
        assert!(g.player().body.attacks().iter().all(|a| a.weapon != Some(id)));
        assert!(g.actors[0].body.check_grips().is_empty(), "nothing drops");
        assert!(g.player().body.grip_with(id).is_some());
    }
    assert_eq!(g.player().body.carry_capacity(), human_game(2).player().body.carry_capacity());
}

#[test]
fn numbed_legs_slow_down_to_a_crawl_and_no_further() {
    let mut g = human_game(3);
    let full = g.player().body.speed();
    let legs = all_of(&g.player().body, &HUMAN_LEG);
    numb(&mut g, 0, legs[0], 4);
    let one = g.actor_speed(g.player());
    assert!(one < full);
    // Moving to the other leg frees the first.
    numb(&mut g, 0, legs[1], 4);
    assert_eq!(g.actor_speed(g.player()), one);
    // Every leg off: a legless body's speed.
    for p in g.actors[0].body.parts.iter_mut().filter(|p| p.category() == Category::Limb && p.pos == LimbPos::Lower) {
        p.numbed = true;
    }
    let mut bare = human_game(3).actors.remove(0).body;
    for l in all_of(&bare, &HUMAN_LEG) {
        bare.sever(l);
    }
    assert!(g.player().body.speed() > 0);
    assert_eq!(g.player().body.speed() - bare.speed(), 0);
}

#[test]
fn a_numbed_foot_or_arm_gives_its_limb_nothing() {
    let mut g = human_game(4);
    let foot = find(&g.player().body, &HUMAN_FOOT);
    let speed = g.player().body.speed();
    numb(&mut g, 0, foot, 4);
    assert!(g.player().body.speed() < speed);
    let mut g = human_game(4);
    let arm = find(&g.player().body, &HUMAN_ARM);
    let hand = all_of(&g.player().body, &HUMAN_HAND)
        .into_iter()
        .find(|h| g.player().body.parent(*h).unwrap().id == arm)
        .unwrap();
    let punch = |g: &Game| g.player().body.attacks().into_iter().find(|a| a.source == hand).unwrap().accuracy;
    let before = punch(&g);
    numb(&mut g, 0, arm, 4);
    assert!(punch(&g) < before, "the hand still punches, without the arm's aim");
}

#[test]
fn a_numbed_head_doesnt_bite_or_aim_but_keeps_you_alive_and_thinking() {
    let mut g = human_game(5);
    let head = find(&g.player().body, &HUMAN_HEAD);
    let (acc, mind) = (g.player().body.head_accuracy(), g.player().body.intelligence());
    assert!(acc > 0.0);
    numb(&mut g, 0, head, 4);
    let b = &g.player().body;
    assert!(b.is_alive());
    assert!(b.attacks().iter().all(|a| a.source != head));
    assert_eq!(b.head_accuracy(), 0.0);
    assert_eq!(b.vision(), 1, "sees what is next to it");
    assert_eq!(b.intelligence(), mind);
}

#[test]
fn a_numbed_part_keeps_its_passive_effects_and_loses_its_abilities() {
    use crate::body::{ExtraEffect, LimbPos, Part};
    let mut p = Part::new(
        1,
        crate::test_util::extra_with(ExtraEffect::Burst(2, 6, Inflict::new(StatusKind::Slow, 10, 2))),
        LimbPos::Lower,
    );
    assert_eq!(p.extras().count(), 1);
    p.numbed = true;
    assert_eq!(p.extras().count(), 0);
    let mut p = Part::new(1, crate::test_util::extra_with(ExtraEffect::Speed(10.0)), LimbPos::Lower);
    p.numbed = true;
    assert_eq!(p.extras().count(), 1);
}

#[test]
fn numbness_wears_off_after_its_turns() {
    let mut g = bare_arena(6, (3, 4));
    let hand = find(&g.player().body, &HUMAN_HAND);
    numb(&mut g, 0, hand, 4);
    for _ in 0..3 {
        assert!(g.player_act(Action::Wait));
        assert_eq!(numbed(&g, 0), vec![hand]);
    }
    assert!(g.player_act(Action::Wait));
    assert!(numbed(&g, 0).is_empty());
    assert!(!g.player().status.has(StatusKind::Numbed));
    assert!(logged(&g, "is no longer numb."), "{:?}", g.log);
}

#[test]
fn numbness_ends_with_its_part() {
    // Cut off, itself or with the arm holding it.
    for whole_arm in [false, true] {
        let mut g = human_game(7);
        let hand = find(&g.player().body, &HUMAN_HAND);
        let arm = g.player().body.parent(hand).unwrap().id;
        numb(&mut g, 0, hand, 50);
        g.test_cut(PLAYER_ID, if whole_arm { arm } else { hand }, "test", Cut::Sever);
        assert!(!g.player().status.has(StatusKind::Numbed));
        assert!(g.floor.iter().all(|(_, p)| !p.numbed), "a loose part isn't numb");
    }
    // Swapped out.
    let mut g = bare_arena(7, (3, 4));
    let hand = find(&g.player().body, &HUMAN_HAND);
    numb(&mut g, 0, hand, 50);
    let at = g.player().pos;
    crate::test_util::loose(&mut g, &HUMAN_HAND, at);
    assert!(g.player_act(Action::Replace { part: hand, source: crate::game::Source::Floor(0) }));
    assert!(numbed(&g, 0).is_empty());
    assert!(!g.player().status.has(StatusKind::Numbed));
}

#[test]
fn clarity_clears_numbness_and_not_the_charge() {
    let mut g = human_game(8);
    let hand = find(&g.player().body, &HUMAN_HAND);
    numb(&mut g, 0, hand, 50);
    charge(&mut g, 0);
    g.drink(0, Consumable::potion(PotionKind::Clarity, 1));
    assert!(numbed(&g, 0).is_empty());
    assert!(!g.player().status.has(StatusKind::Numbed));
    assert_eq!(uses(&g, 0), STATIC_HITS);
}

#[test]
fn no_element_clears_numbness() {
    let mut g = human_game(9);
    let hand = find(&g.player().body, &HUMAN_HAND);
    numb(&mut g, 0, hand, 50);
    for e in Element::ALL {
        g.element_contact(0, e);
    }
    assert_eq!(numbed(&g, 0), vec![hand]);
}

#[test]
fn lightning_affinity_shortens_numbness_and_strengthens_the_charge() {
    let mut g = human_game(10);
    let neutral = g.player().body.net_affinity();
    assert_eq!(
        (neutral.status_multiplier(Element::Lightning), neutral.good_status_multiplier(Element::Lightning)),
        (1.0, 1.0)
    );
    let head = find(&g.player().body, &HUMAN_HEAD);
    let def = g.player().body.part(head).unwrap().def;
    g.actors[0].body.part_mut(head).unwrap().def = body::elemented(def, Element::Lightning);
    let a = g.player().body.net_affinity();
    assert!(a.get(Element::Lightning) > 0.0);
    assert!(a.status_multiplier(Element::Lightning) < 1.0);
    assert!(a.good_status_multiplier(Element::Lightning) > 1.0);
    // The other five stay neutral to their own affinity, good and bad.
    let mut g = human_game(10);
    g.actors[0].body.part_mut(head).unwrap().def = body::elemented(def, Element::Fire);
    let a = g.player().body.net_affinity();
    assert_eq!((a.status_multiplier(Element::Fire), a.good_status_multiplier(Element::Fire)), (1.0, 1.0));
    // Lightning is strong against them.
    assert!(a.status_multiplier(Element::Lightning) > 1.0);
}

// ---- Static charge ----

/// The player at (3, 4), a rat to the east that can't die, and more
/// creatures. Returns the game and the target's index.
fn charged(seed: u64) -> (Game, usize) {
    let mut g = bare_arena(seed, (3, 4));
    toughen(&mut g);
    let t = sturdy(&mut g, Species::Rat, (4, 4));
    charge(&mut g, 0);
    (g, t)
}

/// Punch the target; `sure` hits, else misses.
fn punch(g: &mut Game, t: usize, sure: bool) -> Option<i32> {
    let atk = g.player().body.attacks().into_iter().find(|a| a.verb == "punch").unwrap();
    g.strike(0, t, &atk, None, if sure { 100 } else { 0 })
}

#[test]
fn a_charge_adds_damage_and_ends_after_its_hits() {
    let (mut g, t) = charged(11);
    let atk = g.player().body.attacks().into_iter().find(|a| a.verb == "punch").unwrap();
    assert_eq!(g.damage_after_statuses(0, t, &atk, 3), 3 + STATIC_POWER);
    assert!(punch(&mut g, t, false).is_none());
    assert_eq!(uses(&g, 0), STATIC_HITS, "a miss spends nothing");
    assert!(punch(&mut g, t, true).is_some());
    assert_eq!(uses(&g, 0), STATIC_HITS - 1);
    assert!(g.status_lines(g.player()).iter().any(|l| !l.harmful && l.text.contains("1 hit left")));
    assert!(punch(&mut g, t, true).is_some());
    assert!(!g.player().status.has(StatusKind::StaticCharge));
    assert_eq!(g.damage_after_statuses(0, t, &atk, 3), 3);
}

#[test]
fn the_charge_jumps_to_one_other_enemy_next_to_the_target() {
    let (mut g, t) = charged(12);
    let a = sturdy(&mut g, Species::Rat, (5, 4));
    let b = sturdy(&mut g, Species::Rat, (5, 5));
    let far = sturdy(&mut g, Species::Rat, (7, 4));
    let ids = [a, b, far].map(|i| g.actors[i].id);
    let before = ids.map(|i| hp(&g, i));
    let me = hp(&g, PLAYER_ID);
    punch(&mut g, t, true).unwrap();
    let lost: Vec<i32> = ids.iter().zip(before).map(|(i, h)| h - hp(&g, *i)).collect();
    assert_eq!(lost[0] + lost[1], 1, "one of the two, for 1: {lost:?}");
    assert_eq!(lost[2], 0, "not next to the target");
    assert_eq!(hp(&g, PLAYER_ID), me, "never the attacker");
    assert_eq!(uses(&g, 0), STATIC_HITS - 1, "a jump isn't a hit of its own");
    assert!(ids.iter().all(|i| !g.actors[index(&g, *i)].status.has(StatusKind::Numbed)));
    assert!(logged(&g, "Lightning jumps to"), "{:?}", g.log);
}

#[test]
fn with_no_one_next_to_the_target_nothing_jumps() {
    let (mut g, t) = charged(13);
    punch(&mut g, t, true).unwrap();
    assert!(!logged(&g, "Lightning jumps to"));
    assert_eq!(uses(&g, 0), STATIC_HITS - 1);
}

#[test]
fn a_creatures_charge_spares_its_friends() {
    let mut g = bare_arena(14, (3, 4));
    toughen(&mut g);
    let att = sturdy(&mut g, Species::Rat, (4, 4));
    let friend = sturdy(&mut g, Species::Rat, (3, 5));
    let friend = g.actors[friend].id;
    charge(&mut g, att);
    let before = hp(&g, friend);
    let atk = g.actors[att].body.attacks().remove(0);
    assert!(g.strike(att, 0, &atk, None, 100).is_some());
    assert_eq!(uses(&g, att), STATIC_HITS - 1);
    assert_eq!(hp(&g, friend), before);
}

#[test]
fn a_jump_can_kill_and_the_player_scores_it() {
    let (mut g, t) = charged(15);
    let r = spawn(&mut g, Species::Rat, (5, 4));
    let id = g.actors[r].id;
    for p in g.actors[r].body.parts.iter_mut() {
        p.hp = 1;
    }
    // Every part of it goes in one, so the kill is a matter of the part.
    let heads: Vec<PartId> =
        g.actors[r].body.parts.iter().filter(|p| p.category() != Category::Head).map(|p| p.id).collect();
    for h in heads {
        g.actors[r].body.destroy(h);
    }
    let kills = g.kills;
    punch(&mut g, t, true).unwrap();
    assert!(g.actor(id).is_none(), "{:?}", g.log);
    assert_eq!(g.kills, kills + 1);
    assert_eq!(g.state, RunState::Playing);
}

#[test]
fn an_unused_charge_fades() {
    let mut g = bare_arena(16, (3, 4));
    charge(&mut g, 0);
    for _ in 0..STATIC_TURNS {
        assert!(g.player().status.has(StatusKind::StaticCharge));
        assert!(g.player_act(Action::Wait));
    }
    assert!(!g.player().status.has(StatusKind::StaticCharge));
}

// ---- Potions ----

#[test]
fn the_three_lightning_potions_work() {
    let drink = |kind: PotionKind, potency: i32| {
        let mut g = human_game(17);
        g.consumables.push(Consumable::potion(kind, potency));
        assert!(g.player_act(Action::Use { source: ConsumableSource::Inventory(0), part: None }));
        g
    };
    let g = drink(PotionKind::Tonic(Element::Lightning), 2);
    assert_eq!((g.player().status.power(StatusKind::StaticCharge), uses(&g, 0)), (STATIC_POWER * 2, STATIC_HITS));
    assert!(logged(&g, "was a lightning tonic."));
    let g = drink(PotionKind::ElemPoison(Element::Lightning), 1);
    assert!(g.player().status.has(StatusKind::Poison));
    assert_eq!(g.player().status.poison_element, Some(Element::Lightning));
    let g = drink(PotionKind::Curse(Element::Lightning), 1);
    assert_eq!(numbed(&g, 0).len(), 1);
    assert!(logged(&g, "was a numbing potion."));
}

// ---- Saves ----

#[test]
fn numbness_and_the_charge_survive_a_save() {
    let mut g = human_game(18);
    let hand = find(&g.player().body, &HUMAN_HAND);
    numb(&mut g, 0, hand, 7);
    charge(&mut g, 0);
    let back = crate::save::decode(&crate::save::encode(&g).unwrap()).unwrap();
    assert_eq!(back.player().status.list, g.player().status.list);
    assert_eq!(numbed(&back, 0), vec![hand]);
    assert_eq!(uses(&back, 0), STATIC_HITS);
}

// ---- Locks ----

/// A pack of lightning biters around the player never keeps every part of
/// them dead, and never costs them a turn.
#[test]
fn a_lightning_pack_never_locks_the_player() {
    let worst = par_seeds(0..16, |seed| {
        let mut g = bare_arena(seed, (6, 6));
        toughen(&mut g);
        for pos in [(5, 5), (6, 5), (7, 5), (5, 6), (7, 6), (5, 7), (6, 7), (7, 7)] {
            let w = spawn(&mut g, Species::Wolf, pos);
            tough(&mut g, w);
            for p in g.actors[w].body.parts.iter_mut() {
                p.def = body::elemented(p.def, Element::Lightning);
            }
        }
        let (mut numb_turns, mut no_attack) = (0, 0);
        for turn in 0..400 {
            toughen(&mut g);
            let before = g.player_turns;
            g.player_act(if turn % 2 == 0 { Action::Move(1, 0) } else { Action::Wait });
            assert_eq!(g.state, RunState::Playing);
            assert!(g.player_turns <= before + 1, "seed {seed}: lost a turn");
            assert!(g.actors.iter().all(|a| a.body.parts.iter().filter(|p| p.numbed).count() <= 1));
            for a in &g.actors {
                let st = a.status.get(StatusKind::Numbed).and_then(|s| s.part);
                assert_eq!(st, a.body.parts.iter().find(|p| p.numbed).map(|p| p.id));
            }
            assert!(!g.player().status.has(StatusKind::Stun));
            numb_turns += g.player().status.has(StatusKind::Numbed) as u32;
            no_attack += g.player().body.attacks().is_empty() as u32;
        }
        assert!(numb_turns > 0, "seed {seed}: never numbed");
        no_attack
    });
    assert!(worst.iter().all(|n| *n == 0), "turns without any attack: {worst:?}");
}

#[test]
fn a_split_copy_is_numb_in_the_same_part() {
    let mut g = bare_arena(19, (3, 4));
    toughen(&mut g);
    let o = Species::ALL
        .into_iter()
        .find(|s| s.body(&mut Default::default()).parts.iter().any(|p| p.has_extra(crate::body::ExtraEffect::Split)))
        .unwrap();
    let i = spawn(&mut g, o, (4, 4));
    tough(&mut g, i);
    let at = g.actors[i].body.parts.len() - 1;
    let part = g.actors[i].body.parts[at].id;
    numb(&mut g, i, part, 50);
    let blade = crate::items::Gear::new(g.ids().next(), &crate::items::KNIFE);
    let hand = find(&g.player().body, &HUMAN_HAND);
    g.actors[0].body.hold(hand, blade).unwrap();
    let cut = g.player().body.attacks().into_iter().find(|a| a.weapon.is_some()).unwrap();
    let n = g.actors.len();
    for _ in 0..50 {
        if g.actors.len() > n {
            break;
        }
        g.strike(0, i, &cut, None, 100);
    }
    let copy = g.actors.last().unwrap();
    assert_eq!(g.actors.len(), n + 1, "it split");
    let s = copy.status.get(StatusKind::Numbed).unwrap().part.unwrap();
    assert_eq!(copy.body.parts.iter().position(|p| p.id == s), Some(at));
}
