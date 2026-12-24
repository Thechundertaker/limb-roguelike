//! Player allies (build handoff section 2): brood young and stitched
//! horrors on the player's side (src/game/allies.rs).

use crate::body::{Category, ExtraEffect, PartDef, BLANK, HUMAN_ARM, HUMAN_HEAD, HUMAN_TORSO};
use crate::creatures::undead_t3::STITCHING_KIT;
use crate::game::{AbilityKind, AbilityMode, Action, Game, RunState, Species};
use crate::map::distance;
use crate::test_util::{bare_arena, graft, index, logged, loose, spawn, tough as toughen_actor, toughen};

static POUCH: PartDef = PartDef {
    name: "test brood pouch",
    category: Category::Extra,
    max_hp: 1,
    size: 1,
    extra: &[ExtraEffect::Brood { pct: 50, torso: true, young: Species::Hatchling }],
    ..BLANK
};

/// The middle of the arena's big room (x 12 to 42, rows 6 to 8 open).
const MID: (i32, i32) = (25, 7);

/// A tough human at `MID` with a brood pouch set to `mode`.
fn brooder(mode: AbilityMode) -> Game {
    let mut g = bare_arena(7, MID);
    toughen(&mut g);
    graft(&mut g, 0, &POUCH, None);
    g.sync_abilities();
    assert!(g.set_ability_mode(POUCH.name, AbilityKind::Brood, mode));
    g
}

fn brood_key() -> Action {
    Action::Ability { part: POUCH.name, kind: AbilityKind::Brood }
}

fn allies(g: &Game) -> Vec<usize> {
    (0..g.actors.len()).filter(|i| g.actors[*i].allied()).collect()
}

fn brood_row(g: &Game) -> crate::game::AbilityRow {
    g.ability_rows().into_iter().find(|r| r.kind == AbilityKind::Brood).unwrap()
}

/// Put the player's torso under the pouch's 50% threshold.
fn hurt_torso(g: &mut Game) {
    let t = g.actors[0].body.parts.iter_mut().find(|p| p.category() == Category::Structural).unwrap();
    t.hp = 1;
}

fn mulch_total(g: &Game) -> u32 {
    g.mulch_piles.iter().map(|(_, m)| *m).sum()
}

// ---- Brood ----

#[test]
fn keyed_brood_is_free_once_then_costs_mulch_then_is_refused() {
    let mut g = brooder(AbilityMode::Key(1));
    g.mulch = 60;
    assert_eq!(g.ability_blocked(&brood_row(&g)), None);
    assert!(g.player_act(brood_key()));
    assert_eq!(allies(&g).len(), 3);
    assert_eq!(g.mulch, 60, "the floor's first brood is free");
    assert!(allies(&g)
        .iter()
        .all(|i| g.actors[*i].species == Some(Species::Hatchling) && g.actors[*i].rules.b2.parent == Some(0)));
    assert!(logged(&g, "3 hatchlings hatch beside you."), "{:?}", g.log);
    // Keep the young off the tiles next to the player for the next brood.
    for (n, i) in allies(&g).into_iter().enumerate() {
        g.actors[i].pos = (MID.0 - 2, 6 + n as i32);
    }
    assert!(g.player_act(brood_key()));
    assert_eq!(allies(&g).len(), 6);
    assert_eq!(g.mulch, 10, "the second costs 50 mulch");
    assert_eq!(g.ability_blocked(&brood_row(&g)).as_deref(), Some("need 50 mulch"));
    let turns = g.player_turns;
    assert!(!g.player_act(brood_key()));
    assert_eq!((allies(&g).len(), g.mulch, g.player_turns), (6, 10, turns));
}

#[test]
fn brood_needs_a_free_tile_next_to_the_player() {
    let mut g = brooder(AbilityMode::Key(1));
    g.actors[0].pos = (13, 7);
    for p in [(12, 6), (13, 6), (14, 6), (12, 7), (14, 7), (12, 8), (13, 8), (14, 8)] {
        if g.map.is_walkable(p.0, p.1) {
            let i = spawn(&mut g, Species::Rat, p);
            g.actors[i].energy = -1_000_000;
        }
    }
    assert_eq!(g.ability_blocked(&brood_row(&g)).as_deref(), Some("no room"));
}

#[test]
fn automatic_brood_hatches_below_the_threshold_using_only_the_free_one() {
    let mut g = brooder(AbilityMode::Auto);
    g.mulch = 500;
    g.tick_natural_rules(0);
    assert!(allies(&g).is_empty(), "not below the threshold yet");
    hurt_torso(&mut g);
    g.tick_natural_rules(0);
    assert_eq!(allies(&g).len(), 3);
    assert!(g.allies.brood_used);
    for i in allies(&g) {
        g.actors[i].pos = (MID.0 - 4, g.actors[i].pos.1);
    }
    g.tick_natural_rules(0);
    assert_eq!((allies(&g).len(), g.mulch), (3, 500), "Automatic never spends mulch");
}

#[test]
fn a_disabled_brood_never_hatches() {
    let mut g = brooder(AbilityMode::Off);
    hurt_torso(&mut g);
    g.tick_natural_rules(0);
    assert!(allies(&g).is_empty());
}

#[test]
fn the_free_brood_comes_back_on_each_new_floor() {
    let mut g = Game::new(11);
    g.allies.brood_used = true;
    g.actors.retain(|a| a.is_player() || !a.body.has_seal());
    let stairs = g.stairs.unwrap();
    g.actors.retain(|a| a.is_player() || a.pos != stairs);
    g.actors[0].pos = stairs;
    assert!(g.player_act(Action::Descend));
    assert_eq!(g.depth, 2);
    assert!(!g.allies.brood_used);
}

// ---- Allies' minds ----

#[test]
fn young_follow_the_player() {
    let mut g = brooder(AbilityMode::Key(1));
    assert!(g.player_act(brood_key()));
    g.actors[0].pos = (MID.0 + 8, 7);
    g.update_fov();
    for _ in 0..20 {
        g.player_act(Action::Wait);
    }
    let me = g.actors[0].pos;
    for i in allies(&g) {
        assert!(distance(g.actors[i].pos, me) <= 2, "{:?} vs {me:?}", g.actors[i].pos);
    }
}

#[test]
fn young_fight_a_hostile_and_creatures_fight_them() {
    let mut g = brooder(AbilityMode::Key(1));
    assert!(g.player_act(brood_key()));
    let young = allies(&g);
    let y = young[0];
    let yid = g.actors[y].id;
    // A rat next to the young, the player farther off.
    let ypos = g.actors[y].pos;
    let rat = spawn(&mut g, Species::Rat, (ypos.0 - 1, ypos.1));
    let rat_id = g.actors[rat].id;
    for i in &young {
        if *i != y {
            g.actors[*i].pos = (MID.0 + 3, 7 + (*i as i32 % 2));
        }
    }
    g.actors[0].pos = (ypos.0 + 2, ypos.1);
    g.update_fov();
    // Sides: the player and allies never; allies and creatures always.
    assert!(!g.hostile(&g.actors[0], &g.actors[y]));
    assert!(!g.hostile(&g.actors[y], &g.actors[0]));
    assert!(g.hostile(&g.actors[y], &g.actors[rat]));
    assert!(g.hostile(&g.actors[rat], &g.actors[y]));
    // The rat goes for the nearer ally like it would for the player.
    assert_eq!(g.test_b2_fight_target(rat), Some(yid));
    // The ally goes for the rat.
    g.test_mind_act(yid);
    let y = index(&g, yid);
    assert_eq!(g.actors[y].mind.target, Some(rat_id));
}

#[test]
fn an_ally_goes_for_what_the_player_last_hit() {
    let mut g = brooder(AbilityMode::Key(1));
    assert!(g.player_act(brood_key()));
    let rat = spawn(&mut g, Species::Rat, (MID.0 + 1, 7));
    let rat_id = g.actors[rat].id;
    toughen_actor(&mut g, rat);
    g.allies.mark = None;
    g.test_b2_strike(0, rat);
    assert_eq!(g.allies.mark, Some(rat_id));
    // Hitting an ally doesn't make it the mark.
    let y = allies(&g)[0];
    g.test_b2_strike(0, y);
    assert_eq!(g.allies.mark, Some(rat_id));
}

#[test]
fn bumping_an_ally_swaps_places_and_the_attack_menu_still_hits_it() {
    let mut g = brooder(AbilityMode::Key(1));
    assert!(g.player_act(brood_key()));
    let y = allies(&g)[0];
    let yid = g.actors[y].id;
    g.actors[y].energy = -1_000_000;
    let (me, there) = (g.actors[0].pos, g.actors[y].pos);
    let hp: i32 = g.actors[y].body.parts.iter().map(|p| p.hp).sum();
    assert!(g.player_act(Action::Move(there.0 - me.0, there.1 - me.1)));
    let y = index(&g, yid);
    assert_eq!((g.actors[0].pos, g.actors[y].pos), (there, me));
    assert_eq!(g.actors[y].body.parts.iter().map(|p| p.hp).sum::<i32>(), hp, "a swap, not an attack");
    assert!(logged(&g, "You swap places with your hatchling."));
    // On purpose, through the attack menu.
    assert!(g.seen_adjacent_enemies().contains(&yid), "the attack picker lists allies");
    assert!(g.player_act(Action::Attack { target: yid, attack: 0, aim: None }));
    assert!(g.log.iter().any(|l| l.contains("hatchling") && !l.contains("swap")), "{:?}", g.log);
}

// ---- Stairs ----

#[test]
fn allies_next_to_the_player_come_down_the_stairs_and_the_rest_stay() {
    let mut g = Game::new(5);
    g.actors.retain(|a| a.is_player() || !a.body.has_seal());
    for a in g.actors.iter_mut().skip(1) {
        a.energy = -1_000_000_000;
    }
    let stairs = g.stairs.unwrap();
    g.actors.retain(|a| a.is_player() || distance(a.pos, stairs) > 4);
    g.actors[0].pos = stairs;
    let free: Vec<(i32, i32)> = (-4..=4)
        .flat_map(|dy| (-4..=4).map(move |dx| (stairs.0 + dx, stairs.1 + dy)))
        .filter(|p| g.map.is_walkable(p.0, p.1) && *p != stairs)
        .collect();
    let near = *free.iter().find(|p| distance(**p, stairs) == 1).unwrap();
    let far = *free.iter().find(|p| distance(**p, stairs) >= 3).unwrap();
    let mut ids = Vec::new();
    for p in [near, far] {
        let id = g.add_test_enemy(Species::Hatchling, p);
        let i = index(&g, id);
        g.actors[i].rules.b2.parent = Some(0);
        ids.push(id);
    }
    g.update_fov();
    assert!(g.player_act(Action::Descend));
    assert_eq!(g.depth, 2);
    let came = g.actor(ids[0]).expect("the adjacent ally came along");
    assert!(came.allied());
    assert_eq!(distance(came.pos, g.actors[0].pos), 1, "it steps off next to the player");
    assert!(g.actor(ids[1]).is_none(), "the far one stayed behind");
}

#[test]
fn allies_left_behind_become_ordinary_creatures() {
    let mut g = Game::new(5);
    g.actors.retain(|a| a.is_player() || !a.body.has_seal());
    let stairs = g.stairs.unwrap();
    g.actors.retain(|a| a.is_player() || distance(a.pos, stairs) > 4);
    g.actors[0].pos = stairs;
    let far = (-4..=4)
        .flat_map(|dy| (-4..=4).map(move |dx| (stairs.0 + dx, stairs.1 + dy)))
        .find(|p| g.map.is_walkable(p.0, p.1) && distance(*p, stairs) >= 3)
        .unwrap();
    let id = g.add_test_enemy(Species::Hatchling, far);
    let i = index(&g, id);
    g.actors[i].rules.b2.parent = Some(0);
    let along = g.test_ally_take_along();
    assert!(along.is_empty());
    let i = index(&g, id);
    assert!(!g.actors[i].allied());
    assert!(g.hostile(&g.actors[0], &g.actors[i]));
}

// ---- Score ----

#[test]
fn allies_kills_and_killing_an_ally_score_nothing() {
    let mut g = brooder(AbilityMode::Key(1));
    assert!(g.player_act(brood_key()));
    let young = allies(&g);
    let (a, b) = (g.actors[young[0]].id, g.actors[young[1]].id);
    let rat = spawn(&mut g, Species::Rat, (MID.0, 6));
    let rat_id = g.actors[rat].id;
    let (score, kills) = (g.score, g.kills);
    // An ally's kill.
    g.test_kill(rat_id, "hatchling");
    assert!(g.actor(rat_id).is_none());
    // Killing your own ally, by your own hand.
    let mulch_before = mulch_total(&g);
    let floor_before = g.floor.len();
    g.test_kill(a, "fist");
    assert!(g.actor(a).is_none());
    assert_eq!((g.score, g.kills), (score, kills));
    // Your own ally leaves nothing behind (no brood farming).
    assert_eq!((mulch_total(&g), g.floor.len()), (mulch_before, floor_before), "nothing drops or rots");
    // A plain kill of the player's still scores.
    let rat = spawn(&mut g, Species::Rat, (MID.0, 8));
    let rat_id = g.actors[rat].id;
    g.test_kill(rat_id, "fist");
    assert!(g.score > score);
    let _ = b;
}

// ---- Stitch a horror ----

fn stitcher(mode: AbilityMode) -> Game {
    let mut g = bare_arena(7, MID);
    toughen(&mut g);
    graft(&mut g, 0, &STITCHING_KIT, None);
    g.sync_abilities();
    assert!(g.set_ability_mode(STITCHING_KIT.name, AbilityKind::Stitch, mode));
    g
}

fn stitch_key() -> Action {
    Action::Ability { part: STITCHING_KIT.name, kind: AbilityKind::Stitch }
}

fn stitch_row(g: &Game) -> crate::game::AbilityRow {
    g.ability_rows().into_iter().find(|r| r.kind == AbilityKind::Stitch).unwrap()
}

fn lay_parts(g: &mut Game) {
    loose(g, &HUMAN_HEAD, (MID.0 + 2, 7));
    loose(g, &HUMAN_TORSO, (MID.0 - 2, 7));
    loose(g, &HUMAN_ARM, (MID.0, 6));
}

#[test]
fn stitching_a_horror_uses_the_parts_takes_5_turns_and_one_lives_at_a_time() {
    let mut g = stitcher(AbilityMode::Key(2));
    assert_eq!(g.ability_blocked(&stitch_row(&g)).as_deref(), Some("need a loose head and torso within 3"));
    assert!(!g.player_act(stitch_key()));
    // Too far: 4 tiles off.
    loose(&mut g, &HUMAN_HEAD, (MID.0 + 4, 7));
    loose(&mut g, &HUMAN_TORSO, (MID.0 - 2, 7));
    assert!(g.ability_blocked(&stitch_row(&g)).is_some());
    g.floor.clear();
    lay_parts(&mut g);
    let turns = g.player_turns;
    assert!(g.player_act(stitch_key()));
    assert_eq!(g.player_turns, turns + 5);
    let horrors: Vec<&crate::game::Actor> = g.actors.iter().filter(|a| a.rules.t3.stitched_by == Some(0)).collect();
    assert_eq!(horrors.len(), 1);
    assert!(horrors[0].allied());
    let hid = horrors[0].id;
    assert!(g.floor.is_empty(), "the parts are used up: {:?}", g.floor.len());
    assert!(logged(&g, "You stitch a stitched horror together."));
    // At most one alive.
    lay_parts(&mut g);
    assert_eq!(g.ability_blocked(&stitch_row(&g)).as_deref(), Some("your horror still lives"));
    assert!(!g.player_act(stitch_key()));
    assert_eq!(g.actors.iter().filter(|a| a.rules.t3.stitched_by == Some(0)).count(), 1);
    // Once it is dead, another.
    g.test_kill(hid, "fist");
    g.floor.retain(|(p, _)| distance(*p, g.actors[0].pos) > 3);
    lay_parts(&mut g);
    assert_eq!(g.ability_blocked(&stitch_row(&g)), None);
    assert!(g.player_act(stitch_key()));
    assert_eq!(g.actors.iter().filter(|a| a.rules.t3.stitched_by == Some(0)).count(), 1);
}

#[test]
fn automatic_stitching_waits_until_no_hostile_is_in_view() {
    let mut g = stitcher(AbilityMode::Auto);
    lay_parts(&mut g);
    let rat = spawn(&mut g, Species::Rat, (MID.0 + 6, 8));
    let rat_id = g.actors[rat].id;
    g.actors[rat].energy = -1_000_000_000;
    g.update_fov();
    g.player_act(Action::Wait);
    assert_eq!(g.actors.iter().filter(|a| a.rules.t3.stitched_by == Some(0)).count(), 0);
    g.actors.retain(|a| a.id != rat_id);
    g.player_act(Action::Wait);
    assert_eq!(g.actors.iter().filter(|a| a.rules.t3.stitched_by == Some(0)).count(), 1);
    assert_eq!(g.state, RunState::Playing);
}

#[test]
fn the_lichs_own_horrors_stay_its_kin_and_hostile_to_the_player() {
    let mut g = bare_arena(7, MID);
    let lich = g.add_test_enemy(Species::Lich, (MID.0 + 3, 7));
    let li = index(&g, lich);
    lay_parts(&mut g);
    let h = g.make_horror(li, (MID.0, 7)).expect("a horror");
    let hi = index(&g, h);
    assert!(!g.actors[hi].allied());
    assert!(g.hostile(&g.actors[0], &g.actors[hi]));
    assert!(crate::game::tier3_allied(&g.actors[li], &g.actors[hi]));
}
