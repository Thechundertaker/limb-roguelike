//! The playtest fixes of 0.4.8: the player's limbs are disabled under 1 HP
//! and destroyed only at -2x their max HP, evolving needs 10% acceptance,
//! and floors 1 and 2 have no tier 3 creatures.

use crate::body::CAT_WHISKERS;
use crate::body::{
    self, Attack, Body, Category, DamageType, PartId, HUMAN_ARM, HUMAN_FOOT, HUMAN_HAND, HUMAN_HEAD, HUMAN_LEG,
};
use crate::game::floors::{self, GuardianPlan, SMART_LONER_DEPTH};
use crate::game::{Action, Game, RunState, Species};
use crate::items::{self, Gear, RangeDef};
use crate::mutate;
use crate::rng::Rng;
use crate::test_util::{bare_arena, find, find_seed, logged, par_seeds, spawn};

const ME: (i32, i32) = (10, 5);

/// Set a part of the player's to `hp` and let the game notice.
fn set_hp(g: &mut Game, id: PartId, hp: i32) {
    g.actors[0].body.part_mut(id).unwrap().hp = hp;
    g.note_limbs(0);
}

fn arm_and_hand(b: &Body) -> (PartId, PartId) {
    let hand = find(b, &HUMAN_HAND);
    (b.parent(hand).unwrap().id, hand)
}

/// A sure 1-damage blow (`range`: a shot).
fn blow(kind: DamageType, damage: i32, range: bool) -> Attack {
    Attack {
        source: 0,
        source_name: "test",
        verb: "hit",
        damage: (damage, damage),
        size: 2,
        accuracy: 100,
        damage_type: kind,
        element: None,
        weapon: None,
        helpers: Vec::new(),
        range: range.then_some(RangeDef { min: 1, max: 9, falloff: 0.0 }),
    }
}

#[test]
fn a_player_limb_at_0_is_disabled_and_goes_only_at_twice_its_max_below() {
    let mut g = bare_arena(1, ME);
    let (arm, hand) = arm_and_hand(&g.player().body);
    let max = g.player().body.part(arm).unwrap().max_hp();
    let attacks = g.player().body.attacks().len();
    g.wear_down(0, arm, max, "test", "It wears", false);
    let b = &g.player().body;
    assert_eq!(b.part(arm).unwrap().hp, 0);
    assert!(b.part(arm).unwrap().disabled && b.part(hand).unwrap().disabled, "the hand goes with its arm");
    assert_eq!(b.part(hand).unwrap().hp, b.part(hand).unwrap().max_hp(), "and keeps its HP");
    assert_eq!(b.attacks().len(), attacks - 1);
    assert!(logged(&g, "Your human arm and human hand are disabled."), "{:?}", g.log);

    g.wear_down(0, arm, 2 * max - 1, "test", "It wears", false);
    assert_eq!(g.player().body.part(arm).unwrap().hp, 1 - 2 * max);
    g.wear_down(0, arm, 1, "test", "It wears", false);
    assert!(g.player().body.part(arm).is_none(), "destroyed at -2x max HP");
    assert!(g.player().body.part(hand).is_none(), "and the hand falls");
    assert!(logged(&g, "Your human arm is destroyed!"));
}

#[test]
fn heads_torsos_extras_and_every_creature_still_go_at_0() {
    let mut g = bare_arena(2, ME);
    let head = find(&g.player().body, &HUMAN_HEAD);
    let i = spawn(&mut g, Species::Rat, (12, 5));
    let leg = g.actors[i].body.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
    let hp = g.actors[i].body.part(leg).unwrap().hp;
    g.wear_down(i, leg, hp, "you", "It wears", false);
    assert!(g.actors[i].body.part(leg).is_none());
    let extra = crate::test_util::graft(&mut g, 0, &CAT_WHISKERS, None);
    let hp = g.player().body.part(extra).unwrap().hp;
    g.wear_down(0, extra, hp, "test", "It wears", false);
    assert!(g.player().body.part(extra).is_none());
    let hp = g.player().body.part(head).unwrap().hp;
    g.wear_down(0, head, hp, "test", "It wears", false);
    assert_eq!(g.state, RunState::Dead);
}

#[test]
fn bumps_pass_disabled_parts_by_and_shots_do_not() {
    // Which of the player's disabled parts got hurt, over many blows.
    let hit_disabled = |range: bool, aimed: bool| -> usize {
        par_seeds(0..60, |seed| {
            let mut g = bare_arena(seed, ME);
            let i = spawn(&mut g, Species::Rat, (11, 5));
            let (arm, hand) = arm_and_hand(&g.player().body);
            for p in g.actors[0].body.parts.iter_mut() {
                p.hp = 1000;
            }
            set_hp(&mut g, arm, 0);
            for _ in 0..10 {
                g.strike(i, 0, &blow(DamageType::Sharp, 1, range), aimed.then_some(arm), 100);
            }
            let b = &g.player().body;
            let hurt = |id: PartId, was: i32| b.part(id).is_none_or(|p| p.hp < was);
            (hurt(arm, 0) || hurt(hand, 1000)) as usize
        })
        .into_iter()
        .sum()
    };
    assert_eq!(hit_disabled(false, false), 0);
    assert_eq!(hit_disabled(false, true), 0, "not even a called shot");
    assert!(hit_disabled(true, false) > 0);
}

#[test]
fn a_bump_still_lands_when_every_limb_is_disabled() {
    let mut g = bare_arena(3, ME);
    let i = spawn(&mut g, Species::Rat, (11, 5));
    let limbs: Vec<PartId> =
        g.player().body.parts.iter().filter(|p| p.category() == Category::Limb).map(|p| p.id).collect();
    for id in limbs {
        set_hp(&mut g, id, 0);
    }
    let b = &g.player().body;
    assert!(b.parts.iter().all(|p| p.disabled != matches!(p.category(), Category::Head | Category::Structural)));
    let core = |g: &Game| g.player().body.total_hp().0;
    let before = core(&g);
    assert_eq!(g.strike(i, 0, &blow(DamageType::Sharp, 1, false), None, 100), Some(1));
    assert_eq!(core(&g), before - 1);
}

#[test]
fn a_disabled_part_gives_nothing_until_it_heals() {
    let mut g = bare_arena(4, ME);
    let leg = find(&g.player().body, &HUMAN_LEG);
    let foot = g.player().body.children(leg)[0];
    assert!(std::ptr::eq(g.player().body.part(foot).unwrap().def, &HUMAN_FOOT));
    let numbers = |g: &Game| (g.player().body.speed(), g.player().body.evasion(), g.player().body.attacks().len());
    let whole = numbers(&g);
    let one_leg = {
        let mut b = g.player().body.clone();
        b.sever(leg);
        b.speed()
    };
    set_hp(&mut g, leg, -4);
    assert_eq!(g.player().body.speed(), one_leg, "as slow as with the leg gone");
    assert!(g.player().body.attacks().len() < whole.2);
    g.actors[0].body.record_event(leg);
    g.actors[0].body.record_event(foot);
    assert_eq!(g.player().body.part(leg).unwrap().acceptance, 0.0);
    assert_eq!(g.player().body.part(foot).unwrap().acceptance, 0.0);
    // Natural healing climbs back from below 0.
    g.actors[0].body.regenerate(4);
    g.note_limbs(0);
    assert_eq!(g.player().body.part(leg).unwrap().hp, 0);
    assert!(g.player().body.part(leg).unwrap().disabled);
    g.actors[0].body.regenerate(1);
    g.note_limbs(0);
    assert_eq!(numbers(&g), whole);
    assert!(logged(&g, "Your human leg and human foot work again."), "{:?}", g.log);
}

#[test]
fn healing_a_disabled_limb_costs_the_missing_hp_below_0_too() {
    let mut g = bare_arena(5, ME);
    let arm = find(&g.player().body, &HUMAN_ARM);
    let max = g.player().body.part(arm).unwrap().max_hp();
    set_hp(&mut g, arm, 0);
    let at_0 = g.player().body.part(arm).unwrap().heal_cost();
    set_hp(&mut g, arm, -max);
    let cost = g.player().body.part(arm).unwrap().heal_cost();
    assert_eq!(cost, 2 * at_0);
    g.mulch = cost;
    assert!(g.player_act(Action::HealPart { part: arm }));
    assert_eq!(g.mulch, 0);
    let p = g.player().body.part(arm).unwrap();
    assert!(p.hp == max && !p.disabled);
}

#[test]
fn held_gear_stays_in_a_disabled_hand_but_does_nothing() {
    let mut g = bare_arena(6, ME);
    let (arm, hand) = arm_and_hand(&g.player().body);
    let id = g.ids().next();
    g.actors[0].body.hold(hand, Gear::new(id, &items::SHORT_SWORD)).unwrap();
    let carry = g.player().body.carry_capacity();
    set_hp(&mut g, arm, 0);
    assert!(g.player_act(Action::Wait));
    let b = &g.player().body;
    assert!(b.grip_with(id).is_some(), "still held");
    assert!(b.attacks().iter().all(|a| a.weapon != Some(id)));
    assert!(!b.hands().contains(&hand));
    assert_eq!(b.carry_capacity(), carry, "and the pack stays full");
    set_hp(&mut g, arm, 1);
    assert!(g.player().body.attacks().iter().any(|a| a.weapon == Some(id)));
}

#[test]
fn a_two_handed_weapon_needs_both_hands_working() {
    let mut g = bare_arena(7, ME);
    let hands = g.player().body.hands();
    let id = g.ids().next();
    g.actors[0].body.hold(hands[0], Gear::new(id, &items::GREATSWORD)).unwrap();
    assert_eq!(g.player().body.grip_with(id).unwrap().hands.len(), 2);
    set_hp(&mut g, hands[1], 0);
    let b = &g.player().body;
    assert!(!b.grip_works(b.grip_with(id).unwrap()));
    assert!(b.attacks().iter().all(|a| a.source != hands[0] && a.source != hands[1]));
    assert!(g.actors[0].body.check_grips().is_empty(), "still held");
}

#[test]
fn a_disabled_limb_keeps_its_hp_off_and_back_on() {
    let mut g = bare_arena(8, ME);
    let (arm, hand) = arm_and_hand(&g.player().body);
    let (torso, slot) = g.player().body.holder_of(arm).unwrap();
    set_hp(&mut g, arm, -3);
    let loose = g.actors[0].body.sever(arm);
    let part = loose.into_iter().find(|p| p.id == arm).unwrap();
    assert!(part.hp == -3 && !part.disabled);
    g.actors[0].body.attach(torso, slot, part.clone()).unwrap();
    g.note_limbs(0);
    let p = g.player().body.part(arm).unwrap();
    assert!(p.hp == -3 && p.disabled);
    assert!(g.player().body.part(hand).is_none());
    // On a creature, whose parts go at 0, it comes to 1 HP.
    let i = spawn(&mut g, Species::Ape, (12, 5));
    let b = &mut g.actors[i].body;
    let old = b.parts.iter().find(|p| p.category() == Category::Limb).unwrap().id;
    let mut again = part;
    again.id = 90_000;
    b.swap(old, again).unwrap();
    assert_eq!(b.part(90_000).unwrap().hp, 1);
}

#[test]
fn a_severed_disabled_limb_drops_intact() {
    // The sever chance of a disabled part is 10%, never more.
    assert_eq!(crate::game::sever_chance(-20, 10), 10.0);
    let hp = find_seed(0..400, |seed| {
        let mut g = bare_arena(seed, ME);
        let i = spawn(&mut g, Species::Rat, (12, 5));
        let arm = find(&g.player().body, &HUMAN_ARM);
        set_hp(&mut g, arm, -3);
        g.strike(i, 0, &blow(DamageType::Sharp, 1, true), Some(arm), 100);
        g.floor.iter().find(|(_, p)| p.id == arm).map(|(_, p)| p.hp)
    });
    assert_eq!(hp, -3);
}

#[test]
fn evolving_a_disabled_limb_is_no_heal() {
    let mut g = bare_arena(9, ME);
    let arm = find(&g.player().body, &HUMAN_ARM);
    let max = g.player().body.part(arm).unwrap().max_hp();
    g.actors[0].body.part_mut(arm).unwrap().acceptance = 0.10;
    set_hp(&mut g, arm, -max);
    g.mulch = 100_000;
    assert!(g.player_act(Action::UpgradePart { part: arm }), "{:?}", g.log);
    let p = g.player().body.part(arm).unwrap();
    assert!(!std::ptr::eq(p.def, &HUMAN_ARM) && p.hp < 0 && p.disabled, "{} {}", p.name(), p.hp);
}

#[test]
fn evolving_needs_a_tenth_of_acceptance() {
    let mut g = bare_arena(10, ME);
    let arm = find(&g.player().body, &HUMAN_ARM);
    g.mulch = 100_000;
    g.actors[0].body.part_mut(arm).unwrap().acceptance = 0.049;
    let turns = g.player_turns;
    assert!(!g.player_act(Action::UpgradePart { part: arm }));
    assert_eq!((g.mulch, g.player_turns), (100_000, turns), "refused for free");
    assert!(logged(&g, "Evolving your human arm needs 10% acceptance (now 4%)."), "{:?}", g.log);
    g.actors[0].body.part_mut(arm).unwrap().acceptance = body::EVOLVE_MIN_ACCEPTANCE;
    assert!(g.player_act(Action::UpgradePart { part: arm }));
    // Extras never gain acceptance, so they aren't held back.
    let extra = crate::test_util::graft(&mut g, 0, &CAT_WHISKERS, None);
    assert!(g.player().body.part(extra).unwrap().upgrade_price().is_some());
    assert!(g.player_act(Action::UpgradePart { part: extra }), "{:?}", g.log);
}

#[test]
fn floors_1_and_2_have_no_tier_3_creatures() {
    let smart_deeper: usize = par_seeds(0..400, |seed| {
        for depth in 1..SMART_LONER_DEPTH {
            let mut rng = Rng::new(seed);
            let kinds = floors::roll_kinds(crate::theme::Theme::Halls, depth, &mut rng);
            for k in &kinds {
                assert!(!mutate::is_smart(k), "floor {depth}, seed {seed}: {}", k.name);
            }
            // The mutant guardian of every type, whichever the floor would pick.
            for k in kinds.iter().filter(|k| k.role.is_main()) {
                let GuardianPlan::Mutant(b) =
                    floors::mutant_guardian(k, floors::guardian_budgets(depth).0, depth, &mut rng)
                else {
                    unreachable!()
                };
                assert!(!mutate::is_smart(&b), "floor {depth}, seed {seed}: guardian {}", b.name);
                assert_eq!(b.role, mutate::Role::Guardian);
            }
        }
        floors::roll_kinds(crate::theme::Theme::Halls, SMART_LONER_DEPTH, &mut Rng::new(seed))
            .iter()
            .filter(|k| mutate::is_smart(k))
            .count()
    })
    .into_iter()
    .sum();
    assert!(smart_deeper > 0, "floor {SMART_LONER_DEPTH} loners still can be");
}

#[test]
fn deeper_floors_still_grow_from_the_old_floor_2() {
    assert_eq!(floors::budgets(4), (7.5 * 1.5, 10.5 * 1.5, 16.0 * 1.5));
    assert_eq!(floors::guardian_budgets(6), (20.5 * 2.0, 46.0 * 2.0));
}
