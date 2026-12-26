//! Boss and alien fights that drag on (`game::drawn_out`).

use super::alien_fight_tests::{aliens, at};
use super::boss_floor_tests::{boss_id, on_boss_floor, phase, walk_in};
use crate::body::{Attack, Body};
use crate::game::alien_fights::Stop;
use crate::game::boss_floor::Phase;
use crate::game::drawn_out::{JEERING_TURNS, LONGEST_FIGHT, STANDOFF_TURNS, WORSE_EVERY};
use crate::game::{Game, PLAYER_ID};
use crate::save::{decode, encode};
use crate::test_util::{bare_arena, index, logged, sturdy_player};

const GIVES_WAY: &str = "A thick red mist fills the arena";
const CALM: &str = "The booing dies down";

/// Shut in with the boss of floor 5, the first turn of the fight over.
fn in_the_arena(seed: u64) -> Game {
    let mut g = on_boss_floor(seed, 5);
    sturdy_player(&mut g);
    walk_in(&mut g);
    assert_eq!(phase(&g), Phase::Fighting);
    g
}

/// `n` turns pass in which nobody does anything.
fn idle(g: &mut Game, n: u32) {
    (0..n).for_each(|_| g.test_drawn_out_turn());
}

fn total(b: &Body) -> i32 {
    b.parts.iter().map(|p| p.hp).sum()
}

/// Armour every part of a body past any blow.
fn armour_up(b: &mut Body) {
    b.parts.iter_mut().for_each(|p| p.organ.armour = 1000);
}

/// The damage of a sure hit with `atk`.
fn sure_hit(g: &mut Game, att: usize, def: usize, atk: &Attack) -> i32 {
    g.strike(att, def, atk, None, 100).unwrap_or(0)
}

/// The boss's first attack that does damage.
fn boss_attack(g: &Game) -> Attack {
    let body = &g.actors[index(g, boss_id(g))].body;
    body.attacks().into_iter().find(|a| a.damage.1 > 0).expect("a boss with an attack")
}

#[test]
fn armour_gives_way_after_fifty_turns_without_progress_and_more_with_time() {
    let mut g = in_the_arena(1);
    idle(&mut g, STANDOFF_TURNS - 2);
    assert_eq!(g.least_damage(), 0);
    assert!(!logged(&g, GIVES_WAY));
    idle(&mut g, 1);
    assert_eq!(g.least_damage(), 1);
    assert!(logged(&g, GIVES_WAY));
    idle(&mut g, WORSE_EVERY);
    assert_eq!(g.least_damage(), 2);
}

#[test]
fn the_crowd_boos_for_five_turns_before_the_mist() {
    let mut g = in_the_arena(1);
    idle(&mut g, STANDOFF_TURNS - JEERING_TURNS - 2);
    let before = g.log.len();
    idle(&mut g, JEERING_TURNS + 1);
    let jeers: Vec<String> = g.log[before..].to_vec();
    assert_eq!(jeers.len() as u32, JEERING_TURNS + 1, "{jeers:?}");
    assert!(jeers[..5].iter().all(|j| j.ends_with('"')), "{jeers:?}");
    assert!(jeers[5].contains(GIVES_WAY), "{jeers:?}");
    let mut each = jeers.clone();
    each.sort();
    each.dedup();
    assert_eq!(each.len(), jeers.len(), "one of them twice: {jeers:?}");
    let after = g.log.len();
    idle(&mut g, 30);
    assert_eq!(g.log.len(), after, "the mist comes once, and nobody boos in it");
}

#[test]
fn blood_calms_the_crowd() {
    let mut g = in_the_arena(1);
    idle(&mut g, STANDOFF_TURNS - 2);
    assert!(!logged(&g, CALM));
    g.actors[0].body.parts.iter_mut().max_by_key(|p| p.hp).expect("a part").hp -= 1;
    idle(&mut g, 1);
    assert!(logged(&g, CALM));
    let lines = g.log.len();
    idle(&mut g, STANDOFF_TURNS - JEERING_TURNS - 1);
    assert_eq!(g.log.len(), lines);
    idle(&mut g, 1);
    assert_eq!(g.log.len(), lines + 1, "they start again");
}

#[test]
fn a_new_low_on_either_side_starts_the_count_again() {
    for boss_hurt in [false, true] {
        let mut g = in_the_arena(1);
        idle(&mut g, STANDOFF_TURNS - 2);
        let who = if boss_hurt { index(&g, boss_id(&g)) } else { 0 };
        let part = g.actors[who].body.parts.iter_mut().max_by_key(|p| p.hp).expect("a part");
        part.hp -= 1;
        idle(&mut g, STANDOFF_TURNS - 1);
        assert_eq!(g.least_damage(), 0, "boss hurt: {boss_hurt}");
        idle(&mut g, 2);
        assert_eq!(g.least_damage(), 1);
    }
}

#[test]
fn hurting_and_healing_the_same_wound_is_no_progress() {
    let mut g = in_the_arena(1);
    let part = g.actors[0].body.parts.iter().max_by_key(|p| p.hp).expect("a part").id;
    for turn in 0..=STANDOFF_TURNS + 2 {
        g.actors[0].body.part_mut(part).expect("the part").hp += if turn % 2 == 0 { -1 } else { 1 };
        idle(&mut g, 1);
    }
    assert_eq!(g.least_damage(), 1);
}

#[test]
fn a_fight_that_makes_progress_gives_way_in_the_end_too() {
    let mut g = in_the_arena(1);
    let part = g.actors[0].body.parts.iter().max_by_key(|p| p.hp).expect("a part").id;
    g.actors[0].body.part_mut(part).expect("the part").hp += LONGEST_FIGHT as i32;
    idle(&mut g, 1);
    for _ in 0..LONGEST_FIGHT - 3 {
        g.actors[0].body.part_mut(part).expect("the part").hp -= 1;
        idle(&mut g, 1);
    }
    assert_eq!(g.least_damage(), 0);
    idle(&mut g, 1);
    assert_eq!(g.least_damage(), 1);
}

#[test]
fn armour_stops_hits_until_then_and_not_after_on_both_sides() {
    let mut g = in_the_arena(1);
    let boss = index(&g, boss_id(&g));
    armour_up(&mut g.actors[0].body);
    armour_up(&mut g.actors[boss].body);
    let theirs = boss_attack(&g);
    let mine = g.actors[0].body.attacks().into_iter().find(|a| a.damage.1 > 0).expect("a fist");
    assert_eq!(sure_hit(&mut g, boss, 0, &theirs), 0);
    assert_eq!(sure_hit(&mut g, 0, boss, &mine), 0);
    idle(&mut g, STANDOFF_TURNS + 1 + 2 * WORSE_EVERY);
    assert_eq!(g.least_damage(), 3);
    let before = total(&g.actors[0].body);
    assert_eq!(sure_hit(&mut g, boss, 0, &theirs), 3);
    assert!(total(&g.actors[0].body) <= before - 3);
    assert_eq!(sure_hit(&mut g, 0, boss, &mine), 3);
}

#[test]
fn an_attack_that_does_no_damage_still_does_none() {
    let mut g = in_the_arena(1);
    let boss = index(&g, boss_id(&g));
    idle(&mut g, STANDOFF_TURNS + 1);
    let web = Attack { damage: (0, 0), ..boss_attack(&g) };
    assert_eq!(sure_hit(&mut g, boss, 0, &web), 0);
}

#[test]
fn it_ends_with_the_boss_and_never_starts_outside_such_a_fight() {
    let mut g = in_the_arena(1);
    idle(&mut g, STANDOFF_TURNS + 1);
    assert_eq!(g.least_damage(), 1);
    g.boss.as_mut().expect("a boss").phase = Phase::Over;
    idle(&mut g, 1);
    assert_eq!(g.least_damage(), 0);

    let mut g = bare_arena(1, (5, 5));
    idle(&mut g, 2 * LONGEST_FIGHT);
    assert_eq!(g.least_damage(), 0);

    // Before the gate shuts the player can still walk away.
    let mut g = on_boss_floor(1, 5);
    idle(&mut g, 2 * STANDOFF_TURNS);
    assert_eq!(g.least_damage(), 0);
}

#[test]
fn it_holds_in_the_alien_fights() {
    let mut g = at(Stop::TheProof, 3);
    assert!(!aliens(&g).is_empty());
    idle(&mut g, STANDOFF_TURNS + 1);
    assert_eq!(g.least_damage(), 1);
}

#[test]
fn it_goes_on_after_a_save() {
    let mut g = in_the_arena(1);
    idle(&mut g, STANDOFF_TURNS + 1 + WORSE_EVERY);
    let g = decode(&encode(&g).expect("saves")).expect("loads");
    assert_eq!(g.least_damage(), 2);
}

/// The case that made the rule: nothing left of the player to fight with,
/// and armour the boss can't get through.
#[test]
fn an_armoured_player_who_only_waits_does_not_live_for_ever() {
    let mut g = in_the_arena(1);
    armour_up(&mut g.actors[0].body);
    for p in &mut g.actors[0].body.parts {
        p.hp = p.max_hp();
    }
    let turns = (0..1000).take_while(|_| {
        g.player_act(crate::game::Action::Wait);
        g.state == crate::game::RunState::Playing && g.actor(PLAYER_ID).is_some()
    });
    assert!(turns.count() < 1000);
    assert!(logged(&g, GIVES_WAY));
}
