//! Tests for the tier 3 behaviours (handoff/tier3-creatures-behaviours-
//! handoff.md, part B; src/game/tier3_ai.rs): retreat and heal, called
//! head shots, rally, picking its fights.

use crate::body::{self, Category, LimbPos, Part, APE_HEAD};
use crate::game::{Game, Species, Temperament, PLAYER_ID};
use crate::map::{distance, Room};
use crate::test_util::{gearless_arena, logged, spawn_as as spawn, tough as toughen};

/// A tile in the small west room: nothing in the big room can see it.
const HIDDEN: (i32, i32) = (2, 2);

/// The arena with a human player at `me` and nothing else.
fn arena(me: (i32, i32)) -> Game {
    gearless_arena(1, me)
}

/// An ape with three ape heads (intelligence 12): a small tier 3 body.
fn mastermind(g: &mut Game, pos: (i32, i32)) -> usize {
    let idx = spawn(g, Species::Ape, pos, Temperament::Aggressive);
    let torso = g.actors[idx].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    for _ in 0..2 {
        let head = Part::new(g.ids().next(), &APE_HEAD, LimbPos::Lower);
        g.actors[idx].body.add(head, Some(torso));
    }
    assert_eq!(g.tier_of(&g.actors[idx]), 3);
    idx
}

/// A dragon (natural tier 3) at `pos`.
fn dragon(g: &mut Game, pos: (i32, i32)) -> usize {
    let d = spawn(g, Species::Dragon, pos, Temperament::Aggressive);
    assert_eq!(g.tier_of(&g.actors[d]), 3);
    d
}

/// Bring every part of the actor at `idx` down to 30% of its HP.
fn maul(g: &mut Game, idx: usize) {
    for p in g.actors[idx].body.parts.iter_mut() {
        p.hp = (p.max_hp() * 3 / 10).max(1);
    }
}

fn player_head(g: &Game) -> crate::body::PartId {
    g.player().body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id
}

// ---- 6. Retreat and heal ----

#[test]
fn a_hurt_tier_3_with_mulch_retreats_out_of_sight_heals_and_returns() {
    let mut g = arena((20, 7));
    let d = dragon(&mut g, (23, 7));
    maul(&mut g, d);
    g.actors[d].mind.mulch = 100_000;
    g.t3ai_enemy_turn(d);
    assert!(logged(&g, "The dragon retreats to lick its wounds."), "{:?}", g.log);
    assert!(distance(g.actors[d].pos, (20, 7)) > 3, "it broke off");
    assert!(g.actors[d].t3ai_statuses().iter().any(|s| s.contains("retreating")));
    // Out of the player's sight, it heals with its mulch until whole.
    g.actors[0].pos = HIDDEN;
    for _ in 0..60 {
        g.t3ai_enemy_turn(d);
    }
    let (hp, max) = g.actors[d].body.total_hp();
    assert_eq!(hp, max, "healed fully");
    assert!(!g.actors[d].rules.t3.t3ai_retreat, "back to the hunt");
}

#[test]
fn a_hurt_tier_3_without_mulch_fights_on() {
    let mut g = arena((20, 7));
    let d = dragon(&mut g, (21, 7));
    toughen(&mut g, 0);
    maul(&mut g, d);
    g.t3ai_enemy_turn(d);
    assert!(!logged(&g, "retreats"), "{:?}", g.log);
    assert_eq!(g.actors[d].mind.target, Some(PLAYER_ID));
    assert_eq!(g.actors[d].pos, (21, 7));
}

// ---- 7. Called shots ----

#[test]
fn a_head_shot_takes_aim_for_a_turn_with_a_warning_then_strikes() {
    let mut g = arena((20, 7));
    let d = dragon(&mut g, (21, 7));
    let head = player_head(&g);
    // A head one hit can kill.
    g.actors[0].body.parts.iter_mut().find(|p| p.id == head).unwrap().hp = 1;
    g.t3ai_enemy_turn(d);
    assert!(logged(&g, "The dragon takes aim at your head!"), "{:?}", g.log);
    assert!(g.actors[d].t3ai_statuses().contains(&"aiming at your head".to_string()));
    let (hp, max) = g.player().body.total_hp();
    assert_eq!(hp, max - (g.player().body.part(head).unwrap().max_hp() - 1), "aiming took its turn: nothing hit");
    let before = g.log.len();
    g.t3ai_enemy_turn(d);
    let new = &g.log[before..];
    assert!(new.iter().any(|l| l.starts_with("The dragon") && l.contains("your")), "it struck: {new:?}");
    assert!(!logged(&g, "loses its aim"));
    assert!(g.actors[d].rules.t3.t3ai_aim.is_none());
}

#[test]
fn the_aim_is_lost_when_the_player_gets_out_of_reach() {
    let mut g = arena((20, 7));
    let d = dragon(&mut g, (21, 7));
    let head = player_head(&g);
    g.actors[0].body.parts.iter_mut().find(|p| p.id == head).unwrap().hp = 1;
    g.t3ai_enemy_turn(d);
    assert!(logged(&g, "takes aim at your head!"));
    // In sight, but past its fire's 4 tiles and out of bite reach.
    g.actors[0].pos = (27, 7);
    g.t3ai_enemy_turn(d);
    assert!(logged(&g, "The dragon loses its aim."), "{:?}", g.log);
    assert_eq!(g.player().body.part(head).unwrap().hp, 1);
    assert!(g.actors[d].rules.t3.t3ai_aim.is_none() && g.actors[d].rules.t3.t3ai_ready.is_none());
}

#[test]
fn the_aim_is_lost_when_the_player_gets_out_of_sight() {
    let mut g = arena((20, 7));
    let d = dragon(&mut g, (21, 7));
    let head = player_head(&g);
    g.actors[0].body.parts.iter_mut().find(|p| p.id == head).unwrap().hp = 1;
    g.t3ai_enemy_turn(d);
    assert!(logged(&g, "takes aim at your head!"));
    g.actors[0].pos = HIDDEN;
    g.t3ai_enemy_turn(d);
    assert_eq!(g.player().body.part(head).unwrap().hp, 1);
    assert!(g.actors[d].rules.t3.t3ai_aim.is_none() && g.actors[d].rules.t3.t3ai_ready.is_none(), "the aim is lost");
}

#[test]
fn a_called_shot_at_a_limb_is_a_one_turn_attack() {
    let mut g = arena((20, 7));
    let d = dragon(&mut g, (21, 7));
    toughen(&mut g, 0);
    g.t3ai_enemy_turn(d);
    assert!(!logged(&g, "takes aim"));
    assert!(logged(&g, "The dragon aims at your"), "{:?}", g.log);
}

// ---- 8. Rally ----

#[test]
fn rally_turns_its_room_aggressive_for_20_turns() {
    let mut g = arena((20, 7));
    // The arena's big room.
    g.rooms = vec![Room::rect(12, 1, 31, 8)];
    let d = dragon(&mut g, (30, 4));
    let rabbit = spawn(&mut g, Species::Rabbit, (38, 2), Temperament::Skittish);
    let hound = spawn(&mut g, Species::Hound, (40, 7), Temperament::Territorial);
    let outside = spawn(&mut g, Species::Hound, (5, 12), Temperament::Territorial);
    toughen(&mut g, 0);
    g.t3ai_enemy_turn(d);
    assert!(logged(&g, "The dragon calls its room to arms."), "{:?}", g.log);
    for i in [rabbit, hound] {
        assert!(g.t3ai_is_rallied(i));
        assert_eq!(g.temperament_of(&g.actors[i]), Temperament::Aggressive);
        assert!(g.actors[i].t3ai_statuses().iter().any(|s| s.starts_with("rallied")));
    }
    assert!(!g.t3ai_is_rallied(outside));
    assert!(!g.t3ai_is_rallied(d));
    // The skittish rabbit comes for the player.
    let start = distance(g.actors[rabbit].pos, (20, 7));
    for _ in 0..19 {
        g.t3ai_enemy_turn(rabbit);
        assert_eq!(g.actors[rabbit].mind.target, Some(PLAYER_ID));
    }
    assert!(distance(g.actors[rabbit].pos, (20, 7)) < start);
    assert!(g.t3ai_is_rallied(rabbit));
    g.t3ai_enemy_turn(rabbit);
    assert!(!g.t3ai_is_rallied(rabbit), "20 turns");
    assert_eq!(g.temperament_of(&g.actors[rabbit]), Temperament::Skittish);
    // Only the first sight rallies.
    let n = g.log.iter().filter(|l| l.contains("calls its room")).count();
    g.t3ai_enemy_turn(d);
    assert_eq!(g.log.iter().filter(|l| l.contains("calls its room")).count(), n);
}

// ---- 9. Picking its fights ----

/// A player in a dragon's body: a small tier 3 is far weaker.
fn mighty_player(g: &mut Game) {
    let b = Species::Dragon.body(g.ids());
    g.set_player_body(b);
    toughen(g, 0);
}

#[test]
fn a_weak_tier_3_avoids_the_player_and_does_not_rally() {
    let mut g = arena((20, 7));
    mighty_player(&mut g);
    let m = mastermind(&mut g, (23, 7));
    let rat = spawn(&mut g, Species::Rat, (26, 4), Temperament::Skittish);
    toughen(&mut g, m);
    g.t3ai_enemy_turn(m);
    assert!(g.actors[m].rules.t3.t3ai_weak);
    assert!(distance(g.actors[m].pos, (20, 7)) > 3, "it kept away");
    assert_ne!(g.actors[m].mind.target, Some(PLAYER_ID));
    assert!(!logged(&g, "calls its room"));
    assert!(!g.t3ai_is_rallied(rat));
    assert!(g.actors[m].t3ai_statuses().iter().any(|s| s.contains("picks its fights")));
    // Out of the player's way it hunts other creatures.
    g.actors[0].pos = HIDDEN;
    g.t3ai_enemy_turn(m);
    assert_eq!(g.actors[m].mind.target, Some(g.actors[rat].id));
}

#[test]
fn a_weak_tier_3_rechecks_every_10_turns_and_hunts_once_it_measures_up() {
    let mut g = arena(HIDDEN);
    mighty_player(&mut g);
    let m = mastermind(&mut g, (30, 7));
    toughen(&mut g, m);
    g.t3ai_enemy_turn(m);
    assert!(g.actors[m].rules.t3.t3ai_weak);
    // The player loses its dragon body: a plain human again.
    let b = body::human(g.ids());
    g.set_player_body(b);
    for _ in 0..9 {
        g.t3ai_enemy_turn(m);
        assert!(g.actors[m].rules.t3.t3ai_weak, "only re-checked every 10 turns");
    }
    g.t3ai_enemy_turn(m);
    assert!(!g.actors[m].rules.t3.t3ai_weak);
    g.actors[0].pos = (20, 7);
    g.actors[m].pos = (24, 7);
    g.t3ai_enemy_turn(m);
    assert_eq!(g.actors[m].mind.target, Some(PLAYER_ID));
}

#[test]
fn an_attacked_weak_tier_3_fights_back() {
    let mut g = arena((20, 7));
    mighty_player(&mut g);
    let m = mastermind(&mut g, (21, 7));
    toughen(&mut g, m);
    g.t3ai_enemy_turn(m);
    assert!(g.actors[m].rules.t3.t3ai_weak);
    // The player hits it (as `provoke` records a hit).
    g.actors[m].pos = (21, 7);
    g.actors[m].mind.foe = Some(PLAYER_ID);
    g.actors[m].mind.since_hit = 0;
    g.t3ai_enemy_turn(m);
    assert_eq!(g.actors[m].mind.target, Some(PLAYER_ID));
    assert_eq!(g.actors[m].pos, (21, 7), "it stood and fought");
}

#[test]
fn a_cornered_weak_tier_3_fights() {
    let mut g = arena((2, 2));
    mighty_player(&mut g);
    // The west room's corner: (1, 1), with the player blocking the way out.
    let m = mastermind(&mut g, (1, 1));
    toughen(&mut g, m);
    g.actors[0].pos = (2, 2);
    // Walls round the corner, and rats on the two other free tiles.
    spawn(&mut g, Species::Rat, (2, 1), Temperament::Territorial);
    spawn(&mut g, Species::Rat, (1, 2), Temperament::Territorial);
    g.t3ai_enemy_turn(m);
    assert!(g.actors[m].rules.t3.t3ai_weak);
    assert_eq!(g.actors[m].mind.target, Some(PLAYER_ID), "{:?}", g.log);
}

#[test]
fn a_ranged_attack_is_called_too() {
    let mut g = arena((20, 7));
    let d = dragon(&mut g, (23, 7));
    toughen(&mut g, 0);
    g.t3ai_enemy_turn(d);
    assert!(logged(&g, "The dragon aims at your"), "{:?}", g.log);
    assert!(g.log.iter().any(|l| l.contains("roasts")), "it fired: {:?}", g.log);
}
