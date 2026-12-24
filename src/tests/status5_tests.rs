//! Tests for the five extras-pass statuses (handoff section 2):
//! frightened, blinded, weakened, burning and exposed, on the player and
//! on creatures. The rules live in `game::status_fx`.

use crate::body::{LimbPos, Part, HUMAN_TORSO};
use crate::creatures::SPIKE_TAIL;
use crate::game::{Action, Game, Shot, Species};
use crate::status::StatusKind;
use crate::test_util::{give, human_game, logged, sturdy_player};

/// The only enemy, at `pos`, that can't die. `still` keeps it from
/// ever acting.
fn enemy(g: &mut Game, species: Species, pos: (i32, i32), still: bool) -> u32 {
    let id = g.place_only_enemy(species, pos);
    for p in g.actors[1].body.parts.iter_mut() {
        p.hp = 100_000;
    }
    if still {
        g.actors[1].energy = -1_000_000;
    }
    id
}

fn hp(g: &Game, idx: usize) -> i32 {
    g.actors[idx].body.parts.iter().map(|p| p.hp).sum()
}

/// The damage of every logged hit whose line starts with `who`
/// ("You hit the rat's head with your fist for 3 (80%).").
fn hits(g: &Game, who: &str) -> Vec<i32> {
    g.log
        .iter()
        .filter(|l| l.starts_with(who) && l.ends_with("%)."))
        .filter_map(|l| {
            let rest = &l[l.rfind(" for ")? + 5..];
            rest.chars().take_while(|c| c.is_ascii_digit()).collect::<String>().parse().ok()
        })
        .collect()
}

// ---- Frightened ----

#[test]
fn a_frightened_player_loses_the_turn_stepping_away() {
    let mut g = human_game(1);
    enemy(&mut g, Species::Hound, (4, 4), true);
    // Two turns: the wait uses one, the next is the panic.
    give(&mut g, 0, StatusKind::Frightened, 100, 2);
    let turns = g.player_turns;
    assert!(g.player_act(Action::Wait));
    assert!(logged(&g, "You panic and back away from the hound."), "{:?}", g.log);
    let pos = g.player().pos;
    assert!(pos.0 == 2 && (pos.1 - 4).abs() <= 1, "one step away: {pos:?}");
    assert_eq!(g.player_turns, turns + 2, "the wait, then the panicked turn passed by itself");
    assert!(logged(&g, "You are no longer frightened."));
    // Over now: the next input is the player's own.
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!(g.player().pos, (pos.0 + 1, pos.1));
}

#[test]
fn a_cornered_frightened_player_cowers() {
    let mut g = human_game(2);
    g.actors[0].pos = (1, 1);
    enemy(&mut g, Species::Hound, (2, 2), true);
    give(&mut g, 0, StatusKind::Frightened, 100, 2);
    g.player_act(Action::Wait);
    assert!(logged(&g, "you cower and lose a turn"), "{:?}", g.log);
    assert_eq!(g.player().pos, (1, 1));
}

#[test]
fn fright_needs_someone_to_fear_and_a_roll() {
    let mut g = human_game(3);
    give(&mut g, 0, StatusKind::Frightened, 100, 5);
    let turns = g.player_turns;
    g.player_act(Action::Wait);
    assert_eq!(g.player_turns, turns + 1, "nobody in sight: no panic");
    assert!(!logged(&g, "panic"));
}

#[test]
fn a_frightened_creature_backs_away() {
    let mut g = human_game(4);
    sturdy_player(&mut g);
    enemy(&mut g, Species::Hound, (4, 4), false);
    give(&mut g, 1, StatusKind::Frightened, 100, 50);
    let hp_before = hp(&g, 0);
    g.actors[1].energy = 0;
    g.player_act(Action::Wait);
    assert!(logged(&g, "The hound panics and backs away from you."), "{:?}", g.log);
    assert!(g.actors[1].pos.0 > 4, "{:?}", g.actors[1].pos);
    assert_eq!(hp(&g, 0), hp_before, "it spent its turns fleeing, not biting");
}

#[test]
fn a_cornered_frightened_creature_cowers() {
    let mut g = human_game(5);
    sturdy_player(&mut g);
    g.actors[0].pos = (2, 2);
    enemy(&mut g, Species::Hound, (1, 1), false);
    give(&mut g, 1, StatusKind::Frightened, 100, 50);
    g.actors[1].energy = 0;
    g.player_act(Action::Wait);
    assert!(logged(&g, "The hound cowers before you."), "{:?}", g.log);
    assert_eq!(g.actors[1].pos, (1, 1));
}

// ---- Blinded ----

#[test]
fn blinding_cuts_vision_but_never_below_one() {
    let mut g = human_game(6);
    enemy(&mut g, Species::Hound, (8, 4), true);
    let (me, hound) = (g.player().body.vision(), g.actors[1].body.vision());
    assert!(me > 3 && hound > 3);
    give(&mut g, 0, StatusKind::Blinded, 2, 5);
    give(&mut g, 1, StatusKind::Blinded, 3, 5);
    assert_eq!(g.actor_vision(g.player()), me - 2);
    assert_eq!(g.actor_vision(&g.actors[1]), hound - 3);
    give(&mut g, 0, StatusKind::Blinded, 1000, 5);
    give(&mut g, 1, StatusKind::Blinded, 1000, 5);
    assert_eq!(g.actor_vision(g.player()), 1);
    assert_eq!(g.actor_vision(&g.actors[1]), 1);
    // The player's sight follows: next door only.
    assert!(g.player_sees((4, 4)));
    assert!(!g.player_sees((5, 4)));
    assert!(g.status_lines(g.player()).iter().any(|l| l.text.starts_with("Blinded (-1000 vision")));
}

#[test]
fn a_blinded_creature_cant_shoot_what_it_cant_see() {
    let mut g = human_game(7);
    enemy(&mut g, Species::GiantSpider, (6, 4), false);
    give(&mut g, 1, StatusKind::Blinded, 1000, 1000);
    for _ in 0..3 {
        g.actors[0].status.list.clear();
        g.actors[0].pos = (3, 4);
        g.actors[1].pos = (6, 4);
        g.player_act(Action::Wait);
    }
    assert!(!logged(&g, "spinnerets"), "{:?}", g.log);
}

// ---- Weakened ----

#[test]
fn a_weakened_player_deals_one_a_hit() {
    let mut g = human_game(8);
    enemy(&mut g, Species::Rat, (4, 4), true);
    give(&mut g, 0, StatusKind::Weakened, 1000, 1000);
    for _ in 0..20 {
        g.player_act(Action::Move(1, 0));
    }
    let h = hits(&g, "You ");
    assert!(h.contains(&1), "{:?}", g.log);
    assert!(h.iter().all(|d| *d <= 1), "{h:?}");
}

#[test]
fn a_weakened_creature_deals_one_a_hit() {
    let mut g = human_game(9);
    sturdy_player(&mut g);
    enemy(&mut g, Species::Hound, (4, 4), false);
    give(&mut g, 1, StatusKind::Weakened, 1000, 1000);
    for _ in 0..20 {
        g.player_act(Action::Wait);
    }
    let h = hits(&g, "The hound ");
    assert!(h.contains(&1), "{:?}", g.log);
    assert!(h.iter().all(|d| *d <= 1), "{h:?}");
}

// ---- Exposed ----

#[test]
fn an_exposed_creature_takes_more_from_bumps_and_shots() {
    let mut g = human_game(10);
    let torso = g.player().body.parts.iter().find(|p| std::ptr::eq(p.def, &HUMAN_TORSO)).unwrap().id;
    let tail = Part::new(g.ids().next(), &SPIKE_TAIL, LimbPos::Lower);
    let tail = g.actors[0].body.add(tail, Some(torso));
    let id = enemy(&mut g, Species::Rat, (4, 4), true);
    give(&mut g, 1, StatusKind::Exposed, 50, 1000);
    for _ in 0..20 {
        g.player_act(Action::Move(1, 0));
    }
    let bumps = hits(&g, "You ");
    assert!(!bumps.is_empty(), "{:?}", g.log);
    assert!(bumps.iter().all(|d| *d >= 50), "{bumps:?}");
    g.log.clear();
    g.actors[1].pos = (6, 4);
    for _ in 0..30 {
        g.actors[0].status.charges.clear();
        g.player_act(Action::Shoot { shot: Shot::Natural(tail), target: id });
    }
    let shots = hits(&g, "You ");
    assert!(!shots.is_empty(), "{:?}", g.log);
    assert!(shots.iter().all(|d| *d >= 50), "{shots:?}");
}

#[test]
fn an_exposed_player_takes_more_from_bites() {
    let mut g = human_game(11);
    sturdy_player(&mut g);
    enemy(&mut g, Species::Rat, (4, 4), false);
    give(&mut g, 0, StatusKind::Exposed, 20, 1000);
    for _ in 0..20 {
        g.player_act(Action::Wait);
    }
    let h = hits(&g, "The rat ");
    assert!(!h.is_empty(), "{:?}", g.log);
    assert!(h.iter().all(|d| *d >= 20), "{h:?}");
}

// ---- Burning ----

#[test]
fn a_burning_player_burns_while_moving_and_stands_still_to_put_it_out() {
    let mut g = human_game(12);
    sturdy_player(&mut g);
    give(&mut g, 0, StatusKind::Burning, 2, 10);
    let before = hp(&g, 0);
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!(hp(&g, 0), before - 2);
    assert!(logged(&g, "Flames lick at your"), "{:?}", g.log);
    assert!(g.player_act(Action::Move(1, 0)));
    assert_eq!(hp(&g, 0), before - 4);
    assert!(g.player_act(Action::Wait));
    assert!(logged(&g, "You stand still and put out the flames."), "{:?}", g.log);
    assert!(!g.player().status.has(StatusKind::Burning));
    assert_eq!(hp(&g, 0), before - 4, "no burn on the turn it goes out");
    assert!(g.status_lines(g.player()).is_empty());
}

#[test]
fn a_burning_creature_that_stands_still_puts_it_out() {
    let mut g = human_game(13);
    enemy(&mut g, Species::Rat, (8, 4), false);
    give(&mut g, 1, StatusKind::Burning, 3, 50);
    // Stunned, it can't move: its first turn burns (it had no turn
    // before to stand still since), the next puts the fire out.
    give(&mut g, 1, StatusKind::Stun, 0, 50);
    g.actors[1].energy = 0;
    let before = hp(&g, 1);
    for _ in 0..4 {
        g.player_act(Action::Wait);
    }
    assert!(logged(&g, "Flames lick at the rat's"), "{:?}", g.log);
    assert!(logged(&g, "The rat stands still and puts out the flames."), "{:?}", g.log);
    assert_eq!(hp(&g, 1), before - 3);
    assert!(!g.actors[1].status.has(StatusKind::Burning));
}

#[test]
fn burning_can_kill_and_is_named_like_poison() {
    let mut g = human_game(14);
    give(&mut g, 0, StatusKind::Burning, 1000, 10);
    g.actors[0].status.list[0].source = "fire beetle";
    // Walking back and forth, it burns a random part each turn: in time
    // the head goes.
    for _ in 0..10 {
        if !g.player_act(Action::Move(if g.player().pos.0 == 3 { 1 } else { -1 }, 0)) {
            break;
        }
    }
    assert!(logged(&g, "Flames lick at your"), "{:?}", g.log);
    assert_eq!(g.cause_of_death.as_deref(), Some("Lost your last head to a fire beetle"), "{:?}", g.log);
}
