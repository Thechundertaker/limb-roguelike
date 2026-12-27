//! The two alien fights (`game::alien_fights`): what brings them on, where
//! the stairs lead, the fight and what winning it gives, the cameras and what
//! the aliens say.

use crate::body::{Category, Part, PartId};
use crate::creatures::alien_builder::{aliens_of_run, fit_alien_parts};
use crate::creatures::alien_parts::{BULB_SKULL, PHASE_LEG};
use crate::game::alien_fights::Stop;
use crate::game::boss_floor::is_boss_floor;
use crate::game::{Action, Follower, Game, RunState, Species, Way, PLAYER_ID};
use crate::map::Tile;
use crate::rng::Rng;
use crate::save::{decode, encode};
use crate::status::StatusKind;
use crate::test_util::{give, graft, index, logged, par_seeds, spawn, sturdy_player};
use crate::theme::Theme;

const TURNED: &str = "Something far away turns to look at you.";

/// Graft `n` more alien parts onto the player and let a turn pass.
pub(super) fn wear(g: &mut Game, n: usize) -> Vec<PartId> {
    let mut ids = std::mem::take(g.ids());
    let fitted = fit_alien_parts(&mut g.actors[0].body, n, &mut ids, &mut Rng::new(g.seed + n as u64));
    *g.ids() = ids;
    assert_eq!(fitted.len(), n);
    g.player_act(Action::Wait);
    fitted
}

/// Stand on the floor's stairs with nobody else about.
pub(super) fn to_open_stairs(g: &mut Game) {
    g.actors.truncate(1);
    g.rules.rl3.risers.clear();
    g.boss = None;
    g.actors[0].pos = g.stairs.expect("stairs");
    g.update_fov();
}

/// A run on floor `depth` on open stairs, with `parts` alien parts on.
fn ready(seed: u64, depth: u32, parts: usize) -> Game {
    let mut g = Game::new(seed);
    g.enter_floor(depth);
    sturdy_player(&mut g);
    to_open_stairs(&mut g);
    wear(&mut g, parts);
    to_open_stairs(&mut g);
    g
}

/// At a stop, with the fight still to come.
pub(super) fn at(stop: Stop, seed: u64) -> Game {
    let mut g = ready(seed, 6, stop.parts_needed());
    g.alien_fights.been_to[0] = stop == Stop::Freedom;
    assert!(g.player_act(Action::Descend), "{:?}", g.log.last());
    assert_eq!(g.theme, stop.theme());
    g
}

pub(super) fn aliens(g: &Game) -> Vec<u32> {
    g.alien_fights.now.as_ref().expect("at a stop").aliens.clone()
}

/// Give the player a tier 4 mind: an alien head on their trunk.
pub(super) fn wise(g: &mut Game) {
    // Some starting bodies have no torso.
    let trunk = |p: &&Part| matches!(p.category(), Category::Structural | Category::Head);
    let on = g.player().body.parts.iter().find(trunk).map(|p| p.id);
    graft(g, 0, &BULB_SKULL, on);
    g.read_alien_parts();
    assert!(reads_alien(g));
}

/// Kill every alien, and let the turn that notices pass.
pub(super) fn win(g: &mut Game) {
    for id in aliens(g) {
        g.test_kill(id, "you");
    }
    g.player_act(Action::Wait);
}

// ---- What brings them on ----

fn reads_alien(g: &Game) -> bool {
    g.player().body.intelligence_tier() >= 4
}

#[test]
fn the_second_and_the_fifth_part_turn_a_head_far_away() {
    let mut g = ready(1, 4, 0);
    let told = |g: &Game| g.log.iter().filter(|l| *l == TURNED).count();
    let mut seen = Vec::new();
    for _ in 0..7 {
        wear(&mut g, 1);
        seen.push(told(&g));
    }
    assert_eq!(seen, [0, 1, 1, 1, 2, 2, 2]);
}

#[test]
fn the_third_part_brings_the_proof_and_the_sixth_freedom() {
    for (worn, been, next) in [
        (2, [false, false], None),
        (3, [false, false], Some(Stop::TheProof)),
        // The proof comes first, however many there are.
        (7, [false, false], Some(Stop::TheProof)),
        (5, [true, false], None),
        (6, [true, false], Some(Stop::Freedom)),
        (12, [true, true], None),
    ] {
        let mut g = ready(2, 6, worn);
        g.alien_fights.been_to = been;
        assert_eq!(g.next_stop(), next, "{worn} parts, {been:?}");
        assert_eq!(g.ways_below().is_none(), next.is_some());
    }
}

#[test]
fn a_part_that_comes_off_does_not_call_them_off() {
    let mut g = ready(3, 6, 3);
    g.actors[0].body.parts.retain(|p| !p.is_alien());
    g.player_act(Action::Wait);
    assert_eq!(g.next_stop(), Some(Stop::TheProof));
}

#[test]
fn a_carried_part_does_not_count() {
    let mut g = ready(3, 6, 2);
    let id = g.ids().next();
    g.inventory.push(Part::new(id, &PHASE_LEG, PHASE_LEG.natural));
    g.player_act(Action::Wait);
    assert_eq!((g.alien_fights.most_parts, g.next_stop()), (2, None));
}

// ---- Between two floors ----

#[test]
fn a_stop_is_the_only_way_down_and_has_no_number() {
    let mut g = ready(4, 6, 3);
    let taken = g.themes_taken.clone();
    assert!(!g.player_act(Action::DescendTo(Way::Floor(Theme::Caves))));
    assert!(logged(&g, "These stairs don't lead there."));
    assert!(g.player_act(Action::DescendTo(Way::Stop(Stop::TheProof))));
    assert_eq!((g.depth, g.theme, g.themes_taken.clone()), (6, Theme::TheProof, taken));
    win(&mut g);
    to_open_stairs(&mut g);
    assert!(g.player_act(Action::Descend));
    assert_eq!(g.depth, 7);
    assert!(g.alien_fights.now.is_none());
}

#[test]
fn a_stop_that_is_not_due_is_refused() {
    let mut g = ready(4, 6, 2);
    assert!(!g.player_act(Action::DescendTo(Way::Stop(Stop::TheProof))));
    assert_eq!((g.depth, g.theme), (6, g.themes_taken.last().expect("floor 6").1));
}

#[test]
fn the_same_two_ways_are_on_offer_before_and_after_a_stop() {
    for seed in 0..30 {
        for depth in [4, 6, 7] {
            let mut g = ready(seed, depth, 0);
            let before = g.ways_below();
            assert!(before.is_some());
            wear(&mut g, 3);
            to_open_stairs(&mut g);
            assert!(g.player_act(Action::Descend));
            win(&mut g);
            assert_eq!(g.ways_below(), before, "seed {seed} floor {depth}");
        }
    }
}

#[test]
fn a_boss_floor_is_never_skipped() {
    let mut g = ready(5, 4, 3);
    g.player_act(Action::Descend);
    win(&mut g);
    to_open_stairs(&mut g);
    assert!(g.player_act(Action::DescendTo(Way::Boss(1))));
    assert!(is_boss_floor(g.depth) && g.boss.is_some());
}

#[test]
fn two_stops_never_come_in_a_row() {
    let mut g = ready(6, 6, 6);
    g.player_act(Action::Descend);
    assert_eq!(g.theme, Theme::TheProof);
    win(&mut g);
    assert_eq!(g.next_stop(), None);
    to_open_stairs(&mut g);
    g.player_act(Action::Descend);
    assert_eq!((g.depth, g.next_stop()), (7, Some(Stop::Freedom)));
}

#[test]
fn a_meal_lasts_through_a_stop() {
    let mut g = ready(7, 6, 3);
    g.fed = 2;
    g.player_act(Action::Descend);
    assert_eq!(g.fed, 2);
    win(&mut g);
    to_open_stairs(&mut g);
    g.player_act(Action::Descend);
    assert_eq!((g.depth, g.fed), (7, 2));
}

#[test]
fn followers_wait_and_allies_next_to_you_come_along() {
    let mut g = ready(8, 6, 3);
    let near = g.map.index(g.player().pos).map(|_| g.player().pos).expect("on the map");
    let beside = (-1..=1)
        .flat_map(|y| (-1..=1).map(move |x| (near.0 + x, near.1 + y)))
        .find(|t| *t != near && g.map.is_walkable(t.0, t.1))
        .expect("floor by the stairs");
    let i = spawn(&mut g, Species::SmallDog, beside);
    g.actors[i].rules.b2.parent = Some(PLAYER_ID);
    let ally = g.actors[i].id;
    assert!(g.actors[i].allied());
    let i = spawn(&mut g, Species::Wolf, beside);
    let actor = g.actors.remove(i);
    let follower = actor.id;
    g.followers.push(Follower { actor, turns: 1 });
    g.player_act(Action::Descend);
    assert!(g.actor(ally).is_some());
    let left = g.followers[0].turns;
    g.left_arrival = true;
    g.player_act(Action::Wait);
    assert!(g.actor(follower).is_none() && g.followers[0].turns == left);
}

// ---- The fight ----

#[test]
fn the_right_aliens_wait_there_and_nothing_else() {
    par_seeds(0..24, |seed| {
        for stop in [Stop::TheProof, Stop::Freedom] {
            let g = at(stop, seed);
            let names: Vec<_> = g.actors[1..].iter().filter_map(|a| a.rules.alien.own_name).collect();
            let of_run: Vec<_> = aliens_of_run(seed).into_iter().map(|a| a.name).collect();
            assert_eq!(names, of_run[stop.aliens()]);
            assert_eq!(g.actors.len(), 1 + stop.aliens().len());
            assert_eq!((g.stairs, g.stairs_open(), g.seals()), (None, false, 0));
            assert!(g.special.is_empty() && g.floor.is_empty() && g.floor_gear.is_empty());
            assert!(g.map.tiles_of(Tile::Stairs).is_empty());
        }
    });
}

#[test]
fn aliens_come_for_the_player_from_across_the_room() {
    let mut g = at(Stop::TheProof, 9);
    g.actors[0].body.parts.iter_mut().for_each(|p| p.hp = p.max_hp());
    let id = aliens(&g)[0];
    let far = |g: &Game| crate::map::distance(g.actors[index(g, id)].pos, g.player().pos);
    let start = far(&g);
    for _ in 0..8 {
        g.player_act(Action::Wait);
    }
    assert!(g.state != RunState::Playing || far(&g) < start);
}

#[test]
fn nothing_opens_until_all_of_them_are_dead() {
    let mut g = at(Stop::Freedom, 10);
    let all = aliens(&g);
    for id in &all[..2] {
        g.test_kill(*id, "you");
    }
    g.player_act(Action::Wait);
    assert_eq!((g.stairs, aliens(&g)), (None, vec![all[2]]));
    win(&mut g);
    // They have a question first (`ending_tests`).
    assert!(g.player_act(Action::AnswerAliens { accept: false }));
    let stairs = g.stairs.expect("a way out");
    assert!(g.stairs_open() && g.map.tile(stairs.0, stairs.1) == Tile::Stairs);
}

#[test]
fn winning_makes_you_whole_and_gives_no_alien_parts() {
    par_seeds(0..24, |seed| {
        let mut g = at(Stop::TheProof, seed);
        for p in &mut g.actors[0].body.parts {
            p.hp = (p.max_hp() / 3).max(1);
        }
        give(&mut g, 0, StatusKind::Poison, 1, 50);
        give(&mut g, 0, StatusKind::StaticCharge, 1, 50);
        win(&mut g);
        let me = g.player();
        assert!(me.body.parts.iter().all(|p| p.hp == p.max_hp() && !p.disabled), "seed {seed}");
        assert!(!me.status.has(StatusKind::Poison) && me.status.has(StatusKind::StaticCharge));
        assert!(!g.floor.iter().any(|(_, p)| p.is_alien()));
        assert!(!g.floor_gear.is_empty(), "what they wore stays");
    });
}

#[test]
fn what_an_alien_shed_dies_with_the_last_of_them() {
    let mut g = at(Stop::TheProof, 11);
    let parent = index(&g, aliens(&g)[0]);
    let beside = g.alien_fights.now.as_ref().map(|_| g.rooms[0].center()).expect("a middle");
    g.test_add_young(parent, Species::SmallDog, beside);
    assert_eq!(g.actors.len(), 4);
    win(&mut g);
    assert_eq!(g.actors.len(), 1);
}

#[test]
fn a_fight_goes_on_after_a_save() {
    let mut g = at(Stop::TheProof, 12);
    g.player_act(Action::Wait);
    let mut back = decode(&encode(&g).expect("saves")).expect("loads");
    assert_eq!(aliens(&back), aliens(&g));
    win(&mut back);
    assert!(back.stairs_open() && back.stairs.is_some());
    // And once it is won.
    assert!(decode(&encode(&back).expect("saves")).expect("loads").stairs.is_some());
}

// ---- What they say ----

/// The step from a floor tile into a camera, standing on it.
pub(super) fn by_a_camera(g: &mut Game) -> ((i32, i32), (i32, i32)) {
    let camera = g.map.tiles_of(Tile::Camera)[0];
    let down = if camera.1 < g.rooms[0].y { 1 } else { -1 };
    g.actors[0].pos = (camera.0, camera.1 + down);
    (camera, (0, -down))
}

#[test]
fn only_a_tier_four_mind_understands_the_cameras() {
    let mut g = at(Stop::TheProof, 13);
    win(&mut g);
    let (camera, (dx, dy)) = by_a_camera(&mut g);
    let line = format!("\"Subject {}. Still standing. Adjust the odds.\"", crate::subject_code::code(g.seed));
    assert!(!reads_alien(&g) && !g.crossing_note(camera).expect("a line").contains("Subject"));
    wise(&mut g);
    assert_eq!(g.crossing_note(camera), Some(line.clone()));
    let turns = g.player_turns;
    g.player_act(Action::Move(dx, dy));
    assert_eq!(g.log.last().map(String::as_str), Some(&*format!("Camera: {line}")));
    assert_eq!(g.player_turns, turns, "looking is free");
}

#[test]
fn every_camera_says_something_else() {
    let mut g = at(Stop::TheProof, 14);
    wise(&mut g);
    let mut lines: Vec<String> = g.map.tiles_of(Tile::Camera).into_iter().filter_map(|t| g.crossing_note(t)).collect();
    lines.sort();
    lines.dedup();
    assert_eq!(lines.len(), 5);
}

/// What an alien says names the part that is struck at next.
#[test]
fn a_mind_that_reads_them_hears_which_part_is_next() {
    let heard = par_seeds(0..24, |seed| {
        let mut g = at(Stop::TheProof, seed);
        wise(&mut g);
        let mut honest = 0;
        for _ in 0..40 {
            let from = g.log.len();
            g.player_act(Action::Wait);
            let new = &g.log[from.min(g.log.len())..];
            for (before, line) in new.iter().zip(new.iter().skip(1)) {
                let Some(part) = line.split("says: \"Watch the ").nth(1).and_then(|l| l.split(". It").next()) else {
                    continue;
                };
                assert!(before.contains(part) || before.contains("takes aim at your head"), "{before} / {line}");
                honest += 1;
            }
        }
        honest
    });
    assert!(heard.iter().sum::<usize>() > 5, "{heard:?}");
}

#[test]
fn whoever_cannot_read_them_hears_gibberish() {
    let spoke = par_seeds(0..12, |seed| {
        let mut g = at(Stop::TheProof, seed);
        for _ in 0..30 {
            if reads_alien(&g) {
                return false;
            }
            g.player_act(Action::Wait);
        }
        assert!(!g.log.iter().any(|l| l.contains("Watch the") || l.contains("There. Ours")));
        g.log.iter().any(|l| l.contains("says: \""))
    });
    assert!(spoke.into_iter().any(|s| s));
}

/// Found by the bug hunt: an alien that healed itself fought on without the
/// limb it had just mended for another turn.
#[test]
fn a_knocked_out_alien_limb_works_again_the_turn_it_heals() {
    let mut g = at(Stop::TheProof, 8);
    let id = aliens(&g)[0];
    let i = index(&g, id);
    let limb = g.actors[i].body.parts.iter().find(|p| p.is_alien() && p.category() == Category::Limb);
    let limb = limb.expect("a limb").id;
    let set = |g: &mut Game, hp| g.actors[i].body.part_mut(limb).expect("there").hp = hp;
    set(&mut g, 0);
    g.note_limbs(i);
    assert!(!g.actors[i].body.part(limb).expect("there").works());
    set(&mut g, 2);
    g.end_turn_effects(id);
    assert!(g.actors[i].body.part(limb).expect("there").works());
}
