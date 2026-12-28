//! The floors under the trial: the way from one to the next, their main
//! machines, and what each does while its machine runs.

use crate::game::boss_floor::Way;
use crate::game::cues::Sound;
use crate::game::floor_ui::StairsState;
use crate::game::trial::belts::{BELT_EVERY, CRATE_EVERY, CRATE_NEAR};
use crate::game::trial::cold_stores::{STOCK, THAW_TURNS};
use crate::game::trial::crushers::CRUSH_EVERY;
use crate::game::trial::gallery::{CAMERA_REST, CAMERA_SIGHT};
use crate::game::trial::guardian_works::{PARTS_MOST, PART_EVERY};
use crate::game::trial::megaforge::FORGE_EVERY;
use crate::game::trial::odds_room::{odds_at, ODDS};
use crate::game::trial::power_plant::{BOLT_EVERY, OUTAGE_DARK};
use crate::game::trial::set_shop::{Scene, SCENE_TURNS, SCENE_WARNING};
use crate::game::trial::MACHINE_WORK;
use crate::game::{Action, Game, RunState, Source, Species};
use crate::map::{distance, Heading, Moves, Tile};
use crate::mapgen::walk_distances_by;
use crate::mutate::Role;
use crate::test_util::{index, logged, par_seeds, sturdy, sturdy_player, tough};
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

/// The plain tiles of a room that nobody stands on.
fn plain_tiles(g: &Game, room: usize) -> Vec<(i32, i32)> {
    let plain = |t: &(i32, i32)| g.map.tile(t.0, t.1) == Tile::Floor && g.actor_at(*t).is_none();
    g.rooms[room].tiles().into_iter().filter(plain).collect()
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
    for floor in TrialFloor::ALL.into_iter().filter(|f| !f.is_core()) {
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
        assert_eq!((g.depth, g.theme), (depth + 1, Theme::Trial(TrialFloor::ALL[1])));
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
    for floor in TrialFloor::ALL.into_iter().filter(|f| !f.is_core()) {
        par_seeds(0..12, |seed| {
            let g = on(floor, seed);
            let what = format!("{} {seed}", floor.name());
            assert_eq!(g.seals(), 0, "{what}");
            assert!(g.special.is_empty(), "{what}");
            let at_machine = |r: usize| machines(&g).iter().any(|m| g.rooms[r].distance_to(*m) <= 1);
            let guards = g.actors.iter().filter(|a| a.role == Some(Role::Guard) && a.mind.room.is_some_and(at_machine));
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

// ---- Cold Stores ----

#[test]
fn each_part_taken_from_the_stock_sends_a_porter() {
    let mut g = alone_on(TrialFloor::ColdStores, 3);
    let stock = g.rules.trial.floor.stock.clone();
    assert_eq!(stock.len(), STOCK);
    let (_, at) = stock[0];
    g.actors[0].pos = at;
    wait(&mut g, 1);
    assert_eq!(g.actors.len(), 1, "looking costs nothing");
    assert!(g.player_act(Action::MulchPart { source: Source::Floor(0) }), "{:?}", g.log.last());
    assert_eq!(g.actors.len(), 2);
    let porter = &g.actors[1];
    assert!(porter.name() == "porter" && porter.rules.alarmed > 0 && logged(&g, "A bell rings"));
    assert!(!g.in_view(porter.pos), "it comes from out of sight");
    assert_eq!(g.rules.trial.floor.stock.len(), STOCK - 1);
}

#[test]
fn stock_that_somebody_else_destroys_calls_nobody() {
    let mut g = alone_on(TrialFloor::ColdStores, 3);
    let (id, at) = *g.rules.trial.floor.stock.iter().max_by_key(|(_, t)| distance(*t, g.arrival)).unwrap();
    assert!(distance(at, g.arrival) > 1);
    g.floor.retain(|(_, p)| p.id != id);
    wait(&mut g, 1);
    assert_eq!(g.actors.len(), 1);
}

#[test]
fn without_its_cooling_the_stock_is_free_until_it_rots() {
    let mut g = alone_on(TrialFloor::ColdStores, 4);
    stop_machines_unseen(&mut g);
    let (_, at) = g.rules.trial.floor.stock[0];
    g.actors[0].pos = at;
    assert!(g.player_act(Action::MulchPart { source: Source::Floor(0) }));
    assert_eq!(g.actors.len(), 1);
    let last = *g.rules.trial.floor.stock.last().unwrap();
    wait(&mut g, u64::from(THAW_TURNS) - 2);
    assert!(g.floor.iter().any(|(_, p)| p.id == last.0), "not yet");
    let before = g.mulch_at(last.1);
    wait(&mut g, 1);
    assert!(g.floor.iter().all(|(_, p)| p.id != last.0) && g.mulch_at(last.1) > before);
    assert!(g.rules.trial.floor.stock.is_empty() && logged(&g, "has thawed"));
}

// ---- Megaforge ----

#[test]
fn gear_drops_off_the_line_on_a_beat_until_the_hammer_stops() {
    let mut g = alone_on(TrialFloor::Megaforge, 2);
    let before = g.floor_gear.len();
    wait(&mut g, FORGE_EVERY - 1);
    assert_eq!(g.floor_gear.len(), before);
    wait(&mut g, 1);
    assert_eq!(g.floor_gear.len(), before + 1);
    let (at, piece) = g.floor_gear.last().unwrap();
    assert!(g.map.tiles_of(Tile::Chute).iter().any(|c| distance(*c, *at) == 1));
    assert_eq!(g.rules.trial.floor.forged, [piece.id]);
    assert!(!g.map.tiles_of(Tile::Embers).is_empty());
    stop_machines(&mut g);
    assert!(g.map.tiles_of(Tile::Embers).is_empty(), "the channels cool");
    let made = g.floor_gear.len();
    wait(&mut g, 2 * FORGE_EVERY);
    assert_eq!(g.floor_gear.len(), made);
}

/// A piece off the line lying free with room round it, and nobody about.
fn with_a_piece(seed: u64) -> (Game, u32, (i32, i32)) {
    let mut g = alone_on(TrialFloor::Megaforge, seed);
    wait(&mut g, FORGE_EVERY);
    let (at, piece) = g.floor_gear.last().unwrap();
    let (at, id) = (*at, piece.id);
    assert!(distance(at, g.arrival) > 4);
    (g, id, at)
}

#[test]
fn the_nearest_creature_with_hands_takes_a_forged_piece() {
    let (mut g, piece, at) = with_a_piece(2);
    let free = |g: &Game, d: i32| {
        let r = g.room_at(at).unwrap();
        g.rooms[r].tiles().into_iter().find(|t| distance(*t, at) == d && g.map.tile(t.0, t.1) == Tile::Floor).unwrap()
    };
    let near = g.add_test_enemy(Species::Rat, free(&g, 1));
    let far = g.add_test_enemy(Species::Goblin, free(&g, 2));
    for _ in 0..12 {
        g.player_act(Action::Wait);
    }
    assert!(g.floor_gear.iter().all(|(_, p)| p.id != piece), "taken");
    let has = |id: u32| {
        g.actor(id).is_some_and(|a| {
            a.mind.pack.iter().any(|p| p.id == piece)
                || a.body.grips.iter().any(|h| h.gear.id == piece)
                || a.body.parts.iter().any(|p| p.worn().any(|w| w.id == piece))
        })
    };
    assert!(has(far) && !has(near), "a rat has no hands");
}

#[test]
fn the_player_may_take_a_forged_piece_first() {
    let (mut g, piece, at) = with_a_piece(2);
    g.actors[0].pos = at;
    wait(&mut g, 1);
    assert_eq!(g.rules.trial.floor.forged, [piece]);
    g.floor_gear.retain(|(_, p)| p.id != piece);
    wait(&mut g, 1);
    assert!(g.rules.trial.floor.forged.is_empty());
}

// ---- Set Shop ----

#[test]
fn every_room_changes_and_everything_stays_in_reach() {
    par_seeds(0..24, |seed| {
        let mut g = alone_on(TrialFloor::SetShop, seed);
        for round in 0..6 {
            let what = format!("seed {seed} round {round}");
            let before = g.rules.trial.floor.scenes.clone();
            assert_eq!(before.len(), g.rooms.len(), "{what}");
            wait(&mut g, SCENE_TURNS);
            let after = &g.rules.trial.floor.scenes;
            assert!(before.iter().zip(after).all(|(b, a)| a != b || *a == Scene::Bare), "{what}");
            assert!(after.iter().filter(|s| **s != Scene::Bare).count() * 2 > after.len(), "{what}");
            let moves = Moves::ON_FOOT.wary();
            let steps = walk_distances_by(&g.map, moves, g.arrival);
            for t in g.rooms.iter().flat_map(|r| r.tiles()).filter(|t| g.map.holds(*t, moves)) {
                assert!(steps[g.map.index(t).unwrap()].is_some(), "{what}: {t:?}");
            }
            let lying = g.floor_gear.iter().map(|x| x.0).chain(g.floor_consumables.iter().map(|x| x.0));
            assert!(lying.into_iter().all(|t| g.map.is_walkable(t.0, t.1)), "{what}: out of reach");
        }
    });
}

#[test]
fn no_scene_changes_the_tile_under_anyone() {
    for seed in 0..10 {
        let mut g = alone_on(TrialFloor::SetShop, seed);
        let deep = g.map.tiles_of(Tile::Deep).into_iter().chain(g.map.tiles_of(Tile::Plants)).next();
        let Some(at) = deep else { continue };
        g.actors[0].pos = at;
        let tile = g.map.tile(at.0, at.1);
        wait(&mut g, SCENE_TURNS);
        assert_eq!((g.player().pos, g.map.tile(at.0, at.1)), (at, tile), "seed {seed}");
    }
}

#[test]
fn the_log_warns_of_a_change_and_the_changer_can_be_stopped() {
    let mut g = alone_on(TrialFloor::SetShop, 1);
    wait(&mut g, SCENE_TURNS - SCENE_WARNING - 1);
    assert!(!logged(&g, "Ropes creak"));
    wait(&mut g, 1);
    assert!(logged(&g, "Ropes creak") && !logged(&g, "The scenes change"));
    wait(&mut g, SCENE_WARNING);
    assert!(logged(&g, "The scenes change"));
    let scenes = g.rules.trial.floor.scenes.clone();
    stop_machines_unseen(&mut g);
    wait(&mut g, 2 * SCENE_TURNS);
    assert_eq!(g.rules.trial.floor.scenes, scenes);
}

// ---- Power Plant ----

/// A tile the lightning hits at the end of the turn after next, and the game
/// that turn.
fn before_the_bolt(seed: u64) -> (Game, (i32, i32)) {
    let mut g = alone_on(TrialFloor::PowerPlant, seed);
    g.floor_turns = BOLT_EVERY - 2;
    let at = g.next_bolts()[0];
    g.actors[0].pos = at;
    g.update_fov();
    (g, at)
}

#[test]
fn lightning_is_marked_a_turn_ahead_and_always_a_step_wide() {
    let (mut g, at) = before_the_bolt(1);
    let health = |g: &Game| g.player().body.parts.iter().map(|p| p.hp).sum::<i32>();
    let before = health(&g);
    assert!(g.trial_marks().is_empty());
    wait(&mut g, 1);
    assert!(g.trial_marks().contains(&at) && health(&g) >= before);
    wait(&mut g, 1);
    assert!(health(&g) < before && logged(&g, "The lightning hits") && g.trial_marks().is_empty());
    par_seeds(0..20, |seed| {
        let mut g = alone_on(TrialFloor::PowerPlant, seed);
        let mut any = false;
        for beat in 0..2 {
            g.floor_turns = BOLT_EVERY * beat;
            let hit = g.next_bolts();
            any |= !hit.is_empty();
            for t in &hit {
                let off = |d: &(i32, i32)| {
                    let n = (t.0 + d.0, t.1 + d.1);
                    g.map.is_walkable(n.0, n.1) && !hit.contains(&n)
                };
                assert!(crate::game::DIRECTIONS.iter().any(off), "seed {seed}: {t:?}");
            }
        }
        assert!(any, "seed {seed}");
    });
}

#[test]
fn each_generator_ends_the_lightning_and_the_light_of_its_own_rooms() {
    for seed in 0..6 {
        let mut g = alone_on(TrialFloor::PowerPlant, seed);
        let all = machines(&g);
        assert_eq!(all.len(), 3, "seed {seed}");
        let feeds = g.rules.trial.floor.feeds.clone();
        assert_eq!(feeds.len(), g.rooms.len());
        for m in &all {
            assert!(feeds.contains(m), "seed {seed}: one feeds nothing");
        }
        let lit = (0..feeds.len()).find(|r| feeds[*r] != all[0]).unwrap();
        let dark = (0..feeds.len()).find(|r| feeds[*r] == all[0]).unwrap();
        let sight = |g: &mut Game, room: usize| {
            g.actors[0].pos = g.rooms[room].tiles()[0];
            g.actor_vision(g.player())
        };
        let before = (sight(&mut g, lit), sight(&mut g, dark));
        g.map.set(all[0].0, all[0].1, Tile::StoppedMachine);
        assert!(g.running_machine().is_some() && !g.stairs_open(), "seed {seed}: two still run");
        assert_eq!(sight(&mut g, lit), before.0);
        assert_eq!(sight(&mut g, dark), (before.1 - OUTAGE_DARK).max(1));
        for beat in 0..2 {
            g.floor_turns = BOLT_EVERY * beat;
            let hit = g.next_bolts();
            assert!(hit.iter().all(|t| g.room_at(*t).is_none_or(|r| feeds[r] != all[0])), "seed {seed}");
        }
    }
}

/// Guardian Works, where the player can see the guardian from the press.
fn at_the_press(seed: u64) -> (Game, u32) {
    let mut g = on(TrialFloor::GuardianWorks, seed);
    let id = g.rules.trial.floor.unfinished.expect("a guardian on the line").id;
    g.actors.retain(|a| a.is_player() || a.id == id);
    // It stays where it is, and both live as long as the test needs.
    let at = index(&g, id);
    tough(&mut g, at);
    g.actors[at].energy = -1_000_000;
    let post = g.actors[at].pos;
    let room = g.room_at(post).unwrap();
    let mut near: Vec<(i32, i32)> = plain_tiles(&g, room).into_iter().filter(|t| distance(*t, post) >= 4).collect();
    near.sort_by_key(|t| distance(*t, post));
    g.actors[0].pos = near[0];
    g.update_fov();
    assert!(g.sees(0, post), "seed {seed}");
    (g, id)
}

fn parts_of(g: &Game, id: u32) -> usize {
    g.actors[index(g, id)].body.parts.len()
}

#[test]
fn the_seal_press_adds_parts_until_it_is_stopped() {
    let (mut g, id) = at_the_press(2);
    let first = parts_of(&g, id);
    for _ in 0..PART_EVERY * (PARTS_MOST + 3) {
        g.press_tick();
    }
    assert_eq!(parts_of(&g, id), first + PARTS_MOST as usize, "it stops at the most");
    let body = &g.actors[index(&g, id)].body;
    assert!(body.parts[first..].iter().all(|p| p.acceptance == 1.0 && p.hp == p.max_hp()));

    let (mut g, id) = at_the_press(2);
    stop_machines_unseen(&mut g);
    for _ in 0..PART_EVERY * 3 {
        g.press_tick();
    }
    assert_eq!(parts_of(&g, id), first);
}

#[test]
fn the_guardian_gains_nothing_before_the_player_sees_it() {
    let (mut g, id) = at_the_press(3);
    let first = parts_of(&g, id);
    g.actors[0].pos = g.arrival;
    g.update_fov();
    for _ in 0..PART_EVERY * 3 {
        g.press_tick();
    }
    assert_eq!(parts_of(&g, id), first);
}

#[test]
fn the_unfinished_guardian_has_to_die_too() {
    let (mut g, id) = at_the_press(4);
    g.actors[0].pos = g.stairs.unwrap();
    stop_machines_unseen(&mut g);
    assert!(g.running_machine().is_none() && !g.stairs_open());
    assert_eq!(g.stairs_state(), Some(StairsState::Guardian));
    assert!(!g.player_act(Action::Descend));
    assert!(logged(&g, "until the unfinished guardian is dead"));
    g.actors.retain(|a| a.id != id);
    g.press_tick();
    assert!(g.stairs_open() && logged(&g, "guardian is dead. The stairs are open."));
}

#[test]
fn rooms_fill_as_the_player_comes_in_until_the_engine_stops() {
    let mut g = on(TrialFloor::OddsRoom, 5);
    let settled = g.rules.trial.floor.settled.clone();
    let fresh: Vec<usize> = (0..g.rooms.len()).filter(|r| !settled.contains(r)).collect();
    assert!(fresh.len() >= 2 && settled.len() >= 2);
    let count =
        |g: &Game, room: usize| g.actors.iter().filter(|a| !a.is_player() && g.room_at(a.pos) == Some(room)).count();
    let step_in = |g: &mut Game, room: usize| {
        g.actors.truncate(1);
        g.actors[0].pos = plain_tiles(g, room)[0];
        g.update_fov();
        g.odds_tick();
    };
    step_in(&mut g, fresh[0]);
    assert!(count(&g, fresh[0]) > 0 && logged(&g, "The room fills."));
    let me = g.actors[0].pos;
    assert!(g.actors[1..].iter().all(|a| distance(a.pos, me) >= 4));
    // Once each.
    step_in(&mut g, fresh[0]);
    assert_eq!(count(&g, fresh[0]), 0);
    step_in(&mut g, settled[0]);
    assert_eq!(count(&g, settled[0]), 0);
    stop_machines_unseen(&mut g);
    step_in(&mut g, fresh[1]);
    assert_eq!(count(&g, fresh[1]), 0);
}

#[test]
fn the_odds_follow_the_players_health_between_bounds() {
    assert_eq!(odds_at(1.0), ODDS.1);
    assert_eq!(odds_at(0.05), ODDS.0);
    assert!(odds_at(0.5) > ODDS.0 && odds_at(0.5) < odds_at(0.8));
}

/// The Gallery with the player alone before a camera that sees them.
fn before_a_camera(seed: u64) -> Game {
    let mut g = alone_on(TrialFloor::Gallery, seed);
    let cameras = g.map.tiles_of(Tile::Camera);
    let spot = cameras.iter().find_map(|c| {
        let near = |t: &(i32, i32)| distance(*t, *c) <= CAMERA_SIGHT && g.map.line_of_sight(*t, *c);
        (0..g.rooms.len()).flat_map(|r| plain_tiles(&g, r)).find(near)
    });
    g.actors[0].pos = spot.expect("every camera looks into a room");
    g.update_fov();
    g
}

fn guards(g: &Game) -> usize {
    g.actors.iter().filter(|a| a.name() == "camera guard").count()
}

#[test]
fn a_camera_calls_one_guard_and_then_rests() {
    let mut g = before_a_camera(1);
    g.cameras_tick();
    let first = guards(&g);
    assert!(first == 1 && logged(&g, "a guard is told"));
    assert!(g.actors.iter().any(|a| a.name() == "camera guard" && a.rules.alarmed > 0));
    // Another camera may see them as well, but not the same one again.
    let cameras = g.map.tiles_of(Tile::Camera).len();
    for _ in 0..10 {
        g.cameras_tick();
    }
    assert!(guards(&g) <= cameras);
    let before = guards(&g);
    g.actors.truncate(1);
    g.floor_turns += CAMERA_REST;
    g.cameras_tick();
    assert_eq!(guards(&g), 1, "it looks again after a rest (there were {before})");
}

#[test]
fn cameras_see_nothing_once_the_desk_is_stopped() {
    let mut g = before_a_camera(1);
    stop_machines_unseen(&mut g);
    g.cameras_tick();
    assert_eq!(guards(&g), 0);
}

#[test]
fn those_who_watch_run_and_leave_nothing_alien_behind() {
    let mut g = (0..20)
        .map(|seed| on(TrialFloor::Gallery, seed))
        .find(|g| g.actors.iter().any(|a| a.rules.watcher))
        .expect("somebody watches");
    let at = g.actors.iter().position(|a| a.rules.watcher).unwrap();
    let id = g.actors[at].id;
    g.actors.retain(|a| a.is_player() || a.id == id);
    assert_eq!(g.actors[1].name(), "bored watcher");
    let home = g.actors[1].pos;
    let room = g.room_at(home).unwrap();
    g.actors[0].pos =
        plain_tiles(&g, room).into_iter().find(|t| distance(*t, home) == 2 && g.map.line_of_sight(*t, home)).unwrap();
    g.update_fov();
    let away = |g: &Game| g.actor(id).map_or(99, |a| distance(a.pos, g.player().pos));
    wait(&mut g, 4);
    assert!(away(&g) > 2, "it runs");
    let i = index(&g, id);
    g.actors[i].energy = -1_000_000;
    for p in g.actors[i].body.parts.iter_mut() {
        p.hp = 1;
    }
    let at = g.actors[i].pos;
    g.floor_gear.clear();
    let side = crate::game::DIRECTIONS.into_iter().find(|d| g.map.is_walkable(at.0 - d.0, at.1 - d.1)).unwrap();
    for _ in 0..200 {
        if g.actor(id).is_some() {
            g.actors[0].pos = (at.0 - side.0, at.1 - side.1);
            g.player_act(Action::Move(side.0, side.1));
        }
    }
    assert!(g.actor(id).is_none(), "{:?}", g.log.last());
    assert!(g.items_at(at).iter().all(|p| !p.is_alien()) && g.floor_gear.is_empty());
}
