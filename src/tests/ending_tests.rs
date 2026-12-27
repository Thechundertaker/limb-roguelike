//! The aliens' offer after Freedom and the four endings (`game::endings`), a
//! victory in the scores (`scores`) and what the run is afterwards.

use super::alien_fight_tests::{aliens, to_open_stairs, win, wise};
use crate::body::{Body, IdGen};
use crate::game::alien_fights::Stop;
use crate::game::cues::{Place, Sound};
use crate::game::endings::ENDINGS;
use crate::game::{Action, Game, RunState, Species, Way};
use crate::save::{decode, encode};
use crate::scores::Score;
use crate::test_util::logged;

/// A body with a mind of this intelligence tier.
pub(super) fn body_of_tier(tier: u32, ids: &mut IdGen) -> Body {
    let clever = |s: &Species| s.body(&mut IdGen::default()).intelligence_tier() == tier;
    Species::ALL.into_iter().find(clever).expect("a species of the tier").body(ids)
}

/// Freedom, won by a mind of this tier.
fn won_freedom(tier: u32) -> Game {
    let mut g = Game::new(21);
    if tier < 4 {
        let mut ids = std::mem::take(g.ids());
        g.actors[0].body = body_of_tier(tier, &mut ids);
        *g.ids() = ids;
    } else {
        wise(&mut g);
    }
    g.alien_fights.most_parts = 6;
    g.alien_fights.been_to[0] = true;
    g.enter_floor_as(6, Way::Stop(Stop::Freedom));
    assert_eq!(aliens(&g).len(), 3);
    win(&mut g);
    g
}

#[test]
fn each_mind_gets_the_ending_of_its_tier() {
    for tier in 1..=4 {
        let g = won_freedom(tier);
        let ending = g.open_ending().expect("an offer");
        assert_eq!(ending.title, ENDINGS[tier as usize - 1].title);
        assert_eq!((g.state, g.stairs), (RunState::Playing, None));
    }
}

#[test]
fn the_proof_makes_no_offer() {
    let mut g = Game::new(22);
    g.enter_floor_as(6, Way::Stop(Stop::TheProof));
    win(&mut g);
    assert!(g.open_ending().is_none() && g.stairs.is_some());
    assert!(!g.player_act(Action::AnswerAliens { accept: true }));
    assert_eq!(g.state, RunState::Playing);
}

#[test]
fn nothing_else_can_be_done_until_they_are_answered() {
    let mut g = won_freedom(2);
    let turns = g.player_turns;
    for action in [Action::Wait, Action::Move(1, 0), Action::PickUp, Action::Descend] {
        assert!(!g.player_act(action));
    }
    assert_eq!(g.player_turns, turns);
    assert!(g.open_ending().is_some());
    assert!(logged(&g, "They are waiting for your answer."));
}

#[test]
fn taking_the_offer_wins_the_run() {
    for tier in 1..=4 {
        let mut g = won_freedom(tier);
        assert!(g.player_act(Action::AnswerAliens { accept: true }));
        let ending = &ENDINGS[tier as usize - 1];
        assert_eq!(g.state, RunState::Won);
        assert_eq!(g.won_ending().map(|e| e.accepted), Some(ending.accepted));
        assert_eq!(g.cause_of_death.as_deref(), Some(ending.title));
        assert!(logged(&g, ending.accepted));
        let score = Score::of(&g);
        assert!(score.won && score.cause == ending.title);
        // It is over: nothing more can be done, and it can't be loaded.
        assert!(!g.player_act(Action::Wait) && g.open_ending().is_none());
        assert!(encode(&g).and_then(|save| decode(&save)).is_err());
    }
}

#[test]
fn turning_it_down_leads_back_to_the_dungeon_for_good() {
    let mut g = won_freedom(3);
    assert!(g.player_act(Action::AnswerAliens { accept: false }));
    assert!(logged(&g, ENDINGS[2].denied));
    assert!(g.cues.iter().any(|c| c.sound == Sound::Place(Place::StairsOpen)));
    assert!(g.state == RunState::Playing && g.won_ending().is_none() && g.open_ending().is_none());
    assert!(!g.player_act(Action::AnswerAliens { accept: true }), "they ask once");
    to_open_stairs(&mut g);
    let two = g.look_down().expect("the usual choice");
    assert!(g.player_act(Action::DescendTo(two[0])));
    // However many alien parts there are, no alien comes again.
    g.alien_fights.most_parts = 20;
    assert_eq!((g.depth, g.next_stop()), (7, None));
    assert!(!Score::of(&g).won);
}

#[test]
fn a_save_keeps_the_question() {
    let g = won_freedom(1);
    let mut back = decode(&encode(&g).expect("saves")).expect("loads");
    assert_eq!(back.open_ending().map(|e| e.title), Some(ENDINGS[0].title));
    assert!(back.player_act(Action::AnswerAliens { accept: true }));
    assert_eq!(back.state, RunState::Won);
}
