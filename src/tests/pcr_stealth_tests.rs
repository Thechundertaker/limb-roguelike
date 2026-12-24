//! Player creature rules build: dig in, disguise, hungry stitches, neck
//! stump, thieving crop, and the rule extras' points (Q13).

use crate::body::{self, Category, PartDef, HUMAN_ARM, HUMAN_HEAD};
use crate::creatures::arthropods_b2::SPIDERLING_BROOD;
use crate::creatures::dinos_a::PSITTACOSAURUS_TORSO;
use crate::creatures::dinos_b::NEST_MOTHER;
use crate::creatures::fantastic_b2::HUNGRY_STITCHES;
use crate::creatures::humanoids_t3::SHAPESHIFTER_SKIN;
use crate::creatures::mundane_b2::DIGGING_CLAWS;
use crate::creatures::oddities_b2::GILDED_VENEER;
use crate::creatures::undead_t3::{NECK_STUMP, STITCHING_KIT};
use crate::game::{AbilityKind, AbilityMode, Action, Game, Species, Temperament, PLAYER_ID};
use crate::test_util::{bare_arena, graft, logged, loose, spawn, sturdy, torso, with_part};

const KEY: AbilityMode = AbilityMode::Key(1);

fn wait(g: &mut Game, n: usize) {
    for _ in 0..n {
        assert!(g.player_act(Action::Wait));
    }
}

fn dig(g: &mut Game) -> bool {
    g.player_act(Action::Ability { part: DIGGING_CLAWS.name, kind: AbilityKind::DigIn })
}

fn buried(g: &Game) -> bool {
    g.player().rules.b2.buried
}

// ---- Dig in ----

#[test]
fn dig_in_is_refused_with_a_foe_in_sight() {
    let mut g = with_part(5, (3, 4), &DIGGING_CLAWS, AbilityKind::DigIn, KEY);
    sturdy(&mut g, Species::Rat, (8, 4));
    assert!(!dig(&mut g));
    assert!(!buried(&g));
    assert!(logged(&g, "Not with a foe in sight."));
}

#[test]
fn dig_in_takes_two_turns_and_creatures_ignore_you() {
    let mut g = with_part(5, (3, 4), &DIGGING_CLAWS, AbilityKind::DigIn, KEY);
    let turns = g.player_turns;
    assert!(dig(&mut g));
    assert_eq!(g.player_turns, turns + 2);
    assert!(buried(&g));
    assert!(logged(&g, "You dig in."));
    // A rat in plain view, two tiles off, overlooks you while you are dug in.
    let rat = spawn(&mut g, Species::Rat, (6, 4));
    assert_eq!(g.test_b2_fight_target(rat), None);
    // Dug out, it goes for you.
    g.actors[0].rules.b2.buried = false;
    assert_eq!(g.test_b2_fight_target(rat), Some(PLAYER_ID));
}

#[test]
fn dug_in_player_is_still_drawn_and_has_a_status_line() {
    let mut g = with_part(5, (3, 4), &DIGGING_CLAWS, AbilityKind::DigIn, KEY);
    assert!(dig(&mut g));
    assert!(g.player_drawn_dimmed());
    assert!(g.stealth_status_lines().iter().any(|l| l == "Dug in: +2 first strike"));
}

#[test]
fn something_next_to_you_bursts_you_out_with_plus_two_on_the_first_strike() {
    let mut g = with_part(5, (3, 4), &DIGGING_CLAWS, AbilityKind::DigIn, KEY);
    assert!(dig(&mut g));
    let rat = sturdy(&mut g, Species::Rat, (4, 4));
    let attack = g.player().body.attacks().remove(0);
    let plain = g.chance(g.player(), &attack, &g.actors[rat], None);
    g.reveal_hidden_near();
    assert!(!buried(&g));
    assert!(logged(&g, "You burst out!"));
    let fresh = g.chance(g.player(), &attack, &g.actors[rat], None);
    assert!(fresh > plain, "{fresh} > {plain}");
    // The bonus is spent on the first strike.
    g.test_b2_strike(0, rat);
    assert!(!g.player().rules.b2.surfaced);
}

#[test]
fn moving_while_dug_in_bursts_you_out_instead() {
    let mut g = with_part(5, (3, 4), &DIGGING_CLAWS, AbilityKind::DigIn, KEY);
    assert!(dig(&mut g));
    let turns = g.player_turns;
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!(g.player().pos, (3, 4));
    assert_eq!(g.player_turns, turns + 1);
    assert!(!buried(&g));
    assert!(g.player().rules.b2.surfaced);
    assert!(logged(&g, "You burst out!"));
    // Waiting does not.
    assert!(dig(&mut g));
    wait(&mut g, 3);
    assert!(buried(&g));
}

#[test]
fn automatic_dig_in_after_three_quiet_waits() {
    let mut g = with_part(5, (3, 4), &DIGGING_CLAWS, AbilityKind::DigIn, AbilityMode::Auto);
    wait(&mut g, 2);
    assert!(!buried(&g));
    wait(&mut g, 1);
    assert!(buried(&g));
    assert!(logged(&g, "You dig in."));
    // Not with a foe in sight; not when the setting is off.
    let mut g = with_part(5, (3, 4), &DIGGING_CLAWS, AbilityKind::DigIn, AbilityMode::Auto);
    sturdy(&mut g, Species::Rat, (8, 4));
    wait(&mut g, 5);
    assert!(!buried(&g));
    let mut g = with_part(5, (3, 4), &DIGGING_CLAWS, AbilityKind::DigIn, AbilityMode::Off);
    wait(&mut g, 5);
    assert!(!buried(&g));
}

// ---- Disguise ----

fn disguise(g: &mut Game, def: &'static PartDef) -> bool {
    g.player_act(Action::Ability { part: def.name, kind: AbilityKind::Disguise })
}

#[test]
fn a_disguise_fools_creatures_not_fighting_you() {
    let mut g = with_part(5, (3, 4), &SHAPESHIFTER_SKIN, AbilityKind::Disguise, KEY);
    let rat = sturdy(&mut g, Species::Rat, (6, 4));
    g.actors[rat].mind.fixed = Some(Temperament::Aggressive);
    assert_eq!(g.test_b2_fight_target(rat), Some(PLAYER_ID));
    let turns = g.player_turns;
    assert!(disguise(&mut g, &SHAPESHIFTER_SKIN));
    assert_eq!(g.player_turns, turns + 1);
    assert!(logged(&g, "You pass for a"));
    assert!(g.stealth.disguise.is_some());
    assert_eq!(g.test_b2_fight_target(rat), None);
    assert!(g.stealth_status_lines().iter().any(|l| l.starts_with("Disguised (")));
    // One already fighting you is not fooled.
    g.actors[rat].mind.foe = Some(PLAYER_ID);
    g.actors[rat].mind.since_hit = 0;
    assert_eq!(g.test_b2_fight_target(rat), Some(PLAYER_ID));
}

#[test]
fn a_disguise_drops_next_to_a_creature() {
    let mut g = with_part(5, (3, 4), &SHAPESHIFTER_SKIN, AbilityKind::Disguise, KEY);
    let rat = sturdy(&mut g, Species::Rat, (6, 4));
    assert!(disguise(&mut g, &SHAPESHIFTER_SKIN));
    g.actors[rat].pos = (4, 4);
    g.reveal_hidden_near();
    assert!(g.stealth.disguise.is_none());
    assert!(logged(&g, "Your disguise drops."));
    assert_eq!(g.stealth.cooldown, 20);
}

#[test]
fn a_disguise_drops_when_you_attack_or_are_hit() {
    for attack in [true, false] {
        let mut g = with_part(5, (3, 4), &SHAPESHIFTER_SKIN, AbilityKind::Disguise, KEY);
        let rat = sturdy(&mut g, Species::Rat, (6, 4));
        assert!(disguise(&mut g, &SHAPESHIFTER_SKIN));
        if attack {
            g.test_b2_strike(0, rat);
        } else {
            g.test_b2_strike(rat, 0);
        }
        assert!(g.stealth.disguise.is_none(), "attack {attack}");
        assert!(logged(&g, "Your disguise drops."));
    }
}

#[test]
fn the_veneer_drops_on_a_move_and_the_skin_lasts_thirty_turns() {
    let mut g = with_part(5, (3, 4), &GILDED_VENEER, AbilityKind::Disguise, KEY);
    assert!(disguise(&mut g, &GILDED_VENEER));
    wait(&mut g, 3);
    assert!(g.stealth.disguise.is_some());
    assert!(g.player_act(Action::Move(1, 0)));
    assert!(g.stealth.disguise.is_none());
    assert!(logged(&g, "Your disguise drops."));

    let mut g = with_part(5, (3, 4), &SHAPESHIFTER_SKIN, AbilityKind::Disguise, KEY);
    assert!(disguise(&mut g, &SHAPESHIFTER_SKIN));
    for dx in [1, 1, -1, -1] {
        assert!(g.player_act(Action::Move(dx, 0)));
    }
    assert!(g.stealth.disguise.is_some());
    // The using turn counted one of the 30.
    wait(&mut g, 24);
    assert!(g.stealth.disguise.is_some());
    wait(&mut g, 1);
    assert!(g.stealth.disguise.is_none());
}

#[test]
fn a_disguise_has_a_twenty_turn_cooldown_from_when_it_ends() {
    let mut g = with_part(5, (3, 4), &GILDED_VENEER, AbilityKind::Disguise, KEY);
    assert!(disguise(&mut g, &GILDED_VENEER));
    assert!(g.player_act(Action::Move(1, 0)));
    assert!(!disguise(&mut g, &GILDED_VENEER));
    let row = g.ability_rows().into_iter().find(|r| r.kind == AbilityKind::Disguise).unwrap();
    assert_eq!(g.ability_wait(&row), Some(20));
    wait(&mut g, 19);
    assert!(!disguise(&mut g, &GILDED_VENEER));
    wait(&mut g, 1);
    assert!(disguise(&mut g, &GILDED_VENEER));
}

#[test]
fn automatic_disguise_starts_when_a_creature_comes_into_view() {
    let mut g = with_part(5, (3, 4), &SHAPESHIFTER_SKIN, AbilityKind::Disguise, AbilityMode::Auto);
    let rat = sturdy(&mut g, Species::Rat, (30, 7));
    wait(&mut g, 2);
    assert!(g.stealth.disguise.is_none());
    g.actors[rat].pos = (7, 4);
    wait(&mut g, 1);
    assert!(g.stealth.disguise.is_some());
}

// ---- Hungry stitches, neck stump ----

#[test]
fn hungry_stitches_graft_a_limb_you_step_on_for_free() {
    let mut g = with_part(5, (3, 4), &HUNGRY_STITCHES, AbilityKind::HungryStitches, AbilityMode::Auto);
    let t = torso(&g, 0);
    g.actors[0].body.grow_slot(t, Category::Limb).unwrap();
    loose(&mut g, &HUMAN_ARM, (4, 4));
    let (arms, turns) = (g.player().body.parts.len(), g.player_turns);
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!(g.player_turns, turns + 1);
    assert_eq!(g.player().body.parts.len(), arms + 1);
    assert!(g.items_at((4, 4)).is_empty());
    assert!(logged(&g, "Your hungry stitches graft the human arm"));
}

#[test]
fn hungry_stitches_by_key_take_one_turn() {
    let mut g = with_part(5, (3, 4), &HUNGRY_STITCHES, AbilityKind::HungryStitches, KEY);
    let t = torso(&g, 0);
    g.actors[0].body.grow_slot(t, Category::Limb).unwrap();
    // On a step nothing happens with the key setting.
    loose(&mut g, &HUMAN_ARM, (4, 4));
    let n = g.player().body.parts.len();
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!(g.player().body.parts.len(), n);
    let turns = g.player_turns;
    assert!(g.player_act(Action::Ability { part: HUNGRY_STITCHES.name, kind: AbilityKind::HungryStitches }));
    assert_eq!(g.player_turns, turns + 1);
    assert_eq!(g.player().body.parts.len(), n + 1);
    // Nothing left to take: refused, no time.
    assert!(!g.player_act(Action::Ability { part: HUNGRY_STITCHES.name, kind: AbilityKind::HungryStitches }));
}

#[test]
fn the_neck_stump_grafts_a_head_you_step_on_onto_its_torso() {
    let mut g = with_part(5, (3, 4), &NECK_STUMP, AbilityKind::NeckStump, AbilityMode::Auto);
    let t = torso(&g, 0);
    g.actors[0].body.grow_slot(t, Category::Head).unwrap();
    // Stitches would not take a head; the stump does.
    loose(&mut g, &HUMAN_HEAD, (4, 4));
    let heads = g.player().body.parts.iter().filter(|p| p.category() == Category::Head).count();
    assert!(g.player_act(Action::Move(1, 0)));
    let now = g.player().body.parts.iter().filter(|p| p.category() == Category::Head).count();
    assert_eq!(now, heads + 1);
    let new = g.player().body.parts.iter().rfind(|p| p.category() == Category::Head).unwrap().id;
    assert_eq!(g.player().body.holder_of(new).map(|h| h.0), Some(t));
    assert!(logged(&g, "Your neck stump grafts the human head"));
}

// ---- Thieving crop ----

#[test]
fn a_thieving_crop_is_one_more_inventory_slot() {
    let crop = body::ALL_PARTS.iter().copied().find(|d| d.name == "thieving crop").unwrap();
    let mut g = bare_arena(5, (3, 4));
    let before = g.capacity();
    graft(&mut g, 0, crop, None);
    assert_eq!(g.capacity(), before + 1);
    assert!(!crop.extra_text().contains("creatures only"));
}

// ---- Q13: the rule extras keep their points ----

#[test]
fn rule_extras_are_priced_again() {
    for (def, bonus) in [
        (&STITCHING_KIT, 1.0),
        (&NECK_STUMP, 1.0),
        (&SHAPESHIFTER_SKIN, 1.0),
        (&NEST_MOTHER, 0.5),
        (&SPIDERLING_BROOD, 0.5),
    ] {
        assert_eq!(def.point_bonus, bonus, "{}", def.name);
        assert!(def.point_value() >= 0.5, "{}", def.name);
        assert!(!def.extra_text().contains("does nothing for you"), "{}", def.name);
    }
    assert_eq!(PSITTACOSAURUS_TORSO.point_bonus, 0.5);
}
