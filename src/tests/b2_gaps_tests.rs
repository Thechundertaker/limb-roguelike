//! Creature batch 2 gaps (src/game/natural_rules.rs): the sandworm travels
//! buried and surfaces next to its prey; nothing digs in while it holds or
//! is held; a cyclops picks up floor rocks to ready its boulder hurl.

use crate::body::{Category, ExtraEffect, LimbPos, Part, PartDef, PartId, BLANK};
use crate::creatures::humanoids_b2::BOULDER_HURL;
use crate::creatures::serpents_b2::SANDWORM_FRONT;
use crate::game::{Game, Grip, Species};
use crate::items::{self, Gear};
use crate::map::distance;
use crate::status::Charge;
use crate::test_util::{bare_arena, find, index as idx_of, logged, spawn};

static DIGGER: PartDef = PartDef {
    name: "test digging claws",
    category: Category::Extra,
    max_hp: 1,
    size: 1,
    extra: &[ExtraEffect::Burrow],
    ..BLANK
};

/// A human player at `me`, nothing else on the map.
fn arena(me: (i32, i32)) -> Game {
    bare_arena(7, me)
}

// ---- Sandworm: travels buried ----

#[test]
fn b2_gaps_a_buried_sandworm_moves_under_the_floor_and_surfaces_next_to_you() {
    let me = (6, 6);
    let mut g = arena(me);
    // South-west room, behind the wall: no line of sight, within its sight range.
    let start = (3, 12);
    assert!(!g.player_sees(start));
    let w = spawn(&mut g, Species::Sandworm, start);
    let id = g.actors[w].id;
    assert!(distance(me, start) <= g.actors[w].body.vision(), "within the range it senses");
    g.actors[w].rules.b2.buried = true;
    let attack = g.actors[0].body.attacks().remove(0);
    let mut moved = false;
    for _ in 0..20 {
        let w = idx_of(&g, id);
        if !g.actors[w].rules.b2.buried {
            break;
        }
        // Buried: hidden, not a target, wherever it is.
        let pos = g.actors[w].pos;
        assert!(g.is_hidden(&g.actors[w]));
        assert!(g.seen_actor_at(pos).is_none());
        assert!(g.shot_chance(&attack, id).is_err());
        g.test_b2_enemy_act(w);
        moved |= g.actors[idx_of(&g, id)].pos != pos;
    }
    let w = idx_of(&g, id);
    assert!(moved, "it travelled under the floor");
    assert!(!g.actors[w].rules.b2.buried, "it surfaced");
    assert_eq!(distance(g.actors[w].pos, me), 1, "next to you");
    assert!(g.actors[w].rules.b2.surfaced, "its first strike keeps +2 accuracy");
    assert!(logged(&g, "A sandworm bursts from the ground!"), "{:?}", g.log);
}

#[test]
fn b2_gaps_a_buried_sandworm_with_nothing_in_range_waits() {
    let mut g = arena((2, 2));
    let pos = (40, 20);
    let w = spawn(&mut g, Species::Sandworm, pos);
    assert!(distance((2, 2), pos) > g.actors[w].body.vision());
    g.actors[w].rules.b2.buried = true;
    g.test_b2_enemy_act(w);
    assert_eq!(g.actors[w].pos, pos);
    assert!(g.actors[w].rules.b2.buried);
}

#[test]
fn b2_gaps_a_small_burrower_still_ambushes_in_place() {
    let me = (20, 7);
    let mut g = arena(me);
    let pos = (23, 7);
    let r = spawn(&mut g, Species::Rat, pos);
    let t = g.actors[r].body.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let p = Part::new(g.ids().next(), &DIGGER, LimbPos::Lower);
    g.actors[r].body.add(p, Some(t));
    g.actors[r].rules.b2.buried = true;
    for _ in 0..3 {
        g.test_b2_enemy_act(r);
    }
    assert_eq!(g.actors[r].pos, pos, "a rat-sized burrower waits where it dug in");
    assert!(g.actors[r].rules.b2.buried);
}

// ---- No digging in while holding or held ----

#[test]
fn b2_gaps_a_sandworm_with_something_swallowed_does_not_dig_in() {
    let mut g = arena((2, 2));
    let pos = (30, 7);
    assert!(!g.player_sees(pos));
    let w = spawn(&mut g, Species::Sandworm, pos);
    let worm = g.actors[w].id;
    let seg = find(&g.actors[w].body, &SANDWORM_FRONT);
    let rat = spawn(&mut g, Species::Rat, pos);
    g.actors[rat].rules.grab.swallowed = Some(Grip {
        by: worm,
        part: seg,
        damage: 3,
        who: "sandworm",
        part_name: "sandworm front segment",
        by_player: false,
    });
    let w = idx_of(&g, worm);
    g.test_b2_enemy_act(w);
    let w = idx_of(&g, worm);
    assert!(!g.actors[w].rules.b2.buried, "a full worm stays up");
    // Once it is empty, it digs in.
    let rat = g.actors.iter().position(|a| a.rules.grab.swallowed.is_some()).unwrap();
    g.actors.remove(rat);
    let w = idx_of(&g, worm);
    g.actors[w].pos = pos;
    g.test_b2_enemy_act(w);
    assert!(g.actors[idx_of(&g, worm)].rules.b2.buried);
}

#[test]
fn b2_gaps_a_held_burrower_does_not_dig_in() {
    let mut g = arena((2, 2));
    let pos = (30, 7);
    let w = spawn(&mut g, Species::Sandworm, pos);
    let worm = g.actors[w].id;
    // A rat out of the player's sight holds it by its head.
    let r = spawn(&mut g, Species::Rat, (31, 7));
    let holder = g.actors[r].id;
    let jaw = g.actors[r].body.parts[0].id;
    g.actors[w].rules.grab.held.push(Grip {
        by: holder,
        part: jaw,
        damage: 0,
        who: "rat",
        part_name: "rat head",
        by_player: false,
    });
    g.test_b2_enemy_act(w);
    assert!(!g.actors[idx_of(&g, worm)].rules.b2.buried, "a held creature can't dig in");
}

// ---- Cyclops: rocks refill the boulder hurl ----

fn cyclops_recharging(g: &mut Game, pos: (i32, i32)) -> (usize, PartId) {
    let c = spawn(g, Species::Cyclops, pos);
    let hurl = find(&g.actors[c].body, &BOULDER_HURL);
    g.actors[c].status.charges.push(Charge { part: hurl, ammo: 0, cooldown: 6 });
    (c, hurl)
}

fn rock(g: &mut Game, pos: (i32, i32)) {
    let r = Gear::new(g.ids().next(), &items::ROCK);
    g.floor_gear.push((pos, r));
}

fn rocks(g: &Game) -> usize {
    g.floor_gear.iter().filter(|(_, r)| std::ptr::eq(r.def, &items::ROCK)).count()
}

#[test]
fn b2_gaps_a_recharging_cyclops_walks_to_a_rock_and_picks_it_up() {
    let mut g = arena((26, 7));
    let pos = (30, 7);
    let (c, hurl) = cyclops_recharging(&mut g, pos);
    assert!(g.player_sees((33, 7)));
    let id = g.actors[c].id;
    rock(&mut g, (33, 7));
    for _ in 0..4 {
        let c = idx_of(&g, id);
        g.test_b2_enemy_act(c);
        if rocks(&g) == 0 {
            break;
        }
    }
    let c = idx_of(&g, id);
    assert_eq!(g.actors[c].pos, (33, 7), "it walked to the rock");
    assert_eq!(rocks(&g), 0, "and picked it up");
    assert!(logged(&g, "The cyclops picks up a rock."), "{:?}", g.log);
    assert_eq!(g.actors[c].status.charge(hurl, 1).0, 1, "the boulder is ready at once");
    let atk = g.actors[c].body.ranged_attacks().into_iter().find(|a| a.source == hurl).unwrap();
    assert!(g.natural_unready(&g.actors[c], &atk).is_none());
}

#[test]
fn b2_gaps_a_cyclops_ignores_far_rocks_and_rocks_when_ready() {
    let mut g = arena((2, 2));
    let pos = (30, 7);
    let (c, hurl) = cyclops_recharging(&mut g, pos);
    rock(&mut g, (37, 7)); // 7 tiles: past ROCK_RANGE (5)
    g.test_b2_enemy_act(c);
    assert_eq!(rocks(&g), 1);
    assert_eq!(g.actors[c].status.charge(hurl, 1).0, 0, "still recharging");
    // Ready: a rock under it stays put.
    let mut g = arena((2, 2));
    let c = spawn(&mut g, Species::Cyclops, pos);
    rock(&mut g, pos);
    g.test_b2_enemy_act(c);
    assert_eq!(rocks(&g), 1);
}
