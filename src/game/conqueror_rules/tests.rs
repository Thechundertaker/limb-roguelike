//! Each special part's rule, for its owner and against it once broken.

use super::*;
use crate::body::PartDef;
use crate::creatures::alien_parts::BULB_SKULL;
use crate::creatures::conqueror_parts::*;
use crate::game::bombardment::SHELLING_EVERY;
use crate::game::claimed_limbs::{CLAIM_EVERY, MOST_CLAIMED};
use crate::save::{decode, encode};
use crate::test_util::*;

const ME: (i32, i32) = (25, 7);

/// The tough player at `ME`, and next to them a still, tough wolf with a mind
/// that can work the special part it wears. Also its index and the part.
fn owner_of(def: &'static PartDef) -> (Game, usize, PartId) {
    let mut g = bare_arena(1, ME);
    toughen(&mut g);
    let o = sturdy(&mut g, Species::Wolf, (ME.0 + 1, ME.1));
    graft(&mut g, o, &BULB_SKULL, None);
    let part = graft(&mut g, o, def, None);
    g.log.clear();
    (g, o, part)
}

fn break_part(g: &mut Game, idx: usize, part: PartId) {
    g.actors[idx].body.damage(part, 10_000);
    g.note_limbs(idx);
}

/// The blow of the player's first hand, for exactly `n`.
fn fist(g: &Game, idx: usize, n: i32) -> Attack {
    let mut atk = g.actors[idx].body.attacks().remove(0);
    atk.damage = (n, n);
    atk.damage_type = DamageType::Blunt;
    atk.weapon = None;
    atk
}

fn own_torso(g: &Game, idx: usize) -> PartId {
    torso(g, idx)
}

fn hp(g: &Game, idx: usize) -> i32 {
    g.actors[idx].body.parts.iter().map(|p| p.hp).sum()
}

// ---- Breaking ----

#[test]
fn a_special_part_breaks_for_good_and_says_once_what_it_does_now() {
    for def in CONQUEROR_PARTS {
        let (mut g, o, part) = owner_of(def);
        let rule = g.actors[o].body.part(part).unwrap().conqueror_rule().expect("a rule");
        assert_eq!(g.actors[o].body.conqueror_side(rule), Some(RuleSide::Owner), "{}", def.name);
        break_part(&mut g, o, part);
        assert!(
            logged(&g, &format!("The wolf's {} breaks for good. {}", def.name, turns_on_owner(rule))),
            "{:?}",
            g.log
        );
        let lines = g.log.len();
        let body = &mut g.actors[o].body;
        assert!(!body.is_spent(part));
        body.heal(part);
        body.heal_all();
        body.regenerate(50);
        let p = body.part(part).expect("stays on");
        assert_eq!((p.hp, p.broken, p.off_word()), (0, true, Some("broken")));
        assert_eq!(body.conqueror_side(rule), Some(RuleSide::Enemy));
        g.note_limbs(o);
        assert_eq!(g.log.len(), lines, "told once: {:?}", g.log);
    }
}

#[test]
fn healing_passes_a_broken_part_by() {
    let (mut g, o, part) = owner_of(&TRIBUTE_GLAND);
    break_part(&mut g, o, part);
    let body = &mut g.actors[o].body;
    for p in body.parts.iter_mut().filter(|p| p.id != part) {
        p.hp = p.max_hp();
    }
    let hurt = own_torso(&g, o);
    let body = &mut g.actors[o].body;
    body.part_mut(hurt).unwrap().hp -= 3;
    body.regenerate(3);
    let p = body.part(hurt).unwrap();
    assert_eq!(p.hp, p.max_hp(), "none of it went to waste");
    assert!(body.damaged_parts().is_empty());
}

#[test]
fn a_rule_rests_while_its_limb_is_down() {
    let (mut g, o, _) = owner_of(&LEASH_TENDRIL);
    let arm = graft(&mut g, o, &crate::body::HUMAN_ARM, None);
    let hand = graft(&mut g, o, &CLAIMING_HAND, Some(arm));
    g.actors[o].body.part_mut(hand).unwrap().disabled = true;
    assert_eq!(g.actors[o].body.conqueror_side(Rule::Claims), None);
}

#[test]
fn what_is_broken_and_claimed_survives_a_save() {
    let (mut g, o, part) = owner_of(&MIRROR_PLATE);
    break_part(&mut g, o, part);
    g.actors[o].rules.conqueror.claimed = vec![3, 4];
    let back = decode(&encode(&g).expect("saves")).expect("loads");
    assert!(back.actors[o].body.part(part).unwrap().broken);
    assert_eq!(back.actors[o].rules.conqueror.claimed, [3, 4]);
    assert_eq!(back.actors[o].rules.conqueror.turned, [Rule::Mirrors]);
}

// ---- Damage ----

#[test]
fn a_siege_spine_takes_a_third_off_the_other_parts_and_adds_one_once_broken() {
    let (mut g, o, spine) = owner_of(&SIEGE_SPINE);
    let other = g.actors[o].body.parts[0].id;
    assert_eq!(g.conqueror_damage(None, o, other, 9), 6);
    assert_eq!(g.conqueror_damage(None, o, other, 1), 1, "never nothing");
    assert_eq!(g.conqueror_damage(None, o, other, 0), 0);
    assert_eq!(g.conqueror_damage(None, o, spine, 9), 9, "not itself");
    assert!(logged(&g, "takes a third off every hit"));
    break_part(&mut g, o, spine);
    assert_eq!(g.conqueror_damage(None, o, other, 9), 12);
    assert_eq!(g.conqueror_damage(None, 0, g.player().body.parts[0].id, 9), 9, "nobody else's");
}

#[test]
fn an_executioners_arm_doubles_its_own_hits_on_badly_hurt_parts() {
    let (mut g, o, arm) = owner_of(&EXECUTIONERS_ARM);
    let atk = g.actors[o].body.attacks().into_iter().find(|a| a.source == arm).unwrap();
    let bite = g.actors[o].body.attacks().into_iter().find(|a| a.source != arm).unwrap();
    let mine = own_torso(&g, 0);
    assert_eq!(g.conqueror_damage(Some((o, &atk)), 0, mine, 5), 5, "whole");
    let half = g.player().body.part(mine).unwrap().max_hp() / 2;
    g.actors[0].body.part_mut(mine).unwrap().hp = half - 1;
    assert_eq!(g.conqueror_damage(Some((o, &atk)), 0, mine, 5), 10);
    assert_eq!(g.conqueror_damage(Some((o, &bite)), 0, mine, 5), 5, "only the arm");
    break_part(&mut g, o, arm);
    assert_eq!(g.conqueror_damage(Some((o, &atk)), 0, mine, 5), 5);
    let its = own_torso(&g, o);
    assert_eq!(g.conqueror_damage(None, o, its, 5), 5, "whole");
    g.actors[o].body.part_mut(its).unwrap().hp = 1;
    assert_eq!(g.conqueror_damage(None, o, its, 5), 10);
}

// ---- Tribute and mirror ----

#[test]
fn a_tribute_gland_pays_its_owner_then_whoever_strikes_it() {
    let (mut g, o, gland) = owner_of(&TRIBUTE_GLAND);
    // Both have room to heal.
    for i in [0, o] {
        for p in g.actors[i].body.parts.iter_mut() {
            p.hp = p.max_hp();
        }
        let t = torso(&g, i);
        g.actors[i].body.part_mut(t).unwrap().hp = 2;
    }
    let ids = (g.actors[0].id, g.actors[o].id);
    let before = (hp(&g, 0), hp(&g, o));
    g.pay_tribute(ids.1, ids.0, 7);
    assert_eq!((hp(&g, 0), hp(&g, o)), (before.0, before.1 + 3));
    g.pay_tribute(ids.0, ids.1, 7);
    assert_eq!(hp(&g, 0), before.0, "not while it works");
    assert!(logged(&g, "half the damage its owner does to you"));
    break_part(&mut g, o, gland);
    let before = (hp(&g, 0), hp(&g, o));
    g.pay_tribute(ids.0, ids.1, 7);
    g.pay_tribute(ids.1, ids.0, 7);
    assert_eq!((hp(&g, 0), hp(&g, o)), (before.0 + 3, before.1));
}

#[test]
fn a_mirror_plate_passes_on_every_third_hit() {
    let (mut g, o, plate) = owner_of(&MIRROR_PLATE);
    let blow = fist(&g, 0, 5);
    let its = fist(&g, o, 5);
    let mine = hp(&g, 0);
    for n in 1..=6 {
        assert!(g.test_strike(0, o, &blow, None).is_some_and(|d| d > 0));
        let lost = mine - hp(&g, 0);
        assert_eq!(lost > 0, n >= 3, "after {n} hits: {lost}");
    }
    assert_eq!(g.log.iter().filter(|l| l.contains("throws the hit back at your")).count(), 2, "{:?}", g.log);
    break_part(&mut g, o, plate);
    g.log.clear();
    for _ in 0..3 {
        g.test_strike(0, o, &blow, None);
    }
    assert!(!logged(&g, "mirror plate"), "{:?}", g.log);
    for _ in 0..3 {
        g.test_strike(o, 0, &its, None);
    }
    assert_eq!(
        g.log.iter().filter(|l| l.contains("mirror plate turns the hit on the wolf's")).count(),
        1,
        "{:?}",
        g.log
    );
}

// ---- Oath ----

#[test]
fn an_oath_bars_a_part_for_the_turn_after_it_struck() {
    let (mut g, o, _) = owner_of(&OATH_CROWN);
    let id = g.actors[o].id;
    let hits = |g: &Game| g.log.iter().filter(|l| l.starts_with("You ") && l.contains("with your")).count();
    let first = g.bump_attacks(g.player(), &g.actors[o]).len();
    assert!(first > 0);
    assert!(g.player_act(Action::Move(1, 0)));
    assert!(logged(&g, "you can't attack with the same part two turns in a row"), "{:?}", g.log);
    let made = hits(&g);
    // What it struck with sits the next turn out.
    let left = g.bump_attacks(g.player(), &g.actors[index(&g, id)]).len();
    assert!(left < first, "{left} of {first}");
    let used = g.actors[0].rules.sworn_strikes[0].part;
    let attack = g.player().body.attacks().iter().position(|a| a.source == used).unwrap();
    assert!(!g.player_act(Action::Attack { target: id, attack, aim: None }));
    assert!(logged(&g, "attacked last turn"), "{:?}", g.log);
    assert!(g.player_act(Action::Wait));
    assert!(g.player_act(Action::Move(1, 0)));
    assert!(hits(&g) > made);
}

#[test]
fn a_bump_with_everything_barred_says_why() {
    let (mut g, o, _) = owner_of(&OATH_CROWN);
    let turn = g.player_turns;
    let sources: Vec<PartId> = g.player().body.attacks().iter().map(|a| a.source).collect();
    for part in sources {
        g.actors[0].rules.sworn_strikes.push(SwornStrike { part, turn: turn - 1 });
    }
    assert!(g.bump_attacks(g.player(), &g.actors[o]).is_empty());
    assert!(!g.player_act(Action::Move(1, 0)));
    assert!(logged(&g, "everything you could attack with attacked last turn"), "{:?}", g.log);
}

#[test]
fn a_broken_oath_binds_its_owner_and_frees_the_player() {
    let (mut g, o, crown) = owner_of(&OATH_CROWN);
    let bite = g.actors[o].body.attacks()[0].source;
    g.note_sworn_strike(o, bite);
    g.actors[o].turns += 1;
    assert!(!g.oath_bars(&g.actors[o], bite));
    break_part(&mut g, o, crown);
    g.note_sworn_strike(o, bite);
    g.actors[o].turns += 1;
    assert!(g.oath_bars(&g.actors[o], bite));
    g.actors[o].turns += 1;
    assert!(!g.oath_bars(&g.actors[o], bite));
    assert!(!g.under_oath(0));
}

// ---- Leash ----

#[test]
fn a_leash_lets_the_player_no_further_than_three_tiles() {
    let (mut g, _, _) = owner_of(&LEASH_TENDRIL);
    for n in 1..LEASH_TILES {
        assert!(g.player_act(Action::Move(-1, 0)), "step {n}: {:?}", g.log);
    }
    assert!(!g.player_act(Action::Move(-1, 0)));
    assert!(logged(&g, "you can't get more than 3 tiles away"), "{:?}", g.log);
    assert!(g.player_act(Action::Move(0, 1)), "sideways is fine");
    assert!(g.conqueror_lines().iter().any(|l| l.contains("On a leash")));
}

#[test]
fn a_leash_takes_no_hold_from_afar_and_none_once_broken() {
    let (mut g, o, leash) = owner_of(&LEASH_TENDRIL);
    g.actors[o].pos = (ME.0 + 4, ME.1);
    assert!(g.player_act(Action::Move(-1, 0)));
    g.actors[o].pos = (g.player().pos.0 + 3, ME.1);
    assert!(!g.player_act(Action::Move(-1, 0)));
    break_part(&mut g, o, leash);
    assert!(g.player_act(Action::Move(-1, 0)));
}

#[test]
fn a_broken_leash_costs_its_owner_every_fourth_turn() {
    let (mut g, o, leash) = owner_of(&LEASH_TENDRIL);
    let energy = |g: &Game| g.actors[o].energy;
    let before = energy(&g);
    g.actors[o].turns = TRIP_EVERY;
    g.tick_leash(o);
    assert_eq!(energy(&g), before);
    break_part(&mut g, o, leash);
    let mut trips = 0;
    for turn in 1..=2 * TRIP_EVERY {
        g.actors[o].turns = turn;
        g.tick_leash(o);
        trips = (before - energy(&g)) / TURN;
    }
    assert_eq!(trips, 2);
}

// ---- Claimed limbs ----

/// Knock the player's limb `n` out with the owner's claiming hand.
fn claim(g: &mut Game, o: usize, n: usize) -> PartId {
    let limbs: Vec<PartId> =
        g.player().body.parts.iter().filter(|p| p.category() == Category::Limb).map(|p| p.id).collect();
    let down = g.player().body.limbs_down();
    g.actors[0].body.part_mut(limbs[n]).unwrap().hp = 0;
    g.note_limbs(0);
    let owner = g.actors[o].id;
    g.claim_limbs(owner, &down);
    limbs[n]
}

#[test]
fn a_blow_of_the_claiming_hand_that_downs_a_limb_claims_it() {
    let (mut g, o, hand) = owner_of(&CLAIMING_HAND);
    let arm = g.player().body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
    let mut atk = fist(&g, o, 6);
    atk.source = hand;
    // A torso may throw itself in the way.
    for _ in 0..60 {
        g.actors[0].body.part_mut(arm).unwrap().hp = 5;
        g.actors[0].body.refresh_disabled();
        g.test_strike(o, 0, &atk, Some(arm));
        if g.player().body.part(arm).unwrap().disabled {
            break;
        }
    }
    assert_eq!(g.actors[o].rules.conqueror.claimed, [arm]);
    assert!(logged(&g, "claims your"), "{:?}", g.log);
    // Another part's blow claims nothing.
    let (mut g, o, _) = owner_of(&CLAIMING_HAND);
    let note = g.conqueror_before_strike(o, 0, &g.actors[o].body.attacks()[0].clone());
    assert!(note.limbs_down.is_none());
    g.conqueror_after_strike(g.actors[o].id, 0, Some(5), note);
    assert!(g.actors[o].rules.conqueror.claimed.is_empty());
}

#[test]
fn a_claimed_limb_strikes_its_own_body_until_it_is_healed() {
    let (mut g, o, _) = owner_of(&CLAIMING_HAND);
    let arm = claim(&mut g, o, 0);
    assert!(g.conqueror_lines().iter().any(|l| l.contains("fights for the wolf")), "{:?}", g.conqueror_lines());
    let mut struck = 0;
    for turn in 1..=20 {
        g.actors[o].turns = turn;
        let before = hp(&g, 0);
        g.tick_claims(o);
        let hurt = hp(&g, 0) < before;
        assert!(!hurt || turn % CLAIM_EVERY == 0, "turn {turn}");
        struck += i32::from(hurt);
    }
    assert!(struck >= 8, "{struck}");
    assert_eq!(g.player().body.part(arm).unwrap().hp, 0, "never itself");
    g.actors[0].body.part_mut(arm).unwrap().hp = 1;
    g.note_limbs(0);
    let before = hp(&g, 0);
    g.actors[o].turns = 22;
    g.tick_claims(o);
    assert_eq!(hp(&g, 0), before);
    assert!(g.actors[o].rules.conqueror.claimed.is_empty());
}

#[test]
fn a_hand_holds_two_limbs_at_most_and_gives_them_back_when_it_breaks() {
    let (mut g, o, hand) = owner_of(&CLAIMING_HAND);
    let limbs = [0, 1, 2].map(|n| claim(&mut g, o, n));
    assert_eq!(g.actors[o].rules.conqueror.claimed, limbs[..MOST_CLAIMED]);
    break_part(&mut g, o, hand);
    let now = limbs.map(|l| g.player().body.part(l).map(|p| (p.hp, p.disabled)));
    assert_eq!(now, [Some((1, false)), Some((1, false)), Some((0, true))]);
    let before = (hp(&g, 0), hp(&g, o));
    g.actors[o].turns = CLAIM_EVERY;
    g.tick_claims(o);
    assert_eq!(hp(&g, 0), before.0);
    assert!(hp(&g, o) < before.1);
    assert!(logged(&g, "The broken claiming hand strikes the wolf's"), "{:?}", g.log);
}

// ---- Bombardment ----

#[test]
fn a_beacon_marks_tiles_the_player_can_leave_in_a_step() {
    let mut hits = 0;
    for seed in 0..30 {
        let (mut g, _, _) = owner_of(&BOMBARDMENT_BEACON);
        for _ in 0..seed {
            g.rng.next_u64();
        }
        let mut turns = 0;
        while g.shelled_tiles().is_empty() {
            assert!(g.player_act(Action::Wait));
            turns += 1;
            assert!(turns <= SHELLING_EVERY + 1);
        }
        assert!(logged(&g, "tiles light up around you"));
        let marked = g.rules.shelling.as_ref().unwrap().tiles.clone();
        assert!(g.way_out(&marked));
        let before = hp(&g, 0);
        let on = marked.contains(&ME);
        g.log.clear();
        assert!(g.player_act(Action::Wait));
        assert!(logged(&g, "The ship fires!"));
        assert_eq!(hp(&g, 0) < before, on, "seed {seed}");
        assert!(g.shelled_tiles().is_empty());
        hits += i32::from(on);
    }
    assert!(hits > 0);
}

#[test]
fn a_broken_beacon_draws_the_fire_on_its_owner() {
    let (mut g, o, beacon) = owner_of(&BOMBARDMENT_BEACON);
    while g.shelled_tiles().is_empty() {
        assert!(g.player_act(Action::Wait));
    }
    break_part(&mut g, o, beacon);
    for _ in 0..2 {
        let before = (hp(&g, 0), hp(&g, o));
        g.log.clear();
        while !logged(&g, "The ship fires at its own!") {
            assert!(g.player_act(Action::Wait));
            assert!(g.shelled_tiles().is_empty());
        }
        assert_eq!(hp(&g, 0), before.0);
        assert!(hp(&g, o) < before.1);
    }
}
