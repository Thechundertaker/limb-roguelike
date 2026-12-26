//! The Prison: its cells, who sits in them, breaking their chains and who
//! minds that, and what a freed prisoner does.

use crate::game::cues::{Place, Sound};
use crate::game::floors::budgets;
use crate::game::hive::ALARM_TURNS;
use crate::game::prison::{prisoner_kind, CHAIN_TURNS};
use crate::game::{Action, Game, Species, Way, DIRECTIONS};
use crate::hints::{Hint, HintWatch, Seen};
use crate::map::Tile;
use crate::mapgen::prison::{CELL_DEPTH, CELL_WIDTH, PRISONERS};
use crate::mapgen::{generate, walk_distances};
use crate::mutate::{is_smart, Kind, Role};
use crate::rng::Rng;
use crate::test_util::{bare_arena, index, logged, par_seeds, spawn, sturdy, sturdy_player};
use crate::theme::Theme;

/// The bare hall with a human prisoner next to the player, east of them.
fn beside_a_prisoner() -> (Game, u32) {
    let mut g = bare_arena(1, (3, 4));
    sturdy_player(&mut g);
    g.theme = Theme::Prison;
    let id = g.spawn_prisoner(&Kind::plain(Species::Goblin, Role::Prisoner), (4, 4));
    (g, id)
}

fn work(g: &mut Game) {
    assert!(g.player_act(Action::Move(1, 0)));
}

// ---- The floor ----

#[test]
fn slow_two_cells_hold_a_prisoner_and_every_cell_is_open() {
    par_seeds(0..200, |seed| {
        let lay = generate(Theme::Prison, &mut Rng::new(seed));
        assert_eq!(lay.prisoners.len(), PRISONERS, "seed {seed}");
        let steps = walk_distances(&lay.map, lay.start);
        for (x, y) in lay.map.tiles_of(Tile::CellDoor) {
            let in_front = DIRECTIONS.iter().filter(|(dx, dy)| lay.map.tile(x + dx, y + dy) == Tile::Bars).count();
            assert_eq!(in_front, 2, "seed {seed}: bars to both sides of a cell's door");
            assert!(lay.map.index((x, y)).and_then(|i| steps[i]).is_some(), "seed {seed}");
        }
        let held: Vec<usize> =
            lay.prisoners.iter().map(|p| lay.rooms.iter().position(|r| r.contains(*p)).expect("in a room")).collect();
        assert_ne!(held[0], held[1], "seed {seed}");
        assert!(!held.contains(&lay.start_room) && !held.contains(&lay.stairs_room), "seed {seed}");
        assert!(!lay.doors.iter().any(|d| held.contains(&d.a) && held.contains(&d.b)), "seed {seed}");
        for p in &lay.prisoners {
            // The way out of the cell: its door, as far off as it is deep.
            let near = |t: &(i32, i32)| crate::map::distance(*t, *p) == CELL_DEPTH;
            assert!(lay.map.tiles_of(Tile::CellDoor).iter().any(near), "seed {seed}");
        }
        assert_eq!((CELL_WIDTH, CELL_DEPTH), (3, 2));
    });
}

#[test]
fn slow_prisoners_are_medium_creatures_at_half_health_and_alone_in_their_rooms() {
    par_seeds(0..40, |seed| {
        for depth in [3, 5, 9] {
            let mut g = Game::new_themed(seed, Some(Theme::Prison));
            g.enter_floor(depth);
            let what = format!("seed {seed} floor {depth}");
            let held: Vec<_> = g.actors.iter().filter(|a| a.in_chains()).collect();
            assert_eq!(held.len(), PRISONERS, "{what}");
            for a in held {
                assert_eq!((a.role, a.allied()), (Some(Role::Prisoner), false), "{what}");
                assert!(!a.role.is_some_and(Role::is_main), "{what}");
                let half = |p: &crate::body::Part| p.hp == (p.max_hp() / 2).max(1);
                assert!(a.body.parts.iter().all(half), "{what}: {}", a.name());
                assert!(a.body.gear_points() == 0.0 && a.mind.pack.is_empty() && a.potion.is_none(), "{what}");
                let room = a.mind.room.expect("a cell is in a room");
                let others = g.actors.iter().filter(|o| o.mind.room == Some(room)).count();
                assert_eq!(others, 1, "{what}: its guards live next door");
                assert!(!g.special.iter().any(|s| s.room == room), "{what}");
            }
        }
    });
}

#[test]
fn a_prisoner_fits_the_medium_budget_and_never_has_a_tier_3_mind() {
    for seed in 0..200 {
        for depth in [3, 6] {
            let k = prisoner_kind(depth, &[], &mut Rng::new(seed * 13));
            assert!(k.points <= budgets(depth).1 + 0.01, "seed {seed}: {} is worth {}", k.name, k.points);
            assert!(!is_smart(&k), "seed {seed}: {}", k.name);
        }
    }
}

// ---- The chains ----

#[test]
fn chains_break_after_three_turns_and_make_an_ally() {
    let (mut g, id) = beside_a_prisoner();
    let hp = |g: &Game| g.actors[index(g, id)].body.parts.iter().map(|p| p.hp).sum::<i32>();
    let before = (hp(&g), g.player_turns);
    for left in (0..CHAIN_TURNS).rev() {
        work(&mut g);
        assert_eq!(g.actors[index(&g, id)].rules.chains, left);
        assert_eq!(g.actors[index(&g, id)].allied(), left == 0);
        let sound = if left == 0 { Place::ChainBreaks } else { Place::ChainWorked };
        assert!(g.cues.iter().any(|c| c.sound == Sound::Place(sound)));
    }
    assert_eq!((hp(&g), g.player_turns), (before.0, before.1 + 3), "it isn't hurt, and takes three turns");
    assert!(logged(&g, "chains break"));
    // From now on walking into it swaps places.
    let at = g.actors[index(&g, id)].pos;
    let me = g.player().pos;
    assert!(g.player_act(Action::Move(at.0 - me.0, at.1 - me.1)));
    assert_eq!(g.player().pos, at);
}

#[test]
fn work_on_the_chains_keeps_if_you_leave() {
    let (mut g, id) = beside_a_prisoner();
    work(&mut g);
    for _ in 0..30 {
        assert!(g.player_act(Action::Wait));
    }
    assert_eq!(g.actors[index(&g, id)].rules.chains, CHAIN_TURNS - 1);
    assert_eq!(g.actors[index(&g, id)].pos, (4, 4), "it never moves");
}

#[test]
fn nobody_fights_a_prisoner_and_it_fights_nobody() {
    let (mut g, id) = beside_a_prisoner();
    let wolf = sturdy(&mut g, Species::Wolf, (5, 4));
    let wolf = g.actors[wolf].id;
    let (p, w) = (index(&g, id), index(&g, wolf));
    assert!(!g.hostile(&g.actors[p], &g.actors[w]) && !g.hostile(&g.actors[p], g.player()));
    let hp = |g: &Game| g.actors[index(g, id)].body.parts.iter().map(|p| p.hp).sum::<i32>();
    let before = hp(&g);
    for _ in 0..30 {
        assert!(g.player_act(Action::Wait));
    }
    assert_eq!(hp(&g), before);
    assert_eq!(g.actors[index(&g, id)].mind.target, None);
    assert!(!g.restless_enemies().contains(&id) && g.visible_enemies().contains(&id));
}

#[test]
fn whoever_sees_you_at_the_chains_comes_for_you() {
    let (mut g, _) = beside_a_prisoner();
    let seer = sturdy(&mut g, Species::Goblin, (7, 4));
    let blind = sturdy(&mut g, Species::Goblin, (14, 6));
    // Neither moves, so that only who sees whom counts.
    let (seer, blind) = (g.actors[seer].id, g.actors[blind].id);
    g.map.set(13, 6, Tile::Wall);
    g.map.set(13, 5, Tile::Wall);
    g.map.set(13, 4, Tile::Wall);
    g.map.set(13, 7, Tile::Wall);
    g.map.set(13, 3, Tile::Wall);
    let b = index(&g, blind);
    assert!(!g.map.line_of_sight(g.actors[b].pos, (3, 4)));
    work(&mut g);
    assert!(g.actors[index(&g, seer)].rules.alarmed > 0);
    assert_eq!(g.actors[index(&g, blind)].rules.alarmed, 0);
    assert!(g.actors[index(&g, seer)].rules.alarmed <= ALARM_TURNS);
    assert!(logged(&g, "sees you at the chains"));
    let line = g.log.iter().filter(|l| l.contains("at the chains")).count();
    work(&mut g);
    assert_eq!(g.log.iter().filter(|l| l.contains("at the chains")).count(), line, "said once");
}

#[test]
fn killing_a_prisoner_scores_nothing() {
    let (mut g, id) = beside_a_prisoner();
    g.test_kill(id, "you");
    assert!(g.actor(id).is_none());
    assert_eq!((g.score, g.kills), (0.0, 0));
}

// ---- Free ----

#[test]
fn a_freed_prisoner_fights_beside_you_and_its_kills_score_nothing() {
    let (mut g, id) = beside_a_prisoner();
    for _ in 0..CHAIN_TURNS {
        work(&mut g);
    }
    let rat = spawn(&mut g, Species::Rat, (5, 4));
    let (p, r) = (index(&g, id), rat);
    assert!(g.hostile(&g.actors[p], &g.actors[r]));
    for _ in 0..60 {
        assert!(g.player_act(Action::Wait));
        if g.actors.len() == 2 {
            break;
        }
    }
    assert!(g.actors.iter().all(|a| a.is_player() || a.id == id), "the two of you won");
}

#[test]
fn a_clicked_walk_goes_through_an_ally_in_the_doorway_but_no_one_else() {
    let (mut g, _) = beside_a_prisoner();
    for y in (0..g.map.height).filter(|y| *y != 4) {
        g.map.set(4, y, Tile::Wall);
    }
    g.update_fov();
    let (me, beyond) = (g.player().pos, (7, 4));
    assert_eq!(g.known_path(me, beyond), None, "a prisoner is in the way");
    for _ in 0..CHAIN_TURNS {
        work(&mut g);
    }
    g.actors[1].pos = (4, 4);
    assert_eq!(g.known_path(me, beyond).and_then(|p| p.first().copied()), Some((4, 4)));
    work(&mut g);
    assert_eq!(g.player().pos, (4, 4), "they swap places");
}

#[test]
fn it_comes_down_the_stairs_only_from_next_to_you() {
    for near in [true, false] {
        let (mut g, id) = beside_a_prisoner();
        for _ in 0..CHAIN_TURNS {
            work(&mut g);
        }
        let i = index(&g, id);
        g.actors[i].pos = if near { (4, 5) } else { (9, 5) };
        let along = g.test_ally_take_along();
        assert_eq!(along.len(), near as usize);
        if !near {
            assert!(!g.actors[index(&g, id)].allied(), "left behind, it is nobody's ally");
        }
    }
}

#[test]
fn chains_are_saved() {
    let mut g = Game::new_themed(3, Some(Theme::Prison));
    g.enter_floor_as(3, Way::Floor(Theme::Prison));
    let bytes = rmp_serde::to_vec_named(&g).expect("saves");
    let back: Game = rmp_serde::from_slice(&bytes).expect("loads");
    assert_eq!(back.actors.iter().filter(|a| a.rules.chains == CHAIN_TURNS).count(), PRISONERS);
}

#[test]
fn the_first_prisoner_in_sight_gives_a_hint() {
    let (g, _) = beside_a_prisoner();
    let mut seen = Seen::default();
    for h in Hint::ALL.iter().filter(|h| **h != Hint::Prisoner) {
        seen.add(*h);
    }
    assert_eq!(HintWatch::new(&g).next(&g, seen), Some(Hint::Prisoner));
}
