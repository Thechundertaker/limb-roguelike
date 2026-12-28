//! The floors under the trial: the way from one to the next, their main
//! machines, and what each does while its machine runs.

use crate::game::boss_floor::Way;
use crate::game::cues::Sound;
use crate::game::trial::belts::{BELT_EVERY, CRATE_EVERY, CRATE_NEAR};
use crate::game::trial::crushers::CRUSH_EVERY;
use crate::game::trial::MACHINE_WORK;
use crate::game::{Action, Game, RunState, Species};
use crate::map::{distance, Heading, Tile};
use crate::mutate::Role;
use crate::test_util::{logged, par_seeds, sturdy, sturdy_player};
use crate::theme::{Theme, TrialFloor};

const DEPTH: u32 = 26;

/// The player on a floor under the trial, hard to kill.
fn on(floor: TrialFloor, seed: u64) -> Game {
    let mut g = Game::new(seed);
    g.enter_floor_as(DEPTH, Way::Trial(floor));
    sturdy_player(&mut g);
    g
}

/// The same with nobody else there.
fn alone_on(floor: TrialFloor, seed: u64) -> Game {
    let mut g = on(floor, seed);
    g.actors.truncate(1);
    g
}

fn machines(g: &Game) -> Vec<(i32, i32)> {
    g.map.tiles_of(Tile::MainMachine)
}

/// Stop every main machine by hand.
fn stop_machines(g: &mut Game) {
    for m in machines(g) {
        while g.map.tile(m.0, m.1) == Tile::MainMachine {
            // A belt may have taken them along.
            g.actors[0].pos = (m.0, m.1 + 1);
            assert!(g.player_act(Action::Move(0, -1)), "{:?}", g.log.last());
        }
    }
}

fn wait(g: &mut Game, turns: u64) {
    for _ in 0..turns {
        assert!(g.player_act(Action::Wait));
    }
}

#[test]
fn stopping_the_main_machine_opens_the_stairs() {
    for floor in TrialFloor::ALL {
        let mut g = alone_on(floor, 1);
        assert!(!g.stairs_open() && g.running_machine() == Some(floor.machine()));
        let at = machines(&g)[0];
        g.actors[0].pos = g.stairs.unwrap();
        assert!(!g.player_act(Action::Descend));
        assert!(logged(&g, "stay shut while the"));
        for turn in 1..MACHINE_WORK {
            g.actors[0].pos = (at.0, at.1 + 1);
            assert!(g.player_act(Action::Move(0, -1)));
            assert!(!g.stairs_open(), "after {turn} turns");
        }
        // Work done stays done.
        g.actors[0].pos = g.arrival;
        wait(&mut g, 3);
        stop_machines(&mut g);
        assert!(g.stairs_open() && g.running_machine().is_none() && logged(&g, "The stairs are open."));
        assert_eq!(g.map.tile(at.0, at.1), Tile::StoppedMachine);
    }
}

#[test]
fn the_way_leads_from_floor_to_floor_and_nowhere_else() {
    // Floor 30 would be a boss floor.
    for depth in [26, 29] {
        let mut g = Game::new(3);
        g.fed = 2;
        g.enter_floor_as(depth, Way::Trial(TrialFloor::Receiving));
        sturdy_player(&mut g);
        g.actors.truncate(1);
        g.alien_fights.most_parts = 6;
        g.alien_fights.last.summons = true;
        stop_machines(&mut g);
        g.actors[0].pos = g.stairs.unwrap();
        assert!(g.ways_below().is_none() && g.next_stop().is_none() && !g.summons_works_here());
        assert!(!g.player_act(Action::DescendTo(Way::Floor(Theme::Caves))));
        assert!(!g.player_act(Action::DescendTo(Way::Trial(TrialFloor::Receiving))));
        assert!(g.can_go_down() && g.player_act(Action::Descend), "{:?}", g.log.last());
        assert_eq!((g.depth, g.theme), (depth + 1, Theme::Trial(TrialFloor::MulchWorks)));
        assert!(g.boss.is_none() && g.fed == 0 && !g.stairs_open());
    }
}

#[test]
fn nothing_follows_the_player_down_but_an_ally_does() {
    let mut g = on(TrialFloor::Receiving, 5);
    g.actors.truncate(1);
    let stairs = g.stairs.unwrap();
    let friend = g.add_test_enemy(Species::Goblin, (stairs.0 + 1, stairs.1));
    let clever =
        Species::ALL.into_iter().find(|s| s.body(&mut crate::body::IdGen::default()).intelligence_tier() >= 3).unwrap();
    g.add_test_enemy(clever, (stairs.0 - 1, stairs.1));
    g.actors.iter_mut().find(|a| a.id == friend).unwrap().rules.freed = true;
    stop_machines_unseen(&mut g);
    g.actors[0].pos = stairs;
    assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
    assert!(g.followers.is_empty() && g.actor(friend).is_some_and(|a| a.allied()));
}

/// Stopped without a turn passing.
fn stop_machines_unseen(g: &mut Game) {
    for m in machines(g) {
        g.map.set(m.0, m.1, Tile::StoppedMachine);
    }
}

#[test]
fn a_guard_without_a_seal_waits_at_the_machine_and_nobody_at_the_arrival() {
    for floor in TrialFloor::ALL {
        par_seeds(0..12, |seed| {
            let g = on(floor, seed);
            let what = format!("{} {seed}", floor.name());
            assert_eq!(g.seals(), 0, "{what}");
            assert!(g.special.is_empty(), "{what}");
            let at = machines(&g)[0];
            let room = (0..g.rooms.len()).find(|r| g.rooms[*r].distance_to(at) <= 1).unwrap();
            let guards = g.actors.iter().filter(|a| a.role == Some(Role::Guard) && a.mind.room == Some(room));
            assert!(guards.count() >= 1, "{what}");
            assert!(g.actors[1..].iter().all(|a| g.room_at(a.pos) != g.arrival_room), "{what}");
            assert_eq!(g.actors.iter().filter(|a| a.role == Some(Role::Loner)).count(), 1, "{what}");
        });
    }
}

// ---- Receiving ----

/// A belt tile the next of which runs on the same way.
fn long_belt(g: &Game) -> ((i32, i32), Heading) {
    let on_belt = |t: (i32, i32), h: Heading| g.map.tile(t.0, t.1) == Tile::Belt(h);
    Heading::ALL
        .into_iter()
        .flat_map(|h| g.map.tiles_of(Tile::Belt(h)).into_iter().map(move |t| (t, h)))
        .find(|(t, h)| (1..=3).all(|n| on_belt((t.0 + h.step().0 * n, t.1 + h.step().1 * n), *h)))
        .expect("a belt of some length")
}

/// Receiving without a crate in it.
fn bare_belts(seed: u64) -> Game {
    let mut g = alone_on(TrialFloor::Receiving, seed);
    for c in std::mem::take(&mut g.rules.trial.floor.crates) {
        g.map.set(c.at.0, c.at.1, c.under);
    }
    g
}

#[test]
fn belts_carry_who_and_what_is_on_them_until_the_drive_stops() {
    let mut g = bare_belts(2);
    let (at, h) = long_belt(&g);
    let after = |n: i32| (at.0 + h.step().0 * n, at.1 + h.step().1 * n);
    g.actors[0].pos = at;
    let rock = g.floor_gear[0].1.clone();
    g.floor_gear.push((at, rock));
    wait(&mut g, 2 * BELT_EVERY);
    assert_eq!(g.player().pos, after(2));
    assert!(!g.gear_at(after(2)).is_empty(), "what lies there comes along");
    assert!(g.in_view(after(3)), "and the player's view is that of where they are");
    stop_machines_unseen(&mut g);
    wait(&mut g, 2 * BELT_EVERY);
    assert_eq!(g.player().pos, after(2));
}

#[test]
fn a_belt_leaves_fliers_and_whoever_has_no_room() {
    let mut g = bare_belts(2);
    let (at, h) = long_belt(&g);
    let next = (at.0 + h.step().0, at.1 + h.step().1);
    g.map.set(next.0, next.1, Tile::Machine);
    g.actors[0].pos = at;
    wait(&mut g, BELT_EVERY);
    assert_eq!(g.player().pos, at);
    g.map.set(next.0, next.1, Tile::Belt(h));
    g.actors[0].pos = g.arrival;
    let bat = sturdy(&mut g, Species::Bat, at);
    assert!(g.actors[bat].body.moves().flies);
    wait(&mut g, BELT_EVERY);
    assert_eq!(g.actors[bat].pos, at, "it flies over");
}

#[test]
fn a_crate_opens_when_the_player_comes_near_and_something_gets_out() {
    let mut g = bare_belts(4);
    let (at, _) = long_belt(&g);
    let under = g.map.tile(at.0, at.1);
    stop_machines_unseen(&mut g);
    g.map.set(at.0, at.1, Tile::Crate);
    g.rules.trial.floor.crates.push(crate::game::trial::belts::Crate { at, under });
    let room = g.room_at(at).unwrap();
    let far = g.rooms[room]
        .tiles()
        .into_iter()
        .find(|t| distance(*t, at) == CRATE_NEAR + 1 && g.map.line_of_sight(*t, at))
        .unwrap();
    g.actors[0].pos = far;
    wait(&mut g, 1);
    assert_eq!((g.map.tile(at.0, at.1), g.actors.len()), (Tile::Crate, 1), "still shut");
    let near = g.rooms[room].tiles().into_iter().find(|t| distance(*t, at) == CRATE_NEAR).unwrap();
    g.actors[0].pos = near;
    wait(&mut g, 1);
    assert!(g.rules.trial.floor.crates.is_empty() && logged(&g, "The crate bursts open"));
    assert_eq!((g.map.tile(at.0, at.1), g.actors.len()), (under, 2));
}

#[test]
fn crates_ride_the_belts_and_more_come_in_while_the_drive_runs() {
    par_seeds(0..10, |seed| {
        let mut g = alone_on(TrialFloor::Receiving, seed);
        let from: Vec<(i32, i32)> = g.rules.trial.floor.crates.iter().map(|c| c.at).collect();
        assert!(!from.is_empty(), "seed {seed}");
        for _ in 0..8 * CRATE_EVERY {
            g.actors.truncate(1);
            wait(&mut g, 1);
            let crates = &g.rules.trial.floor.crates;
            assert_eq!(g.map.tiles_of(Tile::Crate).len(), crates.len(), "seed {seed}");
            assert!(crates.iter().all(|c| matches!(c.under, Tile::Belt(_))), "seed {seed}");
        }
        let now = g.rules.trial.floor.crates.len();
        assert!(now > from.len(), "seed {seed}: {now} of {}, {:?}", from.len(), g.floor_turns);
        stop_machines_unseen(&mut g);
        let left = g.rules.trial.floor.crates.len();
        wait(&mut g, 3 * CRATE_EVERY);
        assert_eq!(g.rules.trial.floor.crates.len(), left, "seed {seed}");
    });
}

// ---- Mulch Works ----

/// Beside a crusher, one turn before it comes down.
fn before_the_crush(seed: u64) -> (Game, (i32, i32)) {
    let mut g = alone_on(TrialFloor::MulchWorks, seed);
    let at = g.map.tiles_of(Tile::Crusher)[0];
    g.floor_turns = CRUSH_EVERY - 2;
    (g, at)
}

#[test]
fn crushers_light_up_a_turn_ahead_and_hit_who_stays() {
    let (mut g, at) = before_the_crush(1);
    g.actors[0].pos = at;
    g.update_fov();
    assert!(g.trial_marks().is_empty());
    let health = |g: &Game| g.player().body.parts.iter().map(|p| p.hp).sum::<i32>();
    let before = health(&g);
    wait(&mut g, 1);
    assert!(g.trial_marks().contains(&at) && health(&g) >= before, "a turn's warning");
    wait(&mut g, 1);
    assert!(g.trial_marks().is_empty() && health(&g) < before && logged(&g, "The crusher hits"));
    assert!(g.cues.iter().any(|c| matches!(c.sound, Sound::Place(_))));
}

#[test]
fn a_step_is_enough_to_get_off_a_strip() {
    par_seeds(0..20, |seed| {
        let g = alone_on(TrialFloor::MulchWorks, seed);
        for t in g.map.tiles_of(Tile::Crusher) {
            let off = |d: &(i32, i32)| {
                let n = (t.0 + d.0, t.1 + d.1);
                g.map.is_walkable(n.0, n.1) && g.map.tile(n.0, n.1) != Tile::Crusher
            };
            assert!(crate::game::DIRECTIONS.iter().any(off), "seed {seed}: {t:?}");
        }
    });
}

#[test]
fn stopped_crushers_stay_up() {
    let (mut g, at) = before_the_crush(1);
    g.actors[0].pos = at;
    stop_machines_unseen(&mut g);
    wait(&mut g, 2 * CRUSH_EVERY);
    assert!(!logged(&g, "The crusher hits") && g.trial_marks().is_empty());
}

#[test]
fn what_a_crusher_kills_leaves_double_mulch_and_no_score() {
    let (mut g, at) = before_the_crush(1);
    let id = g.add_test_enemy(Species::Rat, at);
    let i = g.actors.iter().position(|a| a.id == id).unwrap();
    // It dies of the first hit, and never gets to act.
    g.actors[i].energy = -1_000_000;
    let worth: u32 = g.actors[i].body.parts.iter().map(|p| p.mulch_value()).sum();
    let near = crate::game::DIRECTIONS.iter().map(|d| (at.0 + 3 * d.0, at.1 + 3 * d.1));
    g.actors[0].pos = near.into_iter().find(|t| g.map.is_walkable(t.0, t.1)).unwrap_or(g.arrival);
    let score = g.score;
    wait(&mut g, 2);
    assert!(g.actor(id).is_none() && g.state == RunState::Playing);
    let left = g.mulch_at(at);
    assert!(left > worth && left <= 2 * worth && left % 2 == 0, "{left} of a rat worth {worth}");
    assert_eq!(g.score, score, "the machine killed it");
    assert!(g.items_at(at).is_empty(), "nothing drops whole");
}

#[test]
fn loose_parts_on_a_strip_are_crushed_too() {
    let (mut g, at) = before_the_crush(1);
    let mut ids = std::mem::take(g.ids());
    let part = crate::body::Part::new(ids.next(), &crate::body::HUMAN_ARM, crate::body::LimbPos::Lower);
    *g.ids() = ids;
    let worth = part.mulch_value();
    g.floor.push((at, part));
    wait(&mut g, 2);
    assert!(g.items_at(at).is_empty());
    assert_eq!(g.mulch_at(at), 2 * worth);
}

#[test]
fn a_run_under_the_trial_goes_on_after_loading() {
    for floor in TrialFloor::ALL {
        let mut g = on(floor, 8);
        wait(&mut g, 4);
        let mut again = crate::save::decode(&crate::save::encode(&g).unwrap()).unwrap();
        assert_eq!(again.theme, g.theme);
        for _ in 0..20 {
            g.player_act(Action::Wait);
            again.player_act(Action::Wait);
        }
        assert_eq!(g.log, again.log, "{}", floor.name());
    }
}
