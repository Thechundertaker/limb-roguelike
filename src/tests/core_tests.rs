//! The last floor under the trial: the copy of the player, that nothing of it
//! can be taken, and the choice after it.

use super::alien_fight_tests::{wear, wise};
use super::ending_tests::body_of_tier;
use crate::body::Body;
use crate::creatures::mundane_b2::DIGGING_CLAWS;
use crate::creatures::oddities_b2::GILDED_VENEER;
use crate::game::trial::core::{CORE_ENDINGS, LAST_SUBJECT};
use crate::game::{Action, Game, RunState, Way};
use crate::map::distance;
use crate::save::{decode, encode};
use crate::scores::Score;
use crate::test_util::{graft, index, logged, sturdy_player, tough};
use crate::theme::TrialFloor;

/// The Core, with the player's body put on record on the floor before.
fn at_the_core(seed: u64, before: impl FnOnce(&mut Game)) -> Game {
    let mut g = Game::new(seed);
    before(&mut g);
    g.enter_floor_as(34, Way::Trial(TrialFloor::Gallery));
    g.enter_floor_as(35, Way::Trial(TrialFloor::Core));
    g
}

fn copy(g: &Game) -> u32 {
    assert_eq!(g.actors.len(), 2);
    g.actors[1].id
}

/// The parts and the gear of a body, by name.
fn looks(body: &Body) -> (Vec<&'static str>, Vec<String>) {
    let mut gear: Vec<String> = body.all_gear().map(|(g, _)| g.label()).collect();
    gear.sort();
    (body.parts.iter().map(|p| p.def.name).collect(), gear)
}

fn beaten(g: &mut Game) {
    let id = copy(g);
    g.test_kill(id, "you");
    g.player_act(Action::Wait);
}

#[test]
fn the_copy_is_the_player_as_they_came_down() {
    let mut g = Game::new(5);
    let was = looks(&g.player().body);
    assert!(!was.1.is_empty(), "everyone starts with something on their head");
    g.enter_floor_as(26, Way::Trial(TrialFloor::Receiving));
    // What happens on the way doesn't count.
    let lost = g.player().body.parts.last().unwrap().id;
    g.actors[0].body.sever(lost);
    g.actors[0].body.strip_gear();
    g.enter_floor_as(35, Way::Trial(TrialFloor::Core));
    let c = index(&g, copy(&g));
    let body = &g.actors[c].body;
    assert_eq!(looks(body), was);
    assert!(body.parts.iter().all(|p| p.hp == p.max_hp()));
    assert_eq!((g.actors[c].name(), g.actors[c].glyph()), ("double", '@'));
    assert!(distance(g.actors[c].pos, g.player().pos) > 10 && g.stairs.is_none());
    // Two bodies share no part and no piece of gear.
    let mine: Vec<_> = g.player().body.parts.iter().map(|p| p.id).collect();
    assert!(body.parts.iter().all(|p| !mine.contains(&p.id)));
}

#[test]
fn the_copy_fights_with_everything_it_has() {
    let mut g = at_the_core(6, |g| {
        wear(g, 6);
    });
    sturdy_player(&mut g);
    let id = copy(&g);
    let before: i32 = g.player().body.parts.iter().map(|p| p.hp).sum();
    for _ in 0..60 {
        g.player_act(Action::Wait);
    }
    let after: i32 = g.player().body.parts.iter().map(|p| p.hp).sum();
    assert!(g.actor(id).is_some() && after < before, "it never hit: {:?}", g.log.last());
}

#[test]
fn nothing_of_the_copy_can_be_taken() {
    let mut g = at_the_core(7, |g| {
        wear(g, 3);
    });
    sturdy_player(&mut g);
    let id = copy(&g);
    let me = g.player().pos;
    let side = if g.map.is_walkable(me.0 + 1, me.1) { 1 } else { -1 };
    for _ in 0..400 {
        if g.state != RunState::Playing || g.actor(id).is_none() {
            break;
        }
        let c = index(&g, id);
        g.actors[c].pos = (me.0 + side, me.1);
        g.actors[c].energy = -1_000_000;
        for p in g.actors[c].body.parts.iter_mut() {
            p.hp = p.hp.min(2);
        }
        g.actors[0].pos = me;
        g.player_act(Action::Move(side, 0));
        assert!(g.floor.is_empty() && g.floor_gear.is_empty() && g.floor_consumables.is_empty());
    }
    assert!(g.actor(id).is_none() && !g.copy_lives());
    assert!(g.mulch_piles.is_empty());
    assert!(g.open_ending().is_some());
}

#[test]
fn the_choice_waits_for_the_copy_and_nothing_else_does() {
    let mut g = at_the_core(8, |_| {});
    let c = index(&g, copy(&g));
    tough(&mut g, c);
    sturdy_player(&mut g);
    g.player_act(Action::Wait);
    assert!(g.open_ending().is_none());
    assert!(!g.player_act(Action::AnswerAliens { accept: true }));
    beaten(&mut g);
    assert!(g.open_ending().is_some());
    assert!(!g.player_act(Action::Wait) && logged(&g, "The core is waiting for your answer."));
}

#[test]
fn fusing_wins_the_ending_of_the_players_mind() {
    for tier in 1..=4 {
        let mut g = at_the_core(9, |g| {
            if tier == 4 {
                return wise(g);
            }
            let mut ids = std::mem::take(g.ids());
            g.actors[0].body = body_of_tier(tier, &mut ids);
            *g.ids() = ids;
        });
        beaten(&mut g);
        assert!(g.player_act(Action::AnswerAliens { accept: true }));
        let ending = &CORE_ENDINGS[tier as usize - 1];
        assert_eq!((g.state, g.fused()), (RunState::Won, Some(tier)));
        assert_eq!(g.last_words(), Some(ending.accepted));
        assert_eq!(Score::of(&g).cause, ending.title);
    }
}

#[test]
fn letting_go_wins_as_well_without_a_cutscene() {
    let mut g = at_the_core(10, |_| {});
    beaten(&mut g);
    assert!(g.player_act(Action::AnswerAliens { accept: false }));
    assert_eq!((g.state, g.fused()), (RunState::Won, None));
    assert_eq!(Score::of(&g).cause, LAST_SUBJECT);
    assert!(g.last_words().unwrap().starts_with("You sit down against the core"));
}

#[test]
fn the_copy_never_hides_and_finds_a_player_who_does() {
    let mut g = at_the_core(13, |g| {
        graft(g, 0, &DIGGING_CLAWS, None);
        graft(g, 0, &GILDED_VENEER, None);
    });
    sturdy_player(&mut g);
    let id = copy(&g);
    g.actors[0].rules.b2.buried = true;
    let mut came = false;
    for _ in 0..60 {
        g.player_act(Action::Wait);
        let c = &g.actors[index(&g, id)];
        assert!(!g.is_hidden(c));
        came |= distance(c.pos, g.player().pos) == 1;
    }
    assert!(came);
}

#[test]
fn a_fight_neither_can_win_ends_in_red_mist() {
    let mut g = at_the_core(14, |_| {});
    (0..60).for_each(|_| g.test_drawn_out_turn());
    assert!(logged(&g, "The light in the room turns red.") && logged(&g, "A thick red mist fills the chamber"));
    assert!(g.least_damage() > 0);
    beaten(&mut g);
    g.test_drawn_out_turn();
    assert_eq!(g.least_damage(), 0);
}

#[test]
fn the_copy_closes_its_wounds_a_few_times() {
    let mut g = at_the_core(15, |_| {});
    sturdy_player(&mut g);
    let id = copy(&g);
    let hurt = |g: &mut Game| {
        let i = index(g, id);
        g.actors[i].energy = -1_000_000;
        g.actors[i].body.parts.iter_mut().for_each(|p| p.hp = 1);
        g.player_act(Action::Wait);
        g.actors[index(g, id)].body.parts.iter().all(|p| p.hp == p.max_hp())
    };
    let mended: Vec<bool> = (0..4).map(|_| hurt(&mut g)).collect();
    assert_eq!(mended, [true, true, true, false]);
}

#[test]
fn dying_to_the_copy_is_a_loss() {
    let mut g = at_the_core(11, |_| {});
    for p in g.actors[0].body.parts.iter_mut() {
        p.hp = 1;
    }
    let c = index(&g, copy(&g));
    tough(&mut g, c);
    for _ in 0..400 {
        if g.state == RunState::Playing {
            g.player_act(Action::Wait);
        }
    }
    assert_eq!(g.state, RunState::Dead);
    assert!(g.won_ending().is_none() && g.fused().is_none());
}

#[test]
fn a_saved_run_keeps_the_copy_and_the_question() {
    let g = at_the_core(12, |_| {});
    let mut g = decode(&encode(&g).unwrap()).unwrap();
    assert!(g.copy_lives());
    beaten(&mut g);
    let mut g = decode(&encode(&g).unwrap()).unwrap();
    assert!(g.open_ending().is_some());
    g.player_act(Action::AnswerAliens { accept: true });
    assert_eq!(g.state, RunState::Won);
}
