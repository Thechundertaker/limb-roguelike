//! The rules only alien parts have: what each does for the player and for a
//! creature, and where it stops (`game::strange_senses`, `strange_flesh`,
//! `strange_strikes`, `wall_step`).

use crate::body::*;
use crate::creatures::alien_parts::*;
use crate::game::alien_sounds::Strange;
use crate::game::cues::Sound;
use crate::game::{AbilityKind, AbilityMode, Action, Cut, Game, RunState, Species, PLAYER_ID};
use crate::items::{Gear, SHORT_SWORD};
use crate::map::Tile;
use crate::status::{Inflict, StatusKind};
use crate::test_util::*;

const ME: (i32, i32) = (3, 4);

/// The player alone, with a mind that makes alien parts work whole, and one
/// of `def` (on `on`, or their torso).
fn wearing(def: &'static PartDef, on: Option<&'static PartDef>) -> (Game, PartId) {
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    graft(&mut g, 0, &BULB_SKULL, None);
    let holder = on.map(|d| find(&g.player().body, d));
    let id = graft(&mut g, 0, def, holder);
    for p in g.actors[0].body.parts.iter_mut() {
        p.pos = p.def.natural;
    }
    (g, id)
}

/// Wall off everything but these tiles.
fn only_open(g: &mut Game, open: &[(i32, i32)]) {
    for y in 0..g.map.height {
        for x in 0..g.map.width {
            g.map.set(x, y, if open.contains(&(x, y)) { Tile::Floor } else { Tile::Wall });
        }
    }
}

// ---- Senses ----

#[test]
fn eyestalks_see_what_is_behind_a_near_wall_but_cannot_aim_at_it() {
    let (mut g, _) = wearing(&EYESTALK_CLUSTER, None);
    let (near, far) = ((ME.0 + 4, ME.1), (ME.0 + 6, ME.1));
    only_open(&mut g, &[ME, near, far]);
    sturdy(&mut g, Species::Hound, near);
    sturdy(&mut g, Species::Hound, far);
    g.arena = false;
    g.explored.fill(false); // the arena counts as explored
    g.update_fov();
    assert!(g.seen_actor_at(near).is_some());
    assert!(g.has_explored(near));
    assert!(g.seen_actor_at(far).is_none());
    assert!(!g.player_sees(near) && g.visible_enemies().is_empty());
}

#[test]
fn an_antenna_shows_every_creature_and_none_of_the_floor() {
    let (mut g, _) = wearing(&ANTENNA, None);
    let far = (ME.0 + 8, ME.1);
    only_open(&mut g, &[ME, far]);
    let i = sturdy(&mut g, Species::Hound, far);
    g.arena = false;
    g.explored.fill(false); // the arena counts as explored
    g.update_fov();
    assert!(g.seen_actor_at(far).is_some());
    assert!(!g.has_explored(far));
    g.actors.remove(i);
    g.update_fov();
    assert!(!g.in_view(far));
}

#[test]
fn a_creature_with_an_antenna_comes_through_the_maze_for_you() {
    for sensing in [true, false] {
        let mut g = bare_arena(1, ME);
        g.actors.truncate(1);
        let lane = [ME, (4, 4), (5, 4), (6, 4), (6, 5), (6, 6), (5, 7), (4, 7), (3, 7)];
        only_open(&mut g, &lane);
        toughen(&mut g);
        let i = spawn(&mut g, Species::Hound, (3, 7));
        graft(&mut g, i, &BULB_SKULL, None);
        if sensing {
            graft(&mut g, i, &ANTENNA, None);
        }
        // Too short-sighted to see round corners, and too slow to stumble in.
        assert!(!g.sees(i, ME));
        assert_eq!(g.can_target_for_test(i, 0), sensing);
    }
}

#[test]
fn a_cloak_hides_whoever_is_far_off() {
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    let i = sturdy(&mut g, Species::Hound, (ME.0 + 5, ME.1));
    graft(&mut g, i, &BULB_SKULL, None);
    let id = g.actors[i].id;
    assert_eq!(g.visible_enemies(), [id]);
    graft(&mut g, i, &CLOAK_SKIN, None);
    assert!(g.visible_enemies().is_empty() && g.seen_actor_at(g.actors[i].pos).is_none());
    g.actors[i].pos.0 -= 1;
    assert_eq!(g.visible_enemies(), [id], "4 tiles off");
}

#[test]
fn a_cloaked_player_is_missed_from_afar() {
    let (mut g, _) = wearing(&CLOAK_SKIN, None);
    let i = spawn(&mut g, Species::Hound, (ME.0 + 5, ME.1));
    assert!(g.sees(i, ME) && !g.can_target_for_test(i, 0));
    graft(&mut g, i, &BULB_SKULL, None);
    graft(&mut g, i, &ANTENNA, None);
    assert!(g.can_target_for_test(i, 0), "sensed all the same");
}

#[test]
fn a_brain_jar_is_never_blinded_or_frightened() {
    let (mut g, _) = wearing(&BRAIN_JAR, None);
    for kind in [StatusKind::Blinded, StatusKind::Frightened] {
        assert!(!g.test_inflict(0, Inflict::new(kind, 3, 5)));
        assert!(!g.player().status.has(kind));
    }
    assert!(g.test_inflict(0, Inflict::new(StatusKind::Slow, 3, 5)));
}

// ---- Flesh ----

#[test]
fn a_struck_carapace_sheds_young_that_side_with_it() {
    let (mut g, shell) = wearing(&BROOD_CARAPACE, None);
    toughen(&mut g);
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    let mut atk = g.actors[i].body.attacks().remove(0);
    let young = |g: &Game| g.actors.iter().filter(|a| a.species == Some(Species::Spiderling)).count();
    atk.damage = (3, 3);
    g.test_strike(i, 0, &atk, Some(shell));
    assert_eq!(young(&g), 0, "too soft");
    atk.damage = (20, 20);
    g.test_strike(i, 0, &atk, Some(shell));
    g.test_strike(i, 0, &atk, Some(shell));
    assert_eq!(young(&g), 1, "one, then a wait");
    assert!(g.actors.iter().any(|a| a.species == Some(Species::Spiderling) && a.allied()));

    // A creature's fights beside it.
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    graft(&mut g, i, &BULB_SKULL, None);
    graft(&mut g, i, &BROOD_CARAPACE, None);
    let mut atk = g.player().body.attacks().remove(0);
    atk.damage = (20, 20);
    let on = torso(&g, i);
    g.test_strike(0, i, &atk, Some(on));
    let y = g.actors.iter().position(|a| a.species == Some(Species::Spiderling)).expect("one hatched");
    assert!(!g.actors[y].allied());
    assert!(!g.can_target_for_test(y, i) && g.can_target_for_test(y, 0));
}

#[test]
fn nothing_is_severed_from_a_gel_sac() {
    let (mut g, sac) = wearing(&GEL_SAC, None);
    let arm = graft(&mut g, 0, &HUMAN_ARM, Some(sac));
    let hand = graft(&mut g, 0, &HUMAN_HAND, Some(arm));
    let i = sturdy(&mut g, Species::Hound, (ME.0 + 1, ME.1));
    let atk = g.actors[i].body.attacks().remove(0);
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = 1;
    }
    assert_eq!(g.sever_chance(i, &atk, &g.player().body, arm), 0.0);
    assert!(g.sever_chance(i, &atk, &g.player().body, hand) > 0.0, "only what is attached to the sac");
}

#[test]
fn a_second_pulse_turns_one_killing_blow_a_floor() {
    for how in [Cut::Sever, Cut::Destroy] {
        let mut g = bare_arena(1, ME);
        g.actors.truncate(1);
        // Tier 4 without a second head to live by.
        let head = find(&g.player().body, &HUMAN_HEAD);
        let smart = Box::leak(Box::new(PartDef { intelligence: 30.0, ..HUMAN_HEAD.clone() }));
        g.actors[0].body.part_mut(head).unwrap().def = smart;
        graft(&mut g, 0, &SECOND_PULSE, None);
        let die = |g: &mut Game| {
            g.actors[0].body.part_mut(head).unwrap().hp = -3;
            g.test_cut(PLAYER_ID, head, "a rat", how);
        };
        // A blow that doesn't kill spends nothing.
        let foot = find(&g.player().body, &HUMAN_FOOT);
        g.test_cut(PLAYER_ID, foot, "a rat", how);
        assert!(g.player().body.part(foot).is_none());
        die(&mut g);
        assert_eq!(g.state, RunState::Playing);
        assert_eq!(g.player().body.part(head).map(|p| p.hp), Some(1));
        g.depth += 1;
        die(&mut g);
        assert_eq!(g.state, RunState::Playing, "another floor, another beat");
        die(&mut g);
        assert_eq!(g.state, RunState::Dead);
    }
}

#[test]
fn a_creatures_second_pulse_beats_too() {
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    let i = spawn(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    let id = g.actors[i].id;
    // The skull keeps it bright; losing both heads at once kills it.
    let own = heads(&g.actors[i].body)[0];
    graft(&mut g, i, &SECOND_PULSE, None);
    let skull = graft(&mut g, i, &BULB_SKULL, None);
    g.actors[i].body.part_mut(own).unwrap().hp = 0;
    g.test_cut(id, skull, "you", Cut::Destroy);
    assert!(g.actor(id).is_some_and(|a| a.body.is_alive()));
    assert!(logged(&g, "beats once"));
}

// ---- Strikes ----

#[test]
fn a_too_long_arm_strikes_from_two_tiles_with_whatever_it_holds() {
    let (mut g, arm) = wearing(&TOO_LONG_ARM, None);
    graft(&mut g, 0, &HUMAN_HAND, Some(arm));
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 2, ME.1));
    let id = g.actors[i].id;
    let reach = g.attacks_reaching(0, i);
    let from: Vec<PartId> = reach.iter().map(|a| g.player().body.attacks()[*a].source).collect();
    assert_eq!(from.len(), 1);
    assert_eq!(g.player().body.parent(from[0]).map(|p| p.id), Some(arm));
    assert!(g.player_can_reach(id));
    assert!(g.player_act(Action::Attack { target: id, attack: reach[0], aim: None }), "{:?}", g.log.last());
    // A wall in between stops it.
    g.map.set(ME.0 + 1, ME.1, Tile::Wall);
    assert!(!g.player_can_reach(id));
}

#[test]
fn a_folding_arm_strikes_whoever_steps_away() {
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    toughen(&mut g);
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    graft(&mut g, i, &BULB_SKULL, None);
    let arm = graft(&mut g, i, &FOLDING_ARM, None);
    graft(&mut g, i, &PROBE_FINGER, Some(arm));
    let snaps = |g: &Game| g.log.iter().filter(|m| m.contains("snaps after you")).count();
    assert!(g.player_act(Action::Move(0, 1)));
    assert_eq!(snaps(&g), 0, "still beside it");
    assert!(g.player_act(Action::Move(-1, 0)));
    assert_eq!(snaps(&g), 1);
    assert!(g.player_act(Action::Move(0, 1)));
    assert_eq!(snaps(&g), 1, "no longer beside it");
    // The player's strikes a creature that leaves.
    let (mut g, arm) = wearing(&FOLDING_ARM, None);
    graft(&mut g, 0, &PROBE_FINGER, Some(arm));
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 2, ME.1));
    let id = g.actors[i].id;
    g.update_fov();
    g.test_strike_leavers(id, (ME.0 + 1, ME.1));
    assert!(logged(&g, "Your folding arm snaps after the ape."), "{:?}", g.log);
}

#[test]
fn a_sucker_pad_hands_a_status_on() {
    let (mut g, _) = wearing(&SUCKER_PAD, Some(&HUMAN_ARM));
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    let atk = g.player().body.attacks().remove(player_attack(&g, &SUCKER_PAD));
    g.test_strike(0, i, &atk, None);
    assert!(g.actors[i].status.list.is_empty(), "nothing to hand on");
    give(&mut g, 0, StatusKind::Kindled, 1, 9);
    give(&mut g, 0, StatusKind::Slow, 20, 9);
    g.test_strike(0, i, &atk, None);
    assert!(g.actors[i].status.has(StatusKind::Slow) && !g.player().status.has(StatusKind::Slow));
    assert!(g.player().status.has(StatusKind::Kindled), "good ones stay");
}

#[test]
fn a_surgeons_hand_severs_twice_as_often() {
    let (mut g, _) = wearing(&SURGEONS_HAND, Some(&HUMAN_ARM));
    let i = sturdy(&mut g, Species::Ape, (ME.0 + 1, ME.1));
    let at = player_attack(&g, &SURGEONS_HAND);
    let atk = g.player().body.attacks().remove(at);
    let theirs = g.actors[i].body.attacks().remove(0);
    let limb = g.actors[i].body.parts.iter_mut().find(|p| p.category() == Category::Limb).unwrap();
    limb.hp = limb.max_hp() - 1;
    let limb = limb.id;
    let plain = g.sever_chance(i, &theirs, &g.actors[i].body, limb);
    let cut = g.sever_chance(0, &atk, &g.actors[i].body, limb);
    assert!(plain > 0.0 && (cut - 2.0 * plain).abs() < 1e-3, "{plain} {cut}");
}

// ---- Getting about, holding, thinking ----

#[test]
fn a_phase_leg_steps_through_a_thin_wall_then_waits() {
    let mut g = with_part(1, ME, &PHASE_LEG, AbilityKind::WallStep, AbilityMode::Key(1));
    g.actors.truncate(1);
    graft(&mut g, 0, &BULB_SKULL, None);
    let past = (ME.0 + 2, ME.1);
    assert!(!g.player_act(Action::WallStep { dx: 1, dy: 0 }), "no wall there");
    only_open(&mut g, &[ME, past]);
    assert!(!g.player_act(Action::WallStep { dx: 0, dy: 1 }), "too thick");
    assert_eq!(g.player().pos, ME);
    assert!(g.player_act(Action::WallStep { dx: 1, dy: 0 }), "{:?}", g.log.last());
    assert!(g.cues.iter().any(|c| c.sound == Sound::Alien(Strange::WallStep)));
    assert_eq!(g.player().pos, past);
    assert!(!g.player_act(Action::WallStep { dx: -1, dy: 0 }), "it has to wait");
    for _ in 0..10 {
        g.player_act(Action::Wait);
    }
    assert!(g.player_act(Action::WallStep { dx: -1, dy: 0 }));
    assert_eq!(g.player().pos, ME);
}

#[test]
fn a_creature_steps_through_a_wall_to_get_at_you() {
    let mut g = bare_arena(1, ME);
    g.actors.truncate(1);
    toughen(&mut g);
    // One wall apart, a long way round.
    let lane = [(3, 2), ME, (3, 5), (3, 6), (4, 7), (5, 6), (5, 5), (5, 4), (3, 3)];
    only_open(&mut g, &lane);
    g.actors[0].pos = (3, 2);
    let i = spawn(&mut g, Species::Ape, (5, 4));
    graft(&mut g, i, &BULB_SKULL, None);
    graft(&mut g, i, &ANTENNA, None);
    graft(&mut g, i, &PHASE_LEG, None);
    assert!(!g.test_wall_step(i, (5, 6)), "no shorter through the wall");
    assert!(g.test_wall_step(i, (3, 2)));
    assert_eq!(g.actors[i].pos, ME);
    assert!(!g.test_wall_step(i, (3, 2)), "it waits like you do");
}

#[test]
fn stilts_cross_what_wings_do_at_any_size() {
    let mut b = human(&mut IdGen::default());
    let mut ids = IdGen::after(&b);
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    b.add(Part::grown(ids.next(), &STILT_LEG), Some(torso));
    assert!(!b.moves().flies, "not for a dim mind");
    b.add(Part::grown(ids.next(), &BULB_SKULL), Some(torso));
    assert!(b.moves().flies);
}

#[test]
fn a_tendril_bundle_holds_two_things() {
    let (mut g, hand) = wearing(&TENDRIL_BUNDLE, Some(&HUMAN_ARM));
    let sword = |g: &mut Game| Gear::new(g.ids().next(), &SHORT_SWORD);
    let (a, b, c) = (sword(&mut g), sword(&mut g), sword(&mut g));
    let body = &mut g.actors[0].body;
    body.grips.clear();
    let first = a.id;
    assert!(body.hold(hand, a).unwrap().is_empty());
    assert!(!body.hand_is_full(hand));
    assert!(body.hold(hand, b).unwrap().is_empty());
    assert_eq!(body.attacks().iter().filter(|a| a.source == hand).count(), 2, "each its own attack");
    let freed: Vec<_> = body.hold(hand, c).unwrap().iter().map(|g| g.id).collect();
    assert_eq!(freed, [first], "the one held longest goes");
    assert!(body.check_grips().is_empty());
    // An ordinary hand in its place has only the one hold.
    body.part_mut(hand).unwrap().def = &HUMAN_HAND;
    assert_eq!(body.check_grips().len(), 1);
}

#[test]
fn a_translator_adds_its_whole_wit_to_any_mind() {
    let mut b = human(&mut IdGen::default());
    let mut ids = IdGen::after(&b);
    let torso = b.parts.iter().find(|p| p.category() == Category::Structural).unwrap().id;
    let before = b.intelligence();
    let id = b.add(Part::grown(ids.next(), &TRANSLATOR), Some(torso));
    assert_eq!(b.intelligence(), before + 4.0);
    b.part_mut(id).unwrap().hp = 0;
    b.refresh_disabled();
    assert_eq!(b.intelligence(), before);
}

#[test]
fn a_dim_wearer_gets_none_of_it() {
    for def in ALIEN_PARTS {
        let left: Vec<_> = at_share(def, Share::Nothing).extra.to_vec();
        assert!(left.iter().all(|e| matches!(e, ExtraEffect::Intelligence(_))), "{}: {left:?}", def.name);
    }
}
