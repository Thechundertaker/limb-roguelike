//! Creature batch 3, mundane animals (src/game/tongue_pull.rs): Tongue pull
//! (the chameleon) and Fear-proof (the honey badger).

use crate::body::{Category, PartId};
use crate::creatures::mundane_b3::{CHAMELEON_TONGUE, FEARLESS_HEART};
use crate::game::{Action, Game, Grip, Shot, Species};
use crate::map::distance;
use crate::mutate;
use crate::status::{Inflict, StatusKind};
use crate::test_util::{find, graft, human_game, logged, spawn, sturdy, toughen};

/// The chameleon's tongue part on the actor at `idx`.
fn tongue(g: &Game, idx: usize) -> PartId {
    find(&g.actors[idx].body, &CHAMELEON_TONGUE)
}

/// A human at (3, 4) that can't die and a sturdy chameleon `dx` tiles
/// east. Returns the game and the chameleon's index.
fn duel(seed: u64, dx: i32) -> (Game, usize) {
    let mut g = human_game(seed);
    toughen(&mut g);
    let c = sturdy(&mut g, Species::Chameleon, (3 + dx, 4));
    g.log.clear();
    (g, c)
}

/// Fire the chameleon's tongue at the player on seeds until it hits.
/// Returns the game after the first hit.
fn first_hit(dx: i32, before: impl Fn(&mut Game)) -> Game {
    for seed in 0..200 {
        let (mut g, c) = duel(seed, dx);
        before(&mut g);
        let part = tongue(&g, c);
        let hp = |g: &Game| g.actors[0].body.parts.iter().map(|p| p.hp).sum::<i32>();
        let before = hp(&g);
        g.fire_natural(c, 0, part).expect("the tongue is ready");
        if hp(&g) < before {
            return g;
        }
    }
    panic!("the tongue never hit in 200 seeds");
}

#[test]
fn the_chameleons_tongue_drags_you_next_to_it() {
    let g = first_hit(3, |_| {});
    assert!(logged(&g, "The chameleon's tongue drags you in."), "{:?}", g.log);
    assert_eq!(g.actors[0].pos, (5, 4), "dragged to the tile next to the chameleon");
    assert_eq!(distance(g.actors[0].pos, g.actors[1].pos), 1);
}

#[test]
fn a_tongue_hit_from_next_door_drags_nothing() {
    let g = first_hit(1, |_| {});
    assert!(!logged(&g, "drags"), "{:?}", g.log);
    assert_eq!(g.actors[0].pos, (3, 4));
}

#[test]
fn a_held_target_is_not_dragged() {
    let g = first_hit(3, |g| {
        let part = g.actors[0].body.parts[0].id;
        g.actors[0].rules.grab.held.push(Grip {
            by: 999,
            part,
            damage: 0,
            who: "test",
            part_name: "test claw",
            by_player: false,
        });
    });
    assert!(logged(&g, "The chameleon's tongue can't drag you in."), "{:?}", g.log);
    assert_eq!(g.actors[0].pos, (3, 4));
}

#[test]
fn the_tongue_reaches_three_tiles_and_a_chameleon_uses_it() {
    let mut dragged = false;
    for seed in 0..100 {
        let mut g = human_game(seed);
        toughen(&mut g);
        let c = spawn(&mut g, Species::Chameleon, (6, 4));
        g.log.clear();
        g.enemy_act(c);
        assert!(logged(&g, "The chameleon lashes"), "it shoots from 3 tiles: {:?}", g.log);
        if logged(&g, "The chameleon's tongue drags you in.") {
            assert_eq!(g.actors[0].pos, (5, 4));
            dragged = true;
            break;
        }
    }
    assert!(dragged);
}

#[test]
fn a_player_with_a_grafted_tongue_drags_a_creature_in() {
    let mut dragged = false;
    for seed in 0..200 {
        let mut g = human_game(seed);
        let head = g.actors[0].body.parts.iter().find(|p| p.category() == Category::Head).unwrap().id;
        let part = graft(&mut g, 0, &CHAMELEON_TONGUE, Some(head));
        let rat = sturdy(&mut g, Species::Rat, (6, 4));
        let id = g.actors[rat].id;
        g.update_fov();
        let opt = g.shot_options().into_iter().find(|o| o.shot == Shot::Natural(part)).expect("the tongue is a shot");
        assert_eq!(opt.attack.range.map(|r| r.max), Some(3));
        g.log.clear();
        assert!(g.player_act(Action::Shoot { shot: Shot::Natural(part), target: id }), "{:?}", g.log);
        if logged(&g, "Your chameleon tongue drags the rat in.") {
            assert_eq!(g.actors[rat].pos, (4, 4));
            dragged = true;
            break;
        }
    }
    assert!(dragged);
}

#[test]
fn new_rule_extras_roll_at_the_rare_weight() {
    let (normal, rare) = mutate::extra_pools();
    for d in [&CHAMELEON_TONGUE, &FEARLESS_HEART] {
        assert!(rare.iter().any(|(r, _)| std::ptr::eq(*r, d)), "{} is rare", d.name);
        assert!(!normal.iter().any(|(n, _)| std::ptr::eq(*n, d)), "{} is not in the normal pool", d.name);
    }
}

#[test]
fn a_honey_badger_shrugs_off_fright_and_fear_auras() {
    let mut g = human_game(1);
    toughen(&mut g);
    let b = sturdy(&mut g, Species::HoneyBadger, (5, 4));
    g.log.clear();
    assert!(!g.inflict(b, Inflict::new(StatusKind::Frightened, 50, 3), "test", "a test", None));
    assert!(logged(&g, "The honey badger shrugs off the fear."), "{:?}", g.log);
    assert!(!g.actors[b].status.has(StatusKind::Frightened));
    // A king cobra's hood frightens whatever stands next to it...
    let _cobra = sturdy(&mut g, Species::KingCobra, (3, 5));
    assert!(g.status_power(&g.actors[0], StatusKind::Frightened) > 0, "the hood frightens the player");
    // ...but not a player with a honey badger's body.
    let badger = Species::HoneyBadger.body(g.ids());
    g.set_player_body(badger);
    assert_eq!(g.status_power(&g.actors[0], StatusKind::Frightened), 0);
    assert!(!g.inflict(0, Inflict::new(StatusKind::Frightened, 50, 3), "test", "a test", None));
    assert!(logged(&g, "You shrug off the fear."), "{:?}", g.log);
}
