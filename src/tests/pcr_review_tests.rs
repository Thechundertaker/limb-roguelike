//! Player creature rules build: fixes from the review of the merged areas
//! (allies with dig in, auto shots and bursts while hidden, automatic
//! abilities while stuck, the 5-turn automatic stitch).

use crate::body::{Category, ExtraEffect, PartDef, BLANK, HUMAN_HEAD, HUMAN_TORSO};
use crate::creatures::humanoids_t3::SHAPESHIFTER_SKIN;
use crate::creatures::mundane_b2::DIGGING_CLAWS;
use crate::creatures::oddities_b2::GILDED_VENEER;
use crate::creatures::undead_t3::STITCHING_KIT;
use crate::creatures::{SHRIEK, SPIKE_TAIL};
use crate::game::{AbilityKind, AbilityMode, Action, Game, Grip, Species, BROOD_MULCH, PLAYER_ID};
use crate::status::StatusKind;
use crate::test_util::{
    bare_arena, give, graft, human_game, logged, loose, spawn, sturdy, sturdy_east, toughen, with_part,
};

const MID: (i32, i32) = (25, 7);

/// Make the creature at `idx` the player's ally (brood young of theirs).
fn ally(g: &mut Game, idx: usize) {
    g.actors[idx].rules.b2.parent = Some(PLAYER_ID);
    g.actors[idx].energy = -1_000_000;
    assert!(g.actors[idx].allied());
}

#[test]
fn an_ally_next_to_you_neither_blocks_dig_in_nor_digs_you_out() {
    let mut g = with_part(5, MID, &DIGGING_CLAWS, AbilityKind::DigIn, AbilityMode::Key(1));
    let a = spawn(&mut g, Species::Rat, (MID.0 + 1, MID.1));
    ally(&mut g, a);
    assert!(g.player_act(Action::Ability { part: DIGGING_CLAWS.name, kind: AbilityKind::DigIn }), "{:?}", g.log);
    assert!(g.player().rules.b2.buried);
    g.reveal_hidden_near();
    assert!(g.player().rules.b2.buried, "an ally does not give you away");
    // A creature does.
    sturdy(&mut g, Species::Rat, (MID.0 - 1, MID.1));
    g.reveal_hidden_near();
    assert!(!g.player().rules.b2.buried);
}

/// A human with a spike tail on Automatic and a shriek, a rat 3 east.
fn shooter() -> (Game, crate::body::PartId) {
    let mut g = human_game(7);
    toughen(&mut g);
    let tail = graft(&mut g, 0, &SPIKE_TAIL, None);
    graft(&mut g, 0, &SHRIEK, None);
    graft(&mut g, 0, &GILDED_VENEER, None);
    g.sync_abilities();
    assert!(g.set_ability_mode(SPIKE_TAIL.name, AbilityKind::Ranged, AbilityMode::Auto));
    assert!(g.set_ability_mode(GILDED_VENEER.name, AbilityKind::Disguise, AbilityMode::Key(3)));
    (g, tail)
}

#[test]
fn dug_in_a_wait_is_a_wait_no_auto_shot_or_burst() {
    let (mut g, tail) = shooter();
    g.actors[0].rules.b2.buried = true;
    sturdy_east(&mut g, Species::Rat, 3);
    assert!(g.player_act(Action::Wait));
    assert_eq!(g.player().status.charge(tail, 3).0, 3, "{:?}", g.log);
    assert!(!logged(&g, "You let out"), "{:?}", g.log);
    assert!(g.player().rules.b2.buried);
}

#[test]
fn disguised_no_auto_shot_or_burst_and_a_keyed_burst_drops_it() {
    let (mut g, tail) = shooter();
    assert!(g.player_act(Action::Ability { part: GILDED_VENEER.name, kind: AbilityKind::Disguise }), "{:?}", g.log);
    assert!(g.stealth.disguise.is_some());
    sturdy_east(&mut g, Species::Rat, 3);
    assert!(g.player_act(Action::Wait));
    assert_eq!(g.player().status.charge(tail, 3).0, 3, "{:?}", g.log);
    assert!(!logged(&g, "You let out"), "{:?}", g.log);
    assert!(g.stealth.disguise.is_some());
    // A keyed burst is an attack: the disguise drops.
    assert!(g.set_ability_mode(SHRIEK.name, AbilityKind::Burst, AbilityMode::Key(5)));
    assert!(g.player_act(Action::Ability { part: SHRIEK.name, kind: AbilityKind::Burst }), "{:?}", g.log);
    assert!(g.stealth.disguise.is_none());
    assert!(logged(&g, "Your disguise drops."));
}

#[test]
fn automatic_dig_in_does_not_happen_in_a_cocoon() {
    let mut g = with_part(5, MID, &DIGGING_CLAWS, AbilityKind::DigIn, AbilityMode::Auto);
    g.actors[0].reactive.cocoon = 6;
    assert!(g.player_act(Action::Wait));
    assert_eq!(g.player().reactive.cocoon, 0);
    assert!(!g.player().rules.b2.buried, "{:?}", g.log);
    // Out of it, three quiet waits dig in as usual.
    for _ in 0..3 {
        assert!(g.player_act(Action::Wait));
    }
    assert!(g.player().rules.b2.buried);
}

#[test]
fn keyed_abilities_are_refused_in_a_cocoon() {
    let mut g = with_part(5, MID, &DIGGING_CLAWS, AbilityKind::DigIn, AbilityMode::Key(1));
    g.actors[0].reactive.cocoon = 3;
    let row = g.ability_rows().into_iter().find(|r| r.kind == AbilityKind::DigIn).unwrap();
    assert_eq!(g.ability_blocked(&row).as_deref(), Some("You are in your cocoon."));
}

fn stitcher() -> Game {
    let mut g = with_part(5, MID, &STITCHING_KIT, AbilityKind::Stitch, AbilityMode::Auto);
    loose(&mut g, &HUMAN_HEAD, (MID.0 + 2, 7));
    loose(&mut g, &HUMAN_TORSO, (MID.0 - 2, 7));
    g
}

fn horrors(g: &Game) -> usize {
    g.actors.iter().filter(|a| a.rules.t3.stitched_by == Some(PLAYER_ID)).count()
}

#[test]
fn automatic_stitching_ticks_all_five_turns() {
    let mut g = stitcher();
    give(&mut g, 0, StatusKind::Slow, 10, 4);
    let turns = g.player_turns;
    assert!(g.player_act(Action::Wait));
    assert_eq!(horrors(&g), 1);
    assert_eq!(g.player_turns, turns + 5, "every turn of the stitching is a player turn");
    assert!(!g.player().status.has(StatusKind::Slow), "statuses wear off through the stitching");
}

#[test]
fn automatic_stitching_waits_while_held() {
    let mut g = stitcher();
    let r = sturdy(&mut g, Species::Rat, (MID.0, 9));
    let rat = g.actors[r].id;
    let claw = g.actors[r].body.parts[0].id;
    g.actors[0].rules.grab.held.push(Grip {
        by: rat,
        part: claw,
        damage: 0,
        who: "rat",
        part_name: "rat claw",
        by_player: false,
    });
    // The holder out of view, so only the grip holds the stitching off.
    g.actors[r].pos = (MID.0 + 30, 1);
    g.update_fov();
    assert!(g.visible_enemies().is_empty());
    g.tick_player_abilities_for_test();
    assert_eq!(horrors(&g), 0);
}

#[test]
fn a_held_player_cant_swap_out_with_an_ally() {
    let mut g = bare_arena(5, MID);
    toughen(&mut g);
    let a = spawn(&mut g, Species::Rat, (MID.0 + 1, MID.1));
    ally(&mut g, a);
    let r = sturdy(&mut g, Species::Rat, (MID.0 - 1, MID.1));
    let rat = g.actors[r].id;
    let claw = g.actors[r].body.parts[0].id;
    g.actors[0].rules.grab.held.push(Grip {
        by: rat,
        part: claw,
        damage: 0,
        who: "rat",
        part_name: "rat claw",
        by_player: false,
    });
    assert!(!g.player_act(Action::Move(1, 0)));
    assert_eq!(g.player().pos, MID);
}

static POUCH: PartDef = PartDef {
    name: "test brood pouch",
    category: Category::Extra,
    max_hp: 1,
    size: 1,
    extra: &[ExtraEffect::Brood { pct: 50, torso: true, young: Species::Hatchling }],
    ..BLANK
};

#[test]
fn an_ally_does_not_brood() {
    let mut g = bare_arena(5, MID);
    let a = spawn(&mut g, Species::Rat, (MID.0 + 2, MID.1));
    graft(&mut g, a, &POUCH, None);
    ally(&mut g, a);
    for p in g.actors[a].body.parts.iter_mut().filter(|p| p.category() == Category::Structural) {
        p.hp = 1;
    }
    let n = g.actors.len();
    g.tick_natural_rules(a);
    assert_eq!(g.actors.len(), n, "no young from an ally");
}

#[test]
fn the_brood_text_names_the_mulch_price() {
    let text = ExtraEffect::Brood { pct: 50, torso: true, young: Species::Hatchling }.describe();
    assert!(text.contains(&format!("then {BROOD_MULCH} mulch")), "{text}");
}

#[test]
fn a_skin_disguise_wears_down_on_lost_turns() {
    let mut g = with_part(5, MID, &SHAPESHIFTER_SKIN, AbilityKind::Disguise, AbilityMode::Key(2));
    assert!(g.player_act(Action::Ability { part: SHAPESHIFTER_SKIN.name, kind: AbilityKind::Disguise }), "{:?}", g.log);
    let before = g.stealth.disguise.as_ref().unwrap().turns;
    give(&mut g, 0, StatusKind::Stun, 1, 3);
    let turns = g.player_turns;
    assert!(g.player_act(Action::Wait));
    let passed = (g.player_turns - turns) as u32;
    assert!(passed >= 2, "{passed}");
    assert_eq!(g.stealth.disguise.as_ref().unwrap().turns, before - passed);
}

/// Killing your own brood young gives no mulch and no loose parts (sim
/// check: a brood of spiderlings was worth ~260 mulch when farmed).
#[test]
fn killing_your_own_ally_leaves_nothing() {
    use crate::game::{Action, Game, Species, PLAYER_ID};
    let mut g = Game::arena(7);
    g.actors.truncate(1);
    g.mulch_chance = 100;
    let me = g.player().pos;
    let id = g.place_only_enemy(Species::Rat, (me.0 + 1, me.1));
    let i = g.actors.iter().position(|a| a.id == id).unwrap();
    g.actors[i].rules.b2.parent = Some(PLAYER_ID);
    // No gear: armour it spawned with (item generation) could stop every hit.
    let _ = g.actors[i].body.strip_gear();
    let floor_before = g.floor.len();
    for _ in 0..60 {
        if g.actor(id).is_none() {
            break;
        }
        g.actors[0].energy = 1000;
        let _ = g.player_act(Action::Attack { target: id, attack: 0, aim: None });
    }
    assert!(g.actor(id).is_none(), "the ally should be dead");
    assert_eq!(g.floor.len(), floor_before);
    assert!(g.mulch_piles.is_empty());
}
