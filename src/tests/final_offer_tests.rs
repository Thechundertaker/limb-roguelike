//! Final offer (`game::final_offer`): what brings it on, the condemned
//! prisoner and its chip, the Sergeant as he waits, his offers and his
//! summons.

use super::alien_fight_tests::{aliens, to_open_stairs, wear, win, wise};
use super::ending_tests::body_of_tier;
use crate::creatures::conqueror_builder::Conqueror;
use crate::game::alien_fights::{AlienFights, Stop};
use crate::game::endings::{ENDINGS, FINAL_ENDINGS};
use crate::game::{Action, Game, RunState, Shot, Species, Way};
use crate::save::{decode, encode};
use crate::scores::Score;
use crate::status::StatusKind;
use crate::test_util::*;
use crate::theme::Theme;

const LAUGHTER: &str = "Something far away stops laughing.";

/// A run that turned Freedom down, wearing `parts` alien parts.
pub(super) fn after_freedom(seed: u64, parts: usize) -> Game {
    let mut g = Game::new(seed);
    sturdy_player(&mut g);
    wear(&mut g, parts);
    g.alien_fights.been_to = [true, true];
    g
}

/// Beat the boss of floor `depth`, fed to `level`, and stand on its stairs.
pub(super) fn beat_boss(g: &mut Game, depth: u32, level: u32) {
    g.fed = level;
    g.enter_floor_as(depth, Way::Boss(0));
    let boss = g.boss.as_ref().expect("a boss floor").id;
    g.test_kill(boss, "you");
    g.actors.truncate(1);
    g.rules.rl3.risers.clear();
    g.actors[0].pos = g.stairs.expect("stairs");
    g.update_fov();
}

/// On the bridge, with the prisoner alive.
fn on_the_bridge(seed: u64) -> Game {
    let mut g = after_freedom(seed, 6);
    beat_boss(&mut g, 10, 3);
    beat_boss(&mut g, 15, 3);
    assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
    assert_eq!((g.theme, g.depth), (Theme::FinalOffer, 15));
    g
}

/// The Sergeant's id.
pub(super) fn sergeant(g: &Game) -> u32 {
    g.actors.iter().find(|a| a.at_ease()).expect("the Sergeant").id
}

/// The prisoner is dead, and the player stands next to the Sergeant. Gives
/// the step into him.
pub(super) fn met_him(seed: u64) -> (Game, (i32, i32)) {
    let mut g = on_the_bridge(seed);
    win(&mut g);
    let step = walk_up(&mut g);
    (g, step)
}

pub(super) fn walk_up(g: &mut Game) -> (i32, i32) {
    let him = g.actor(sergeant(g)).expect("there").pos;
    g.actors[0].pos = (him.0, him.1 + 1);
    g.update_fov();
    (0, -1)
}

pub(super) fn answer(g: &mut Game, accept: bool) {
    assert!(g.player_act(Action::AnswerAliens { accept }));
}

// ---- The way in ----

#[test]
fn two_bosses_fed_to_the_full_bring_it_on() {
    let mut g = after_freedom(1, 6);
    beat_boss(&mut g, 10, 3);
    assert!(logged(&g, LAUGHTER) && g.next_stop().is_none() && g.ways_below().is_some());
    g.log.clear();
    beat_boss(&mut g, 15, 3);
    assert!(!logged(&g, LAUGHTER), "it only stops once");
    assert_eq!((g.next_stop(), g.ways_below()), (Some(Stop::FinalOffer), None));
    assert!(!g.player_act(Action::DescendTo(Way::Boss(0))), "there is no other way");
}

#[test]
fn a_boss_that_was_fed_less_breaks_the_row() {
    let mut g = after_freedom(2, 6);
    for (depth, level) in [(10, 3), (15, 2), (20, 3)] {
        beat_boss(&mut g, depth, level);
        assert!(g.next_stop().is_none(), "floor {depth}");
    }
    beat_boss(&mut g, 25, 3);
    assert_eq!(g.next_stop(), Some(Stop::FinalOffer));
}

#[test]
fn bosses_before_freedom_dont_count() {
    let mut g = after_freedom(3, 6);
    g.alien_fights.been_to = [true, false];
    beat_boss(&mut g, 10, 3);
    beat_boss(&mut g, 15, 3);
    assert!(!logged(&g, LAUGHTER));
    assert_eq!(g.next_stop(), Some(Stop::Freedom));
    g.alien_fights.been_to[1] = true;
    assert!(g.next_stop().is_none());
}

/// The parts have to be worn as the player leaves, and the next boss gives
/// another chance if it was fed as well.
#[test]
fn it_takes_six_alien_parts_on_the_body() {
    let mut g = after_freedom(4, 5);
    beat_boss(&mut g, 10, 3);
    beat_boss(&mut g, 15, 3);
    assert!(g.next_stop().is_none());
    g.enter_floor(16);
    wear(&mut g, 1);
    to_open_stairs(&mut g);
    assert!(g.next_stop().is_none(), "only from a boss floor");
    beat_boss(&mut g, 20, 3);
    assert_eq!(g.next_stop(), Some(Stop::FinalOffer));
}

// ---- The prisoner ----

#[test]
fn the_prisoner_waits_alone_and_there_is_no_way_out() {
    let g = on_the_bridge(5);
    let who = Conqueror::Prisoner.of_run(g.seed).name;
    let foes: Vec<_> = g.actors.iter().skip(1).map(|a| a.rules.alien.own_name).collect();
    assert_eq!(foes, [Some(who)]);
    assert!(g.aliens_live() && g.stairs.is_none() && !g.stairs_open());
}

#[test]
fn its_death_heals_and_leaves_a_chip_with_one_crime() {
    let mut g = on_the_bridge(6);
    wise(&mut g);
    let part = g.actors[0].body.parts[0].id;
    g.actors[0].body.part_mut(part).expect("there").hp = 1;
    give(&mut g, 0, StatusKind::Bleed, 1, 50);
    win(&mut g);
    assert!(g.player().body.parts.iter().all(|p| p.hp == p.max_hp()));
    assert!(!g.player().status.has(StatusKind::Bleed));
    let notes: Vec<String> = g.floor_gear.iter().filter_map(|(_, x)| x.junk_note()).collect();
    let [note] = notes.as_slice() else { panic!("one chip: {notes:?}") };
    let who = Conqueror::Prisoner.of_run(g.seed).name;
    assert!(note.starts_with(&format!("Name: {who}. Crime: ")) && !note.contains(';'), "{note}");
    assert!(note.ends_with(". Punishment: death."), "{note}");
}

#[test]
fn a_drawn_out_fight_there_has_no_crowd() {
    let mut g = on_the_bridge(7);
    g.log.clear();
    (0..60).for_each(|_| g.test_drawn_out_turn());
    assert!(logged(&g, "The air tastes of metal.") && logged(&g, "A thick red mist fills the bridge"));
    assert!(!g.log.iter().any(|l| l.contains('"') || l.contains("glass")), "{:?}", g.log);
    assert!(g.least_damage() > 0);
}

// ---- The Sergeant ----

#[test]
fn he_comes_once_the_prisoner_is_dead_and_only_waits() {
    let (mut g, _) = met_him(8);
    let id = sergeant(&g);
    let (at, name) = g.actor(id).map(|a| (a.pos, a.name())).expect("there");
    assert_eq!(name, "Sergeant");
    assert!(g.open_ending().is_none() && g.stairs.is_none(), "he waits to be spoken to");
    assert!(g.actor(id).is_some_and(|a| a.body.parts.iter().all(|p| p.hp == p.max_hp())));
    let hp = g.player().body.total_hp();
    g.rules.t3_noticed = false;
    g.log.clear();
    for _ in 0..40 {
        assert!(g.player_act(Action::Wait));
    }
    let him = g.actor(id).expect("still there");
    assert_eq!((him.pos, him.name()), (at, "Sergeant"));
    assert_eq!(g.player().body.total_hp(), hp);
    let about_him = |l: &&String| l.contains("The Sergeant ") || l.contains("cunning mind");
    assert_eq!(g.log.iter().find(about_him), None, "he does nothing worth a word");
    assert!(!g.player_act(Action::Descend), "no way out without an answer");
}

#[test]
fn whatever_is_done_to_him_starts_the_offer_and_takes_no_time() {
    let (mut g, (dx, dy)) = met_him(9);
    let id = sergeant(&g);
    let (me, part) = (g.player().pos, g.player().body.parts[0].id);
    for action in [
        Action::Attack { target: id, attack: 0, aim: None },
        Action::Shoot { shot: Shot::Natural(part), target: id },
        Action::Move(dx, dy),
        Action::Move(dx, dy),
    ] {
        let turns = g.player_turns;
        assert!(g.player_act(action), "{action:?}");
        assert!(g.open_ending().is_some());
        assert!(!g.player_act(Action::Wait) && logged(&g, "He is waiting for your answer."));
        answer(&mut g, false);
        assert_eq!((g.player_turns, g.player().pos), (turns, me));
        // Only the first time does he take a blow for a question.
        g.alien_fights.last.refused = matches!(action, Action::Move(..));
    }
    assert!(g.actor(id).is_some_and(|a| a.at_ease() && a.body.parts.iter().all(|p| p.hp == p.max_hp())));
}

#[test]
fn nothing_that_isnt_meant_for_him_reaches_him() {
    let (mut g, _) = met_him(10);
    let (him, me) = (index(&g, sergeant(&g)), g.player().pos);
    let part = g.actors[him].body.parts[0].id;
    let atk = g.player().body.attacks()[0].clone();
    assert_eq!(g.strike(0, him, &atk, None, 100), None);
    g.wear_down(him, part, 500, "fire", "Flames lick at", false);
    assert!(!g.test_b2_inflict(him, StatusKind::Burning));
    let beast = sturdy(&mut g, Species::Wolf, (me.0 + 1, me.1));
    let (wolf, sergeant) = (&g.actors[beast], &g.actors[him]);
    assert!(!g.hostile(wolf, sergeant) && !g.hostile(g.player(), sergeant));
    assert!(sergeant.body.parts.iter().all(|p| p.hp == p.max_hp()) && sergeant.status.list.is_empty());
}

#[test]
fn each_mind_gets_his_offer_as_it_is_when_they_speak() {
    let (mut g, (dx, dy)) = met_him(11);
    for tier in [3, 1, 4, 2] {
        let mut ids = std::mem::take(g.ids());
        g.actors[0].body = if tier < 4 { body_of_tier(tier, &mut ids) } else { body_of_tier(1, &mut ids) };
        *g.ids() = ids;
        if tier == 4 {
            wise(&mut g);
        }
        assert!(g.player_act(Action::Move(dx, dy)));
        let ending = &FINAL_ENDINGS[tier as usize - 1];
        assert_eq!(g.open_ending().map(|e| e.title), Some(ending.title));
        answer(&mut g, false);
        assert!(logged(&g, ending.denied));
    }
}

#[test]
fn taking_his_offer_is_a_victory_of_its_own() {
    let (mut g, (dx, dy)) = met_him(12);
    g.player_act(Action::Move(dx, dy));
    let mut g = decode(&encode(&g).expect("saves")).expect("loads");
    let title = g.open_ending().expect("a save keeps the question").title;
    answer(&mut g, true);
    assert_eq!((g.state, g.won_ending().map(|e| e.title)), (RunState::Won, Some(title)));
    let score = Score::of(&g);
    assert!(score.won && score.cause == title && ENDINGS.iter().all(|e| e.title != title));
}

// ---- The summons ----

#[test]
fn turning_him_down_opens_the_stairs_and_leaving_gives_the_summons() {
    let (mut g, (dx, dy)) = met_him(13);
    g.player_act(Action::Move(dx, dy));
    answer(&mut g, false);
    assert!(g.stairs_open() && !g.alien_fights.last.summons);
    g.actors[0].pos = g.stairs.expect("open now");
    let two = g.look_down().expect("the usual choice");
    assert!(g.player_act(Action::DescendTo(two[0])));
    assert!(g.depth == 16 && g.alien_fights.last.summons);
    assert!(logged(&g, "Use it on open stairs to go back to him."), "in plain words for anyone");
    assert!(g.next_stop().is_none() && g.actors.iter().all(|a| !a.at_ease()));
}

#[test]
fn the_summons_leads_back_as_often_as_wanted_and_costs_no_floor() {
    let (mut g, (dx, dy)) = met_him(14);
    g.player_act(Action::Move(dx, dy));
    answer(&mut g, false);
    g.actors[0].pos = g.stairs.expect("open now");
    assert!(g.player_act(Action::Descend));
    let back = Action::DescendTo(Way::Stop(Stop::FinalOffer));
    assert!(!g.summons_works_here() || !g.player_act(back), "not off the stairs");
    for floor in [16, 17] {
        to_open_stairs(&mut g);
        let below = g.ways_below();
        assert!(g.player_act(back), "floor {floor}: {:?}", g.log.last());
        assert_eq!((g.theme, g.depth), (Theme::FinalOffer, floor));
        assert!(aliens(&g).is_empty() && g.actors.len() == 2, "no prisoner");
        assert!(g.stairs_open() && g.stairs.is_some(), "open from the start");
        assert!(!g.summons_works_here());
        let (dx, dy) = walk_up(&mut g);
        assert!(g.player_act(Action::Move(dx, dy)) && g.open_ending().is_some());
        answer(&mut g, false);
        assert_eq!(g.ways_below(), below, "the floors there would have been");
        g.actors[0].pos = g.stairs.expect("stairs");
        assert!(g.player_act(Action::Descend));
        assert_eq!(g.depth, floor + 1);
    }
    assert_eq!(g.log.iter().filter(|l| l.contains("something in your pack")).count(), 1, "there is only one");
}

#[test]
fn without_a_summons_no_stairs_lead_to_him() {
    let mut g = after_freedom(15, 6);
    g.enter_floor(6);
    to_open_stairs(&mut g);
    assert!(!g.player_act(Action::DescendTo(Way::Stop(Stop::FinalOffer))));
    assert_eq!(g.depth, 6);
}

/// Runs saved before there were conquerors.
#[test]
fn an_older_state_of_the_fights_still_loads() {
    #[derive(serde::Serialize)]
    struct Before {
        most_parts: usize,
        been_to: [bool; 2],
    }
    let old = rmp_serde::to_vec_named(&Before { most_parts: 6, been_to: [true, true] }).expect("saves");
    let fights: AlienFights = rmp_serde::from_slice(&old).expect("loads");
    assert!(fights.been_to == [true, true] && fights.last == Default::default());
}
